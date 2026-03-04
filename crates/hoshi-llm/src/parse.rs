use anyhow::Result;
use hoshi_core::matcher::StepMatcher;
use hoshi_core::markdown::parse_markdown;

/// Validate that LLM-generated spec text contains only valid step patterns.
/// Returns the cleaned spec text (without the missing-steps comment),
/// a list of any warnings, and a list of missing step descriptions.
pub fn validate_spec_output(
    raw_output: &str,
    matcher: &StepMatcher,
) -> Result<(String, Vec<String>, Vec<String>)> {
    let mut warnings = Vec::new();

    // Strip any markdown code fences the LLM might have wrapped it in
    let cleaned = strip_code_fences(raw_output);

    // Strip any preamble text the LLM added before the first scenario
    let cleaned = strip_preamble(&cleaned);

    // Extract missing step descriptions from <!-- hoshi:missing --> comment
    let (cleaned, missing) = extract_missing_steps(&cleaned);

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

    Ok((cleaned, warnings, missing))
}

/// Extract `<!-- hoshi:missing ... -->` comment from generated output.
/// Returns the text with the comment removed and a list of missing step descriptions.
fn extract_missing_steps(text: &str) -> (String, Vec<String>) {
    let Some(start) = text.find("<!-- hoshi:missing") else {
        return (text.to_string(), vec![]);
    };
    let Some(end) = text[start..].find("-->") else {
        return (text.to_string(), vec![]);
    };

    let comment = &text[start..start + end + 3];
    let inner = comment
        .trim_start_matches("<!-- hoshi:missing")
        .trim_end_matches("-->");

    let missing: Vec<String> = inner
        .lines()
        .map(|l| l.trim().trim_start_matches("- ").trim().to_string())
        .filter(|l| !l.is_empty())
        .collect();

    let cleaned = format!("{}{}", &text[..start], text[start + end + 3..].trim_end());
    (cleaned.trim_end().to_string(), missing)
}

/// Strip any preamble text before the first `## Scenario:` heading.
/// LLMs sometimes add commentary despite being told not to.
fn strip_preamble(text: &str) -> String {
    if let Some(pos) = text.find("## Scenario:") {
        text[pos..].to_string()
    } else {
        text.to_string()
    }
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

    #[test]
    fn test_extract_missing_steps() {
        let input = "## Scenario: Test\n\n- When we run command `echo hi`\n\n<!-- hoshi:missing\n- ability to check HTTP response headers\n- ability to wait for async events\n-->";
        let (cleaned, missing) = extract_missing_steps(input);
        assert!(!cleaned.contains("hoshi:missing"));
        assert_eq!(missing.len(), 2);
        assert_eq!(missing[0], "ability to check HTTP response headers");
        assert_eq!(missing[1], "ability to wait for async events");
    }

    #[test]
    fn test_strip_preamble() {
        let input = "This is a clap CLI — running without a subcommand will print help to stderr and exit with code 2. Let me write the spec:\n\n## Scenario: Test\n\n- When we run command `echo hi`";
        let result = strip_preamble(input);
        assert!(result.starts_with("## Scenario:"));
        assert!(!result.contains("clap CLI"));
    }

    #[test]
    fn test_strip_preamble_no_preamble() {
        let input = "## Scenario: Test\n\n- When we run command `echo hi`";
        let result = strip_preamble(input);
        assert_eq!(result, input);
    }

    #[test]
    fn test_extract_missing_steps_none() {
        let input = "## Scenario: Test\n\n- When we run command `echo hi`";
        let (cleaned, missing) = extract_missing_steps(input);
        assert_eq!(cleaned, input);
        assert!(missing.is_empty());
    }
}
