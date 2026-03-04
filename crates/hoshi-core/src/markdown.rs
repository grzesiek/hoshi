use crate::error::HoshiError;
use crate::types::{MarkdownFile, Scenario, Step, StepKind};
use crate::matcher::StepMatcher;

const SPEC_DELIMITER: &str = "<!-- hoshi:spec -->";

/// Parse a markdown file into prompt and spec sections.
pub fn parse_markdown(content: &str) -> Result<MarkdownFile, HoshiError> {
    let parts: Vec<&str> = content.splitn(2, SPEC_DELIMITER).collect();

    let prompt = parts[0].trim().to_string();
    if prompt.is_empty() {
        return Err(HoshiError::NoPromptSection);
    }

    let spec = parts.get(1).map(|s| s.trim().to_string());
    let scenarios = if let Some(ref spec_text) = spec {
        parse_scenarios(spec_text)?
    } else {
        vec![]
    };

    Ok(MarkdownFile {
        prompt,
        spec,
        scenarios,
    })
}

/// Parse scenarios from the spec section text.
fn parse_scenarios(spec_text: &str) -> Result<Vec<Scenario>, HoshiError> {
    let mut scenarios = Vec::new();
    let mut current_name: Option<String> = None;
    let mut current_steps: Vec<RawStep> = Vec::new();
    let mut in_fence = false;
    let mut body_lines: Vec<String> = Vec::new();

    for line in spec_text.lines() {
        let trimmed = line.trim();

        if in_fence {
            if trimmed.starts_with("```") {
                // Close fence — attach body to last step
                if let Some(last) = current_steps.last_mut() {
                    last.body = Some(body_lines.join("\n"));
                }
                body_lines.clear();
                in_fence = false;
            } else {
                body_lines.push(line.to_string());
            }
            continue;
        }

        if trimmed.starts_with("```") {
            // Open fence
            in_fence = true;
            body_lines.clear();
            continue;
        }

        if let Some(name) = trimmed.strip_prefix("## Scenario:") {
            // Save previous scenario if any
            if let Some(name) = current_name.take() {
                scenarios.push(RawScenario {
                    name,
                    steps: std::mem::take(&mut current_steps),
                });
            }
            current_name = Some(name.trim().to_string());
        } else if trimmed.starts_with("- ") {
            let step_text = trimmed.strip_prefix("- ").unwrap();
            if let Some(raw) = parse_step_line(step_text) {
                current_steps.push(raw);
            }
        }
    }

    // Save last scenario
    if let Some(name) = current_name {
        scenarios.push(RawScenario {
            name,
            steps: current_steps,
        });
    }

    // Convert raw scenarios to typed scenarios (without matching — that happens in verify)
    let result = scenarios
        .into_iter()
        .map(|raw| {
            let steps = raw
                .steps
                .into_iter()
                .map(|s| Step {
                    kind: s.kind,
                    text: s.text,
                    params: std::collections::HashMap::new(),
                    run_name: String::new(),
                    body: s.body,
                })
                .collect();
            Scenario {
                name: raw.name,
                steps,
            }
        })
        .collect();

    Ok(result)
}

struct RawScenario {
    name: String,
    steps: Vec<RawStep>,
}

struct RawStep {
    kind: StepKind,
    text: String,
    body: Option<String>,
}

/// Parse a step line like "Given database is seeded with `data/users.sql`..."
fn parse_step_line(line: &str) -> Option<RawStep> {
    let (kind, rest) = if let Some(rest) = line.strip_prefix("Given ") {
        (StepKind::Given, rest)
    } else if let Some(rest) = line.strip_prefix("When ") {
        (StepKind::When, rest)
    } else if let Some(rest) = line.strip_prefix("Then ") {
        (StepKind::Then, rest)
    } else if let Some(rest) = line.strip_prefix("And ") {
        // "And" inherits from context, but we'll treat it as needing context
        // For simplicity, we'll skip "And" steps as they need prior context
        return Some(RawStep {
            kind: StepKind::Given, // placeholder, will be resolved
            text: rest.to_string(),
            body: None,
        });
    } else {
        return None;
    };

    Some(RawStep {
        kind,
        text: rest.to_string(),
        body: None,
    })
}

/// Resolve scenarios by matching steps against the spec definition.
pub fn resolve_scenarios(
    scenarios: &[Scenario],
    matcher: &StepMatcher,
) -> Result<Vec<Scenario>, HoshiError> {
    let mut resolved = Vec::new();

    for scenario in scenarios {
        let mut resolved_steps = Vec::new();
        for step in &scenario.steps {
            let kind = step.kind;

            let (run_name, params) = matcher.match_step(&step.text)?;

            resolved_steps.push(Step {
                kind,
                text: step.text.clone(),
                params,
                run_name,
                body: step.body.clone(),
            });
        }

        resolved.push(Scenario {
            name: scenario.name.clone(),
            steps: resolved_steps,
        });
    }

    Ok(resolved)
}

