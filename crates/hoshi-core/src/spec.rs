use serde::{Deserialize, Serialize};

use crate::types::StepKind;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParamDef {
    pub name: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StepDef {
    pub pattern: String,
    pub kind: StepKind,
    pub run: String,
    pub params: Vec<ParamDef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunDef {
    pub name: String,
    pub command: String,
    pub args: Vec<String>,
    pub env_from: Option<String>,
    #[serde(default)]
    pub allow_failure: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HoshiSpec {
    pub name: String,
    pub version: String,
    pub steps: Vec<StepDef>,
    pub runs: Vec<RunDef>,
}

/// Returns the built-in spec definition compiled into the binary.
pub fn builtin_spec() -> HoshiSpec {
    HoshiSpec {
        name: "hoshi".to_string(),
        version: "0.1.0".to_string(),
        steps: vec![
            StepDef {
                pattern: "database is seeded with {file} using credentials in {env_file}".to_string(),
                kind: StepKind::Given,
                run: "psql_seed".to_string(),
                params: vec![
                    ParamDef {
                        name: "file".to_string(),
                        description: "Path to SQL seed file".to_string(),
                    },
                    ParamDef {
                        name: "env_file".to_string(),
                        description: "Path to env file with database credentials".to_string(),
                    },
                ],
            },
            StepDef {
                pattern: "we test gRPC endpoint using proto from {proto_file}".to_string(),
                kind: StepKind::When,
                run: "grpc_test".to_string(),
                params: vec![ParamDef {
                    name: "proto_file".to_string(),
                    description: "Path to protobuf definition file".to_string(),
                }],
            },
            StepDef {
                pattern: "we send {method} to {url} with body from {body_file}".to_string(),
                kind: StepKind::When,
                run: "http_request".to_string(),
                params: vec![
                    ParamDef {
                        name: "method".to_string(),
                        description: "HTTP method (GET, POST, PUT, DELETE)".to_string(),
                    },
                    ParamDef {
                        name: "url".to_string(),
                        description: "URL endpoint to send request to".to_string(),
                    },
                    ParamDef {
                        name: "body_file".to_string(),
                        description: "Path to JSON file containing request body".to_string(),
                    },
                ],
            },
            StepDef {
                pattern: "we run command {command}".to_string(),
                kind: StepKind::When,
                run: "shell_exec".to_string(),
                params: vec![ParamDef {
                    name: "command".to_string(),
                    description: "Shell command to execute".to_string(),
                }],
            },
            StepDef {
                pattern: "response status is {status}".to_string(),
                kind: StepKind::Then,
                run: "assert_status".to_string(),
                params: vec![ParamDef {
                    name: "status".to_string(),
                    description: "Expected HTTP status code".to_string(),
                }],
            },
            StepDef {
                pattern: "response body matches {expected_file}".to_string(),
                kind: StepKind::Then,
                run: "assert_body".to_string(),
                params: vec![ParamDef {
                    name: "expected_file".to_string(),
                    description: "Path to file with expected response body".to_string(),
                }],
            },
            StepDef {
                pattern: "it returns {expected_file}".to_string(),
                kind: StepKind::Then,
                run: "assert_output".to_string(),
                params: vec![ParamDef {
                    name: "expected_file".to_string(),
                    description: "Path to file with expected output".to_string(),
                }],
            },
            StepDef {
                pattern: "exit code is {code}".to_string(),
                kind: StepKind::Then,
                run: "assert_exit_code".to_string(),
                params: vec![ParamDef {
                    name: "code".to_string(),
                    description: "Expected exit code".to_string(),
                }],
            },
            StepDef {
                pattern: "file {path} exists".to_string(),
                kind: StepKind::Given,
                run: "assert_file_exists".to_string(),
                params: vec![ParamDef {
                    name: "path".to_string(),
                    description: "Path to file that should exist".to_string(),
                }],
            },
            StepDef {
                pattern: "environment is loaded from {env_file}".to_string(),
                kind: StepKind::Given,
                run: "load_env".to_string(),
                params: vec![ParamDef {
                    name: "env_file".to_string(),
                    description: "Path to .env file to load".to_string(),
                }],
            },
            StepDef {
                pattern: "PATH includes {path}".to_string(),
                kind: StepKind::Given,
                run: "extend_path".to_string(),
                params: vec![ParamDef {
                    name: "path".to_string(),
                    description: "Directory to add to PATH for subsequent commands".to_string(),
                }],
            },
            StepDef {
                pattern: "stdout contains {expected}".to_string(),
                kind: StepKind::Then,
                run: "assert_stdout_contains".to_string(),
                params: vec![ParamDef {
                    name: "expected".to_string(),
                    description: "Expected substring in stdout".to_string(),
                }],
            },
            StepDef {
                pattern: "stderr contains {expected}".to_string(),
                kind: StepKind::Then,
                run: "assert_stderr_contains".to_string(),
                params: vec![ParamDef {
                    name: "expected".to_string(),
                    description: "Expected substring in stderr".to_string(),
                }],
            },
            StepDef {
                pattern: "a temp directory {dir}".to_string(),
                kind: StepKind::Given,
                run: "create_temp_dir".to_string(),
                params: vec![ParamDef {
                    name: "dir".to_string(),
                    description: "Path to temporary directory to create".to_string(),
                }],
            },
            StepDef {
                pattern: "fixture {src} is copied to {dst}".to_string(),
                kind: StepKind::Given,
                run: "copy_fixture".to_string(),
                params: vec![
                    ParamDef {
                        name: "src".to_string(),
                        description: "Path to source fixture file".to_string(),
                    },
                    ParamDef {
                        name: "dst".to_string(),
                        description: "Path to destination".to_string(),
                    },
                ],
            },
            StepDef {
                pattern: "we run command {command} in {dir}".to_string(),
                kind: StepKind::When,
                run: "run_command_in_dir".to_string(),
                params: vec![
                    ParamDef {
                        name: "command".to_string(),
                        description: "Command to run".to_string(),
                    },
                    ParamDef {
                        name: "dir".to_string(),
                        description: "Directory to run the command in".to_string(),
                    },
                ],
            },
            StepDef {
                pattern: "we try command {command} in {dir}".to_string(),
                kind: StepKind::When,
                run: "run_command_in_dir_may_fail".to_string(),
                params: vec![
                    ParamDef {
                        name: "command".to_string(),
                        description: "Command to run (may fail)".to_string(),
                    },
                    ParamDef {
                        name: "dir".to_string(),
                        description: "Directory to run the command in".to_string(),
                    },
                ],
            },
            StepDef {
                pattern: "we try command {command}".to_string(),
                kind: StepKind::When,
                run: "shell_exec_allow_fail".to_string(),
                params: vec![ParamDef {
                    name: "command".to_string(),
                    description: "Shell command to execute (may fail)".to_string(),
                }],
            },
            StepDef {
                pattern: "directory {path} exists".to_string(),
                kind: StepKind::Then,
                run: "assert_dir_exists".to_string(),
                params: vec![ParamDef {
                    name: "path".to_string(),
                    description: "Path to directory that should exist".to_string(),
                }],
            },
            StepDef {
                pattern: "file {path} contains {expected}".to_string(),
                kind: StepKind::Then,
                run: "assert_file_contains".to_string(),
                params: vec![
                    ParamDef {
                        name: "path".to_string(),
                        description: "Path to file to check".to_string(),
                    },
                    ParamDef {
                        name: "expected".to_string(),
                        description: "Expected substring in file".to_string(),
                    },
                ],
            },
            StepDef {
                pattern: "stdout does not contain {expected}".to_string(),
                kind: StepKind::Then,
                run: "assert_stdout_not_contains".to_string(),
                params: vec![ParamDef {
                    name: "expected".to_string(),
                    description: "Substring that should not be in stdout".to_string(),
                }],
            },
        ],
        runs: vec![
            RunDef {
                name: "psql_seed".to_string(),
                command: "psql".to_string(),
                args: vec!["-f".to_string(), "{file}".to_string()],
                env_from: Some("{env_file}".to_string()),
                allow_failure: false,
            },
            RunDef {
                name: "grpc_test".to_string(),
                command: "grpcurl".to_string(),
                args: vec![
                    "-proto".to_string(),
                    "{proto_file}".to_string(),
                    "-plaintext".to_string(),
                    "localhost:50051".to_string(),
                    "list".to_string(),
                ],
                env_from: None,
                allow_failure: false,
            },
            RunDef {
                name: "http_request".to_string(),
                command: "curl".to_string(),
                args: vec![
                    "-s".to_string(),
                    "-X".to_string(),
                    "{method}".to_string(),
                    "-H".to_string(),
                    "Content-Type: application/json".to_string(),
                    "-d".to_string(),
                    "@{body_file}".to_string(),
                    "-w".to_string(),
                    "\\n%{http_code}".to_string(),
                    "-o".to_string(),
                    "/tmp/hoshi_last_body".to_string(),
                    "{url}".to_string(),
                ],
                env_from: None,
                allow_failure: false,
            },
            RunDef {
                name: "shell_exec".to_string(),
                command: "sh".to_string(),
                args: vec!["-c".to_string(), "{command}".to_string()],
                env_from: None,
                allow_failure: false,
            },
            RunDef {
                name: "assert_status".to_string(),
                command: "sh".to_string(),
                args: vec![
                    "-c".to_string(),
                    "test \"$(cat /tmp/hoshi_last_status)\" = \"{status}\"".to_string(),
                ],
                env_from: None,
                allow_failure: false,
            },
            RunDef {
                name: "assert_body".to_string(),
                command: "diff".to_string(),
                args: vec![
                    "{expected_file}".to_string(),
                    "/tmp/hoshi_last_body".to_string(),
                ],
                env_from: None,
                allow_failure: false,
            },
            RunDef {
                name: "assert_output".to_string(),
                command: "diff".to_string(),
                args: vec![
                    "{expected_file}".to_string(),
                    "/tmp/hoshi_last_output".to_string(),
                ],
                env_from: None,
                allow_failure: false,
            },
            RunDef {
                name: "assert_exit_code".to_string(),
                command: "sh".to_string(),
                args: vec![
                    "-c".to_string(),
                    "test \"$(cat /tmp/hoshi_last_exit_code)\" = \"{code}\"".to_string(),
                ],
                env_from: None,
                allow_failure: false,
            },
            RunDef {
                name: "assert_file_exists".to_string(),
                command: "test".to_string(),
                args: vec!["-f".to_string(), "{path}".to_string()],
                env_from: None,
                allow_failure: false,
            },
            RunDef {
                name: "load_env".to_string(),
                command: "sh".to_string(),
                args: vec![
                    "-c".to_string(),
                    "echo 'Environment loaded from {env_file}'".to_string(),
                ],
                env_from: Some("{env_file}".to_string()),
                allow_failure: false,
            },
            RunDef {
                name: "extend_path".to_string(),
                command: "sh".to_string(),
                args: vec![
                    "-c".to_string(),
                    "echo \"$(cd \"{path}\" && pwd)\" >> /tmp/hoshi_extra_path".to_string(),
                ],
                env_from: None,
                allow_failure: false,
            },
            RunDef {
                name: "assert_stdout_contains".to_string(),
                command: "sh".to_string(),
                args: vec![
                    "-c".to_string(),
                    "grep -qF -- \"{expected}\" /tmp/hoshi_last_output".to_string(),
                ],
                env_from: None,
                allow_failure: false,
            },
            RunDef {
                name: "assert_stderr_contains".to_string(),
                command: "sh".to_string(),
                args: vec![
                    "-c".to_string(),
                    "grep -qF -- \"{expected}\" /tmp/hoshi_last_stderr".to_string(),
                ],
                env_from: None,
                allow_failure: false,
            },
            RunDef {
                name: "create_temp_dir".to_string(),
                command: "sh".to_string(),
                args: vec![
                    "-c".to_string(),
                    "rm -rf {dir} && mkdir -p {dir}".to_string(),
                ],
                env_from: None,
                allow_failure: false,
            },
            RunDef {
                name: "copy_fixture".to_string(),
                command: "sh".to_string(),
                args: vec![
                    "-c".to_string(),
                    "mkdir -p \"$(dirname \"{dst}\")\" && cp \"{src}\" \"{dst}\"".to_string(),
                ],
                env_from: None,
                allow_failure: false,
            },
            RunDef {
                name: "run_command_in_dir".to_string(),
                command: "sh".to_string(),
                args: vec![
                    "-c".to_string(),
                    "EP=\"\" && [ -f /tmp/hoshi_extra_path ] && EP=\"$(tr '\\n' ':' < /tmp/hoshi_extra_path)\" && cd \"{dir}\" && PATH=\"$EP$PATH\" {command}".to_string(),
                ],
                env_from: None,
                allow_failure: false,
            },
            RunDef {
                name: "run_command_in_dir_may_fail".to_string(),
                command: "sh".to_string(),
                args: vec![
                    "-c".to_string(),
                    "EP=\"\" && [ -f /tmp/hoshi_extra_path ] && EP=\"$(tr '\\n' ':' < /tmp/hoshi_extra_path)\" && cd \"{dir}\" && PATH=\"$EP$PATH\" {command} 2>&1".to_string(),
                ],
                env_from: None,
                allow_failure: true,
            },
            RunDef {
                name: "shell_exec_allow_fail".to_string(),
                command: "sh".to_string(),
                args: vec!["-c".to_string(), "{command} 2>&1".to_string()],
                env_from: None,
                allow_failure: true,
            },
            RunDef {
                name: "assert_dir_exists".to_string(),
                command: "test".to_string(),
                args: vec!["-d".to_string(), "{path}".to_string()],
                env_from: None,
                allow_failure: false,
            },
            RunDef {
                name: "assert_file_contains".to_string(),
                command: "sh".to_string(),
                args: vec![
                    "-c".to_string(),
                    "grep -qF -- \"{expected}\" \"{path}\"".to_string(),
                ],
                env_from: None,
                allow_failure: false,
            },
            RunDef {
                name: "assert_stdout_not_contains".to_string(),
                command: "sh".to_string(),
                args: vec![
                    "-c".to_string(),
                    "! grep -qF -- \"{expected}\" /tmp/hoshi_last_output".to_string(),
                ],
                env_from: None,
                allow_failure: false,
            },
        ],
    }
}

impl HoshiSpec {
    /// Format the spec for display with `hoshi spec`
    pub fn display(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!(
            "Hoshi Spec Definition v{}\n\n",
            self.version
        ));

        out.push_str("Step Patterns:\n");
        for step in &self.steps {
            let kind = match step.kind {
                StepKind::Given => "given",
                StepKind::When => "when",
                StepKind::Then => "then",
            };
            out.push_str(&format!(
                "  [{kind:5}] {}\n          → run: {}\n\n",
                step.pattern, step.run
            ));
        }

        out.push_str("Step Definitions:\n");
        for run in &self.runs {
            let args = run.args.join(" ");
            let env_note = run
                .env_from
                .as_ref()
                .map(|e| format!("  (env from {e})"))
                .unwrap_or_default();
            let fail_note = if run.allow_failure {
                "  (may fail)"
            } else {
                ""
            };
            out.push_str(&format!(
                "  {:<20}: {} {}{}{}\n",
                run.name, run.command, args, env_note, fail_note
            ));
        }

        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_builtin_spec_is_valid() {
        let spec = builtin_spec();
        assert_eq!(spec.name, "hoshi");
        assert!(!spec.steps.is_empty());
        assert!(!spec.runs.is_empty());

        // Every step references a valid run
        for step in &spec.steps {
            assert!(
                spec.runs.iter().any(|r| r.name == step.run),
                "Step pattern '{}' references unknown run '{}'",
                step.pattern,
                step.run
            );
        }
    }

    #[test]
    fn test_display_format() {
        let spec = builtin_spec();
        let display = spec.display();
        assert!(display.contains("Hoshi Spec Definition"));
        assert!(display.contains("Step Patterns:"));
        assert!(display.contains("Step Definitions:"));
    }
}
