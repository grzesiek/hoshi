use std::collections::HashMap;
use std::path::Path;
use std::time::Instant;

use tokio::process::Command;

use crate::error::HoshiError;
use crate::spec::HoshiSpec;
use crate::types::{Step, StepResult};

const DEFAULT_TIMEOUT_SECS: u64 = 30;

/// Execute a single step by looking up its run definition and spawning a subprocess.
pub async fn execute_step(
    step: &Step,
    spec: &HoshiSpec,
    working_dir: &Path,
) -> Result<StepResult, HoshiError> {
    let run_def = spec
        .runs
        .iter()
        .find(|r| r.name == step.run_name)
        .ok_or_else(|| HoshiError::UnknownRun(step.run_name.clone()))?;

    let command = substitute_params(&run_def.command, &step.params);
    let args: Vec<String> = run_def
        .args
        .iter()
        .map(|a| substitute_params(a, &step.params))
        .collect();

    // Load environment variables from env file if specified
    let mut env_vars: HashMap<String, String> = HashMap::new();
    if let Some(ref env_from) = run_def.env_from {
        let env_path = substitute_params(env_from, &step.params);
        let full_path = working_dir.join(&env_path);
        if full_path.exists() {
            load_env_file(&full_path, &mut env_vars)?;
        }
    }

    let start = Instant::now();

    let mut cmd = Command::new(&command);
    cmd.args(&args)
        .current_dir(working_dir)
        .envs(&env_vars);

    let result = tokio::time::timeout(
        std::time::Duration::from_secs(DEFAULT_TIMEOUT_SECS),
        cmd.output(),
    )
    .await;

    let duration_ms = start.elapsed().as_millis() as u64;

    match result {
        Ok(Ok(output)) => {
            let stdout = String::from_utf8_lossy(&output.stdout);
            let stderr = String::from_utf8_lossy(&output.stderr);

            // Only save outputs to temp files for non-assertion steps
            // so that assertion steps can read the previous command's output
            let is_assertion = run_def.name.starts_with("assert_");
            if !is_assertion {
                let _ = std::fs::write("/tmp/hoshi_last_output", stdout.as_ref());
                let _ = std::fs::write("/tmp/hoshi_last_stderr", stderr.as_ref());
                let _ = std::fs::write(
                    "/tmp/hoshi_last_exit_code",
                    output.status.code().unwrap_or(-1).to_string(),
                );

                // For http_request, extract status code from output
                if run_def.name == "http_request" {
                    // curl with -w '\n%{http_code}' puts status on last line
                    let lines: Vec<&str> = stdout.trim().lines().collect();
                    if let Some(status_line) = lines.last() {
                        let _ = std::fs::write("/tmp/hoshi_last_status", status_line.trim());
                    }
                }
            }

            if output.status.success() || run_def.allow_failure {
                Ok(StepResult::Passed { duration_ms })
            } else {
                Ok(StepResult::Failed {
                    duration_ms,
                    stderr: stderr.to_string(),
                })
            }
        }
        Ok(Err(e)) => Err(HoshiError::ExecutionFailed(format!(
            "Failed to execute '{}': {}",
            command, e
        ))),
        Err(_) => Err(HoshiError::Timeout(DEFAULT_TIMEOUT_SECS)),
    }
}

/// Substitute {param} placeholders in a string with actual values.
fn substitute_params(template: &str, params: &HashMap<String, String>) -> String {
    let mut result = template.to_string();
    for (key, value) in params {
        result = result.replace(&format!("{{{key}}}"), value);
    }
    result
}

/// Load environment variables from a .env file.
fn load_env_file(path: &Path, env_vars: &mut HashMap<String, String>) -> Result<(), HoshiError> {
    let content = std::fs::read_to_string(path)?;
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((key, value)) = line.split_once('=') {
            let key = key.trim().to_string();
            let value = value.trim().trim_matches('"').trim_matches('\'').to_string();
            env_vars.insert(key, value);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_substitute_params() {
        let mut params = HashMap::new();
        params.insert("file".to_string(), "data/test.sql".to_string());
        params.insert("env_file".to_string(), ".env".to_string());

        let result = substitute_params("psql -f {file}", &params);
        assert_eq!(result, "psql -f data/test.sql");

        let result = substitute_params("{file} with {env_file}", &params);
        assert_eq!(result, "data/test.sql with .env");
    }

    #[test]
    fn test_load_env_file() {
        let dir = std::env::temp_dir().join("hoshi_test_env");
        std::fs::create_dir_all(&dir).unwrap();
        let env_path = dir.join(".env");
        std::fs::write(
            &env_path,
            "DB_HOST=localhost\nDB_PORT=5432\n# comment\nDB_NAME=\"testdb\"\n",
        )
        .unwrap();

        let mut vars = HashMap::new();
        load_env_file(&env_path, &mut vars).unwrap();

        assert_eq!(vars["DB_HOST"], "localhost");
        assert_eq!(vars["DB_PORT"], "5432");
        assert_eq!(vars["DB_NAME"], "testdb");
        assert!(!vars.contains_key("# comment"));

        std::fs::remove_dir_all(&dir).unwrap();
    }
}