/// Inject a spec section into a markdown file.
/// If the file already has a spec section, replace it.
/// If not, append the delimiter and spec.
pub fn inject_spec(original: &str, spec_content: &str) -> String {
    let parts: Vec<&str> = original.splitn(2, SPEC_DELIMITER).collect();
    let prompt = parts[0].trim_end();

    format!("{prompt}\n\n{SPEC_DELIMITER}\n\n{spec_content}\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_markdown_with_spec() {
        let content = r#"# Login Behavior

Users should be able to log in with valid credentials.

<!-- hoshi:spec -->

## Scenario: Successful login

- Given environment is loaded from `.env`
- Given database is seeded with `data/users.sql`
- When we send POST to `/api/login` with body from `data/valid_login.json`
- Then response status is `200`
"#;

        let result = parse_markdown(content).unwrap();
        assert!(result.prompt.contains("Login Behavior"));
        assert!(result.spec.is_some());
        assert_eq!(result.scenarios.len(), 1);
        assert_eq!(result.scenarios[0].name, "Successful login");
        assert_eq!(result.scenarios[0].steps.len(), 4);
    }

    #[test]
    fn test_parse_markdown_without_spec() {
        let content = "# My Behavior\n\nSome description.";
        let result = parse_markdown(content).unwrap();
        assert!(result.spec.is_none());
        assert!(result.scenarios.is_empty());
    }

    #[test]
    fn test_inject_spec_new() {
        let original = "# My Behavior\n\nSome description.";
        let spec = "## Scenario: Test\n\n- Given file `a.txt` exists";
        let result = inject_spec(original, spec);
        assert!(result.contains(SPEC_DELIMITER));
        assert!(result.contains("## Scenario: Test"));
    }

    #[test]
    fn test_inject_spec_replace() {
        let original = "# My Behavior\n\n<!-- hoshi:spec -->\n\n## Old Scenario";
        let spec = "## Scenario: New\n\n- Given file `b.txt` exists";
        let result = inject_spec(original, spec);
        assert!(result.contains("## Scenario: New"));
        assert!(!result.contains("## Old Scenario"));
    }

    #[test]
    fn test_parse_step_kinds() {
        let given = parse_step_line("Given something").unwrap();
        assert_eq!(given.kind, StepKind::Given);

        let when = parse_step_line("When something").unwrap();
        assert_eq!(when.kind, StepKind::When);

        let then = parse_step_line("Then something").unwrap();
        assert_eq!(then.kind, StepKind::Then);
    }

    #[test]
    fn test_steps_without_body_have_none() {
        let content = r#"# Test

<!-- hoshi:spec -->

## Scenario: No body

- Given file `a.txt` exists
- When we run command `echo hello`
- Then exit code is `0`
"#;

        let result = parse_markdown(content).unwrap();
        for step in &result.scenarios[0].steps {
            assert!(step.body.is_none());
        }
    }

    #[test]
    fn test_inline_body_parsed() {
        let content = r#"# Test

<!-- hoshi:spec -->

## Scenario: Inline body

- When we send `POST` to `/api/login` with body:
  ```json
  {"username": "test", "password": "pass"}
  ```
- Then response status is `200`
"#;

        let result = parse_markdown(content).unwrap();
        let steps = &result.scenarios[0].steps;
        assert_eq!(steps.len(), 2);
        assert_eq!(
            steps[0].body.as_deref(),
            Some("  {\"username\": \"test\", \"password\": \"pass\"}")
        );
        assert!(steps[1].body.is_none());
    }

    #[test]
    fn test_inline_body_multiline() {
        let content = r#"# Test

<!-- hoshi:spec -->

## Scenario: Multiline body

- When we send `POST` to `/api/users` with body:
  ```json
  {
    "name": "Alice",
    "email": "alice@example.com"
  }
  ```
- Then response status is `201`
"#;

        let result = parse_markdown(content).unwrap();
        let body = result.scenarios[0].steps[0].body.as_deref().unwrap();
        assert!(body.contains("\"name\": \"Alice\""));
        assert!(body.contains("\"email\": \"alice@example.com\""));
    }

    #[test]
    fn test_multiple_scenarios() {
        let content = r#"# Test

Description here.

<!-- hoshi:spec -->

## Scenario: First

- Given file `a.txt` exists
- When we run command `echo hello`
- Then exit code is `0`

## Scenario: Second

- Given file `b.txt` exists
- When we run command `cat b.txt`
- Then stdout contains `hello`
"#;

        let result = parse_markdown(content).unwrap();
        assert_eq!(result.scenarios.len(), 2);
        assert_eq!(result.scenarios[0].name, "First");
        assert_eq!(result.scenarios[1].name, "Second");
        assert_eq!(result.scenarios[0].steps.len(), 3);
        assert_eq!(result.scenarios[1].steps.len(), 3);
    }
}
