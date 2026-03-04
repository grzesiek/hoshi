use hoshi_core::spec::HoshiSpec;
use hoshi_core::types::StepKind;

/// Build the system prompt for the LLM that instructs it how to generate specs.
pub fn build_system_prompt(spec: &HoshiSpec, context: Option<&str>) -> String {
    let mut prompt = String::new();

    prompt.push_str("You are a BDD (Behavior Driven Development) spec generator for the Hoshi framework.\n\n");
    prompt.push_str("Your task is to translate natural language behavior descriptions into structured, ");
    prompt.push_str("executable Given/When/Then scenarios.\n\n");

    prompt.push_str("RULES:\n");
    prompt.push_str("1. You MUST ONLY use the step patterns listed below. Do not invent new patterns.\n");
    prompt.push_str("2. Parameter values MUST be wrapped in backticks (e.g., `value`).\n");
    prompt.push_str("3. Each scenario must start with `## Scenario: <descriptive name>`\n");
    prompt.push_str("4. Steps are list items starting with `- Given`, `- When`, or `- Then`\n");
    prompt.push_str("5. Use `- And` to continue with the same step type (Given/When/Then)\n");
    prompt.push_str("6. Make scenarios specific and testable\n");
    prompt.push_str("7. Use realistic file paths and values that the user would need to create\n");
    prompt.push_str("8. Output ONLY the markdown scenarios starting with `## Scenario:`. Do NOT include any explanation, commentary, preamble, or notes before, between, or after scenarios\n");
    prompt.push_str("9. If the available step patterns are insufficient to fully implement the described behavior, ");
    prompt.push_str("add an HTML comment at the end of your output listing the missing capabilities. Format:\n");
    prompt.push_str("   <!-- hoshi:missing\n");
    prompt.push_str("   - description of missing step pattern 1\n");
    prompt.push_str("   - description of missing step pattern 2\n");
    prompt.push_str("   -->\n");
    prompt.push_str("   Generate the scenarios you CAN express with available patterns, then append this comment.\n\n");

    if let Some(ctx) = context {
        prompt.push_str("PROJECT CONTEXT:\n\n");
        prompt.push_str(ctx);
        prompt.push_str("\n\n");
    }

    prompt.push_str("AVAILABLE STEP PATTERNS:\n\n");

    for step in &spec.steps {
        let kind = match step.kind {
            StepKind::Given => "Given",
            StepKind::When => "When",
            StepKind::Then => "Then",
        };

        prompt.push_str(&format!("  {} {}\n", kind, step.pattern));

        if !step.params.is_empty() {
            let param_desc: Vec<String> = step
                .params
                .iter()
                .map(|p| format!("{}: {}", p.name, p.description))
                .collect();
            prompt.push_str(&format!("    Parameters: {}\n", param_desc.join(", ")));
        }
        prompt.push('\n');
    }

    prompt.push_str("EXAMPLE OUTPUT:\n\n");
    prompt.push_str("## Scenario: Successful data retrieval\n\n");
    prompt.push_str("- Given environment is loaded from `.env`\n");
    prompt.push_str("- Given database is seeded with `data/seed.sql`\n");
    prompt.push_str("- When we run command `curl -s http://localhost:8080/api/data`\n");
    prompt.push_str("- Then exit code is `0`\n");
    prompt.push_str("- Then stdout contains `expected_value`\n");

    prompt
}

/// Build the user message from the prompt section of a markdown file.
pub fn build_user_message(prompt_text: &str) -> String {
    format!(
        "Translate the following behavior description into Hoshi BDD scenarios.\n\
         Use ONLY the step patterns provided in your instructions.\n\
         Wrap all parameter values in backticks.\n\n\
         ---\n\n\
         {prompt_text}"
    )
}
