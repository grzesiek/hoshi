use std::collections::HashMap;

use regex::Regex;

use crate::error::HoshiError;
use crate::spec::{HoshiSpec, StepDef};

/// A compiled step pattern ready for matching.
struct CompiledPattern {
    regex: Regex,
    param_names: Vec<String>,
    run_name: String,
}

/// StepMatcher compiles spec patterns into regexes and matches step text against them.
pub struct StepMatcher {
    patterns: Vec<CompiledPattern>,
}

impl StepMatcher {
    /// Compile all step definitions from a spec into regex matchers.
    pub fn from_spec(spec: &HoshiSpec) -> Result<Self, HoshiError> {
        let mut patterns = Vec::new();

        for step_def in &spec.steps {
            let compiled = compile_pattern(step_def)?;
            patterns.push(compiled);
        }

        Ok(StepMatcher { patterns })
    }

    /// Match a step text against compiled patterns.
    /// Returns (run_name, captured_params) on success.
    pub fn match_step(&self, text: &str) -> Result<(String, HashMap<String, String>), HoshiError> {
        for pattern in &self.patterns {
            if let Some(caps) = pattern.regex.captures(text) {
                let mut params = HashMap::new();
                for (i, name) in pattern.param_names.iter().enumerate() {
                    if let Some(m) = caps.get(i + 1) {
                        params.insert(name.clone(), m.as_str().to_string());
                    }
                }
                return Ok((pattern.run_name.clone(), params));
            }
        }

        Err(HoshiError::NoMatchingPattern(text.to_string()))
    }
}

/// Compile a step pattern like "database is seeded with {file} using credentials in {env_file}"
/// into a regex that matches text with backtick-wrapped parameters.
fn compile_pattern(step_def: &StepDef) -> Result<CompiledPattern, HoshiError> {
    let mut param_names = Vec::new();
    let mut regex_str = String::from("^");
    let mut rest = step_def.pattern.as_str();

    while let Some(start) = rest.find('{') {
        let end = rest[start..]
            .find('}')
            .ok_or_else(|| HoshiError::InvalidStep(format!("Unclosed {{}} in pattern: {}", step_def.pattern)))?;

        // Escape the literal text before the placeholder
        let literal = &rest[..start];
        regex_str.push_str(&regex::escape(literal));

        // Extract param name
        let param_name = &rest[start + 1..start + end];
        param_names.push(param_name.to_string());

        // Match backtick-wrapped content: `value`
        regex_str.push_str("`([^`]+)`");

        rest = &rest[start + end + 1..];
    }

    // Append any trailing literal text
    if !rest.is_empty() {
        regex_str.push_str(&regex::escape(rest));
    }

    regex_str.push('$');

    let regex = Regex::new(&regex_str).map_err(|e| {
        HoshiError::InvalidStep(format!("Failed to compile pattern '{}': {}", step_def.pattern, e))
    })?;

    Ok(CompiledPattern {
        regex,
        param_names,
        run_name: step_def.run.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spec::builtin_spec;

    #[test]
    fn test_compile_and_match_seed_step() {
        let spec = builtin_spec();
        let matcher = StepMatcher::from_spec(&spec).unwrap();

        let (run, params) = matcher
            .match_step("database is seeded with `data/users.sql` using credentials in `.env`")
            .unwrap();

        assert_eq!(run, "psql_seed");
        assert_eq!(params["file"], "data/users.sql");
        assert_eq!(params["env_file"], ".env");
    }

    #[test]
    fn test_compile_and_match_http_step() {
        let spec = builtin_spec();
        let matcher = StepMatcher::from_spec(&spec).unwrap();

        let (run, params) = matcher
            .match_step("we send `POST` to `/api/login` with body from `data/login.json`")
            .unwrap();

        assert_eq!(run, "http_request");
        assert_eq!(params["method"], "POST");
        assert_eq!(params["url"], "/api/login");
        assert_eq!(params["body_file"], "data/login.json");
    }

    #[test]
    fn test_compile_and_match_status_step() {
        let spec = builtin_spec();
        let matcher = StepMatcher::from_spec(&spec).unwrap();

        let (run, params) = matcher
            .match_step("response status is `200`")
            .unwrap();

        assert_eq!(run, "assert_status");
        assert_eq!(params["status"], "200");
    }

    #[test]
    fn test_compile_and_match_run_command() {
        let spec = builtin_spec();
        let matcher = StepMatcher::from_spec(&spec).unwrap();

        let (run, params) = matcher
            .match_step("we run command `echo hello world`")
            .unwrap();

        assert_eq!(run, "shell_exec");
        assert_eq!(params["command"], "echo hello world");
    }

    #[test]
    fn test_no_match() {
        let spec = builtin_spec();
        let matcher = StepMatcher::from_spec(&spec).unwrap();

        let result = matcher.match_step("this does not match anything");
        assert!(result.is_err());
    }

    #[test]
    fn test_match_file_exists() {
        let spec = builtin_spec();
        let matcher = StepMatcher::from_spec(&spec).unwrap();

        let (run, params) = matcher
            .match_step("file `config.toml` exists")
            .unwrap();

        assert_eq!(run, "assert_file_exists");
        assert_eq!(params["path"], "config.toml");
    }

    #[test]
    fn test_match_exit_code() {
        let spec = builtin_spec();
        let matcher = StepMatcher::from_spec(&spec).unwrap();

        let (run, params) = matcher
            .match_step("exit code is `0`")
            .unwrap();

        assert_eq!(run, "assert_exit_code");
        assert_eq!(params["code"], "0");
    }
}
