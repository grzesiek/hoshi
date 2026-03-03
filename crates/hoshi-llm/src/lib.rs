pub mod client;
pub mod parse;
pub mod prompt;

use anyhow::Result;
use hoshi_core::spec::HoshiSpec;

use crate::client::call_anthropic;
use crate::parse::validate_spec_output;
use crate::prompt::{build_system_prompt, build_user_message};

/// Translate a prompt section into a spec using the LLM.
/// Returns the generated spec markdown text.
pub async fn translate_prompt(
    prompt_text: &str,
    spec: &HoshiSpec,
    api_key: &str,
    model: &str,
) -> Result<String> {
    let system_prompt = build_system_prompt(spec);
    let user_message = build_user_message(prompt_text);

    let raw_output = call_anthropic(&system_prompt, &user_message, api_key, model).await?;

    let matcher = hoshi_core::matcher::StepMatcher::from_spec(spec)?;
    let (cleaned, warnings) = validate_spec_output(&raw_output, &matcher)?;

    for warning in &warnings {
        eprintln!("Warning: {}", warning);
    }

    Ok(cleaned)
}
