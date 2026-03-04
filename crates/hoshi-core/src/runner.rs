use std::collections::HashMap;
use std::path::Path;
use std::time::Instant;

use tokio::process::Command;

use crate::error::HoshiError;
use crate::spec::HoshiSpec;
use crate::types::{Step, StepResult};

const DEFAULT_TIMEOUT_SECS: u64 = 30;

/// In-memory state passed between steps within a scenario.
pub struct StepContext {
    pub last_stdout: String,
    pub last_stderr: String,
    pub last_exit_code: i32,
    pub last_http_status: Option<String>,
    pub last_http_body: Option<String>,
    pub extra_paths: Vec<String>,
    pub env_vars: HashMap<String, String>,
}

impl StepContext {
    pub fn new() -> Self {
        Self {
            last_stdout: String::new(),
            last_stderr: String::new(),
            last_exit_code: 0,
            last_http_status: None,
            last_http_body: None,
            extra_paths: Vec::new(),
            env_vars: HashMap::new(),
        }
    }
}

/// Execute a single step by looking up its run definition.
/// Assertions and extend_path are evaluated in-memory; other steps spawn subprocesses.
pub async fn execute_step(
    step: &Step,
    spec: &HoshiSpec,
    working_dir: &Path,
    context: &mut StepContext,
) -> Result<StepResult, HoshiError> {
    let run_def = spec
        .runs
        .iter()
        .find(|r| r.name == step.run_name)
        .ok_or_else(|| HoshiError::UnknownRun(step.run_name.clone()))?;

    // Handle assertions natively in Rust
    if run_def.name.starts_with("assert_") {
        return evaluate_assertion(&run_def.name, &step.params, context, working_dir);
    }

    // Handle extend_path natively
    if run_def.name == "extend_path" {
        let path = step.params.get("path").ok_or_else(|| {
            HoshiError::ExecutionFailed("extend_path: missing 'path' param".to_string())
        })?;
        let full_path = working_dir.join(path);
        let canonical = std::fs::canonicalize(&full_path).map_err(|e| {
            HoshiError::ExecutionFailed(format!(
                "extend_path: cannot resolve '{}': {}",
                full_path.display(),
                e
            ))
        })?;
        context
            .extra_paths
            .push(canonical.to_string_lossy().to_string());
        return Ok(StepResult::Passed { duration_ms: 0 });
    }

    // Handle load_env natively
    if run_def.name == "load_env" {
        let env_file = step.params.get("env_file").ok_or_else(|| {
            HoshiError::ExecutionFailed("load_env: missing 'env_file' param".to_string())
        })?;
        let full_path = working_dir.join(env_file);
        load_env_file(&full_path, &mut context.env_vars)?;
        context.last_exit_code = 0;
        context.last_stdout.clear();
        context.last_stderr.clear();
        return Ok(StepResult::Passed { duration_ms: 0 });
    }

    // Handle create_temp_dir natively
    if run_def.name == "create_temp_dir" {
        let dir = step.params.get("dir").ok_or_else(|| {
            HoshiError::ExecutionFailed("create_temp_dir: missing 'dir' param".to_string())
        })?;
        let full_path = working_dir.join(dir);
        let _ = std::fs::remove_dir_all(&full_path);
        std::fs::create_dir_all(&full_path).map_err(|e| {
            HoshiError::ExecutionFailed(format!(
                "create_temp_dir: cannot create '{}': {}",
                full_path.display(),
                e
            ))
        })?;
        context.last_exit_code = 0;
        context.last_stdout.clear();
        context.last_stderr.clear();
        return Ok(StepResult::Passed { duration_ms: 0 });
    }

    // Handle copy_fixture natively
    if run_def.name == "copy_fixture" {
        let src = step.params.get("src").ok_or_else(|| {
            HoshiError::ExecutionFailed("copy_fixture: missing 'src' param".to_string())
        })?;
        let dst = step.params.get("dst").ok_or_else(|| {
            HoshiError::ExecutionFailed("copy_fixture: missing 'dst' param".to_string())
        })?;
        let src_path = working_dir.join(src);
        let dst_path = working_dir.join(dst);
        if let Some(parent) = dst_path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| {
                HoshiError::ExecutionFailed(format!(
                    "copy_fixture: cannot create parent dir '{}': {}",
                    parent.display(),
                    e
                ))
            })?;
        }
        std::fs::copy(&src_path, &dst_path).map_err(|e| {
            HoshiError::ExecutionFailed(format!(
                "copy_fixture: cannot copy '{}' to '{}': {}",
                src_path.display(),
                dst_path.display(),
                e
            ))
        })?;
        context.last_exit_code = 0;
        context.last_stdout.clear();
        context.last_stderr.clear();
        return Ok(StepResult::Passed { duration_ms: 0 });
    }

    // Handle http_request natively via reqwest
    if run_def.name == "http_request" {
        return execute_http_request(step, working_dir, context).await;
    }

    // Subprocess execution for all other steps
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

    // Merge accumulated env vars from load_env steps (step-specific env_from takes precedence)
    for (k, v) in &context.env_vars {
        env_vars.entry(k.clone()).or_insert_with(|| v.clone());
    }

    // For run_command_in_dir*, prepend extra_paths to PATH
    if (run_def.name == "run_command_in_dir" || run_def.name == "run_command_in_dir_may_fail")
        && !context.extra_paths.is_empty()
    {
        let current_path = std::env::var("PATH").unwrap_or_default();
        let extra = context.extra_paths.join(":");
        env_vars.insert("PATH".to_string(), format!("{}:{}", extra, current_path));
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
            let stdout = String::from_utf8_lossy(&output.stdout).to_string();
            let stderr = String::from_utf8_lossy(&output.stderr).to_string();
            let exit_code = output.status.code().unwrap_or(-1);

            // Update context with subprocess results
            context.last_exit_code = exit_code;

            if run_def.name == "http_request" {
                // Parse body + status from stdout.
                // curl with -w '\n%{http_code}' puts status on the last line.
                let trimmed = stdout.trim_end();
                if let Some(last_newline) = trimmed.rfind('\n') {
                    context.last_http_body = Some(trimmed[..last_newline].to_string());
                    context.last_http_status =
                        Some(trimmed[last_newline + 1..].trim().to_string());
                } else {
                    // No newline — entire output is just the status code (empty body)
                    context.last_http_status = Some(trimmed.to_string());
                    context.last_http_body = Some(String::new());
                }
                context.last_stdout = stdout;
                context.last_stderr = stderr.clone();
            } else {
                context.last_stdout = stdout;
                context.last_stderr = stderr.clone();
            }

            if output.status.success() || run_def.allow_failure {
                Ok(StepResult::Passed { duration_ms })
            } else {
                Ok(StepResult::Failed {
                    duration_ms,
                    stderr,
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

/// Execute an HTTP request in-memory via reqwest.
async fn execute_http_request(
    step: &Step,
    working_dir: &Path,
    context: &mut StepContext,
) -> Result<StepResult, HoshiError> {
    let method_str = step.params.get("method").ok_or_else(|| {
        HoshiError::ExecutionFailed("http_request: missing 'method' param".to_string())
    })?;
    let url = step.params.get("url").ok_or_else(|| {
        HoshiError::ExecutionFailed("http_request: missing 'url' param".to_string())
    })?;

    let body = if let Some(ref inline) = step.body {
        inline.clone()
    } else {
        let body_file = step.params.get("body_file").ok_or_else(|| {
            HoshiError::ExecutionFailed("http_request: missing 'body_file' param and no inline body".to_string())
        })?;
        let body_path = working_dir.join(body_file);
        std::fs::read_to_string(&body_path).map_err(|e| {
            HoshiError::ExecutionFailed(format!(
                "http_request: cannot read body file '{}': {}",
                body_path.display(),
                e
            ))
        })?
    };

    let method: reqwest::Method = method_str.parse().map_err(|_| {
        HoshiError::ExecutionFailed(format!("http_request: invalid method '{}'", method_str))
    })?;

    let client = reqwest::Client::new();
    let start = Instant::now();

    let result = tokio::time::timeout(
        std::time::Duration::from_secs(DEFAULT_TIMEOUT_SECS),
        client
            .request(method, url)
            .header("Content-Type", "application/json")
            .body(body)
            .send(),
    )
    .await;

    let duration_ms = start.elapsed().as_millis() as u64;

    match result {
        Ok(Ok(response)) => {
            let status = response.status().as_u16().to_string();
            let body = response.text().await.unwrap_or_default();
            context.last_http_status = Some(status);
            context.last_http_body = Some(body.clone());
            context.last_stdout = body;
            context.last_stderr.clear();
            context.last_exit_code = 0;
            Ok(StepResult::Passed { duration_ms })
        }
        Ok(Err(e)) => Ok(StepResult::Failed {
            duration_ms,
            stderr: format!("http_request: {}", e),
        }),
        Err(_) => Err(HoshiError::Timeout(DEFAULT_TIMEOUT_SECS)),
    }
}

/// Evaluate an assertion step in-memory against the current StepContext.
fn evaluate_assertion(
    name: &str,
    params: &HashMap<String, String>,
    context: &StepContext,
    working_dir: &Path,
) -> Result<StepResult, HoshiError> {
    let start = Instant::now();

    let result = match name {
        "assert_exit_code" => {
            let expected = params
                .get("code")
                .ok_or_else(|| HoshiError::ExecutionFailed("missing 'code' param".into()))?;
            let expected_code: i32 = expected.parse().map_err(|_| {
                HoshiError::ExecutionFailed(format!("invalid exit code: {}", expected))
            })?;
            if context.last_exit_code == expected_code {
                Ok(())
            } else {
                Err(format!(
                    "expected exit code {}, got {}",
                    expected_code, context.last_exit_code
                ))
            }
        }
        "assert_stdout_contains" => {
            let expected = params
                .get("expected")
                .ok_or_else(|| HoshiError::ExecutionFailed("missing 'expected' param".into()))?;
            if context.last_stdout.contains(expected.as_str()) {
                Ok(())
            } else {
                Err(format!(
                    "stdout does not contain '{}'\nstdout was:\n{}",
                    expected, context.last_stdout
                ))
            }
        }
        "assert_stdout_not_contains" => {
            let expected = params
                .get("expected")
                .ok_or_else(|| HoshiError::ExecutionFailed("missing 'expected' param".into()))?;
            if !context.last_stdout.contains(expected.as_str()) {
                Ok(())
            } else {
                Err(format!(
                    "stdout should not contain '{}' but it does\nstdout was:\n{}",
                    expected, context.last_stdout
                ))
            }
        }
        "assert_stderr_contains" => {
            let expected = params
                .get("expected")
                .ok_or_else(|| HoshiError::ExecutionFailed("missing 'expected' param".into()))?;
            if context.last_stderr.contains(expected.as_str()) {
                Ok(())
            } else {
                Err(format!(
                    "stderr does not contain '{}'\nstderr was:\n{}",
                    expected, context.last_stderr
                ))
            }
        }
        "assert_status" => {
            let expected = params
                .get("status")
                .ok_or_else(|| HoshiError::ExecutionFailed("missing 'status' param".into()))?;
            match &context.last_http_status {
                Some(actual) if actual == expected => Ok(()),
                Some(actual) => Err(format!("expected HTTP status {}, got {}", expected, actual)),
                None => Err(format!(
                    "expected HTTP status {}, but no HTTP request was made",
                    expected
                )),
            }
        }
        "assert_output" => {
            let expected_file = params.get("expected_file").ok_or_else(|| {
                HoshiError::ExecutionFailed("missing 'expected_file' param".into())
            })?;
            let path = working_dir.join(expected_file);
            let expected_content = std::fs::read_to_string(&path).map_err(|e| {
                HoshiError::ExecutionFailed(format!(
                    "cannot read expected file '{}': {}",
                    path.display(),
                    e
                ))
            })?;
            if context.last_stdout == expected_content {
                Ok(())
            } else {
                Err(format!(
                    "output does not match {}\nexpected:\n{}\nactual:\n{}",
                    expected_file, expected_content, context.last_stdout
                ))
            }
        }
        "assert_body" => {
            let expected_file = params.get("expected_file").ok_or_else(|| {
                HoshiError::ExecutionFailed("missing 'expected_file' param".into())
            })?;
            let path = working_dir.join(expected_file);
            let expected_content = std::fs::read_to_string(&path).map_err(|e| {
                HoshiError::ExecutionFailed(format!(
                    "cannot read expected file '{}': {}",
                    path.display(),
                    e
                ))
            })?;
            match &context.last_http_body {
                Some(actual) if *actual == expected_content => Ok(()),
                Some(actual) => Err(format!(
                    "body does not match {}\nexpected:\n{}\nactual:\n{}",
                    expected_file, expected_content, actual
                )),
                None => Err("no HTTP body available".to_string()),
            }
        }
        "assert_file_exists" => {
            let file_path = params
                .get("path")
                .ok_or_else(|| HoshiError::ExecutionFailed("missing 'path' param".into()))?;
            let full = working_dir.join(file_path);
            if full.is_file() {
                Ok(())
            } else {
                Err(format!("file '{}' does not exist", full.display()))
            }
        }
        "assert_dir_exists" => {
            let dir_path = params
                .get("path")
                .ok_or_else(|| HoshiError::ExecutionFailed("missing 'path' param".into()))?;
            let full = working_dir.join(dir_path);
            if full.is_dir() {
                Ok(())
            } else {
                Err(format!("directory '{}' does not exist", full.display()))
            }
        }
        "assert_file_contains" => {
            let file_path = params
                .get("path")
                .ok_or_else(|| HoshiError::ExecutionFailed("missing 'path' param".into()))?;
            let expected = params
                .get("expected")
                .ok_or_else(|| HoshiError::ExecutionFailed("missing 'expected' param".into()))?;
            let full = working_dir.join(file_path);
            let content = std::fs::read_to_string(&full).map_err(|e| {
                HoshiError::ExecutionFailed(format!(
                    "cannot read file '{}': {}",
                    full.display(),
                    e
                ))
            })?;
            if content.contains(expected.as_str()) {
                Ok(())
            } else {
                Err(format!(
                    "file '{}' does not contain '{}'\nfile content:\n{}",
                    file_path, expected, content
                ))
            }
        }
        _ => Err(format!("unknown assertion: {}", name)),
    };

    let duration_ms = start.elapsed().as_millis() as u64;

    match result {
        Ok(()) => Ok(StepResult::Passed { duration_ms }),
        Err(msg) => Ok(StepResult::Failed {
            duration_ms,
            stderr: msg,
        }),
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

    #[test]
    fn test_assert_exit_code_pass() {
        let ctx = StepContext {
            last_exit_code: 0,
            ..StepContext::new()
        };
        let mut params = HashMap::new();
        params.insert("code".to_string(), "0".to_string());
        let result =
            evaluate_assertion("assert_exit_code", &params, &ctx, Path::new(".")).unwrap();
        assert!(result.is_passed());
    }

    #[test]
    fn test_assert_exit_code_fail() {
        let ctx = StepContext {
            last_exit_code: 1,
            ..StepContext::new()
        };
        let mut params = HashMap::new();
        params.insert("code".to_string(), "0".to_string());
        let result =
            evaluate_assertion("assert_exit_code", &params, &ctx, Path::new(".")).unwrap();
        assert!(!result.is_passed());
    }

    #[test]
    fn test_assert_stdout_contains_pass() {
        let ctx = StepContext {
            last_stdout: "hello world\n".to_string(),
            ..StepContext::new()
        };
        let mut params = HashMap::new();
        params.insert("expected".to_string(), "hello".to_string());
        let result =
            evaluate_assertion("assert_stdout_contains", &params, &ctx, Path::new(".")).unwrap();
        assert!(result.is_passed());
    }

    #[test]
    fn test_assert_stdout_contains_fail() {
        let ctx = StepContext {
            last_stdout: "hello world\n".to_string(),
            ..StepContext::new()
        };
        let mut params = HashMap::new();
        params.insert("expected".to_string(), "goodbye".to_string());
        let result =
            evaluate_assertion("assert_stdout_contains", &params, &ctx, Path::new(".")).unwrap();
        assert!(!result.is_passed());
    }

    #[test]
    fn test_assert_stdout_not_contains_pass() {
        let ctx = StepContext {
            last_stdout: "hello world\n".to_string(),
            ..StepContext::new()
        };
        let mut params = HashMap::new();
        params.insert("expected".to_string(), "goodbye".to_string());
        let result =
            evaluate_assertion("assert_stdout_not_contains", &params, &ctx, Path::new("."))
                .unwrap();
        assert!(result.is_passed());
    }

    #[test]
    fn test_assert_stderr_contains_pass() {
        let ctx = StepContext {
            last_stderr: "error: something went wrong\n".to_string(),
            ..StepContext::new()
        };
        let mut params = HashMap::new();
        params.insert("expected".to_string(), "something went wrong".to_string());
        let result =
            evaluate_assertion("assert_stderr_contains", &params, &ctx, Path::new(".")).unwrap();
        assert!(result.is_passed());
    }

    #[test]
    fn test_assert_file_exists_pass() {
        let dir = std::env::temp_dir().join("hoshi_test_assert_file");
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("test.txt");
        std::fs::write(&file, "content").unwrap();

        let mut params = HashMap::new();
        params.insert("path".to_string(), "test.txt".to_string());
        let result = evaluate_assertion("assert_file_exists", &params, &StepContext::new(), &dir)
            .unwrap();
        assert!(result.is_passed());

        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_assert_dir_exists_pass() {
        let dir = std::env::temp_dir().join("hoshi_test_assert_dir");
        std::fs::create_dir_all(dir.join("subdir")).unwrap();

        let mut params = HashMap::new();
        params.insert("path".to_string(), "subdir".to_string());
        let result =
            evaluate_assertion("assert_dir_exists", &params, &StepContext::new(), &dir).unwrap();
        assert!(result.is_passed());

        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_assert_file_contains_pass() {
        let dir = std::env::temp_dir().join("hoshi_test_assert_file_contains");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("data.txt"), "line1\nline2\nline3\n").unwrap();

        let mut params = HashMap::new();
        params.insert("path".to_string(), "data.txt".to_string());
        params.insert("expected".to_string(), "line2".to_string());
        let result =
            evaluate_assertion("assert_file_contains", &params, &StepContext::new(), &dir)
                .unwrap();
        assert!(result.is_passed());

        std::fs::remove_dir_all(&dir).unwrap();
    }
}
