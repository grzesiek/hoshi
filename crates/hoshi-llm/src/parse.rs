use anyhow::Result;
use hoshi_core::matcher::StepMatcher;
use hoshi_core::markdown::parse_markdown;

/// Validate that LLM-generated spec text contains only valid step patterns.
/// Returns the cleaned spec text and a list of any warnings.
pub fn validate_spec_output(
    raw_output: &str,
    matcher: &StepMatcher,
) -> Result<(String, Vec<String>)> {
    let mut warnings = Vec::new();

    // Strip any markdown code fences the LLM might have wrapped it in
    let cleaned = strip_code_fences(raw_output);

    // Try parsing as a spec section
    let test_content = format!("# Validation\n\n<!-- hoshi:spec -->\n\n{}", cleaned);
    let md = parse_markdown(&test_content)?;

    for scenario in &md.scenarios {
        for step in &scenario.steps {
            if let Err(_) = matcher.match_step(&step.text) {
                warnings.push(format!(
                    "Scenario '{}': step doesn't match any pattern: {}",
                    scenario.name, step.text
                ));
            }
        }
    }

    Ok((cleaned, warnings))
}

/// Strip markdown code fences if the LLM wrapped its output in them.
fn strip_code_fences(text: &str) -> String {
    let trimmed = text.trim();

    // Check for ```markdown ... ``` or ``` ... ```
    if trimmed.starts_with("```") {
        let lines: Vec<&str> = trimmed.lines().collect();
        if lines.len() >= 2 && lines.last().map_or(false, |l| l.trim() == "```") {
            // Skip first and last line
            return lines[1..lines.len() - 1].join("\n");
        }
    }

    trimmed.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_strip_code_fences() {
        let input = "```markdown\n## Scenario: Test\n\n- Given file `a.txt` exists\n```";
        let result = strip_code_fences(input);
        assert!(result.starts_with("## Scenario:"));
        assert!(!result.contains("```"));
    }

    #[test]
    fn test_strip_code_fences_no_fences() {
        let input = "## Scenario: Test\n\n- Given file `a.txt` exists";
        let result = strip_code_fences(input);
        assert_eq!(result, input);
    }
}
