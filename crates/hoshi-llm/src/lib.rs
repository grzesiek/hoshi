pub mod client;
pub mod parse;
pub mod prompt;

use anyhow::Result;
use hoshi_core::spec::HoshiSpec;

use crate::client::{call_anthropic, call_claude_cli};
use crate::parse::validate_spec_output;
use crate::prompt::{build_system_prompt, build_user_message};

/// How to call the LLM.
pub enum LlmBackend<'a> {
    /// Use the Anthropic HTTP API with the given key and model.
    Api { api_key: &'a str, model: &'a str },
    /// Shell out to the `claude` CLI binary.
    Cli,
}

/// Translate a prompt section into a spec using the LLM.
/// Returns the generated spec markdown text.
pub async fn translate_prompt(
    prompt_text: &str,
    spec: &HoshiSpec,
    backend: &LlmBackend<'_>,
) -> Result<String> {
    let system_prompt = build_system_prompt(spec);
    let user_message = build_user_message(prompt_text);

    let raw_output = match backend {
        LlmBackend::Api { api_key, model } => {
            call_anthropic(&system_prompt, &user_message, api_key, model).await?
        }
        LlmBackend::Cli => call_claude_cli(&system_prompt, &user_message).await?,
    };

    let matcher = hoshi_core::matcher::StepMatcher::from_spec(spec)?;
    let (cleaned, warnings) = validate_spec_output(&raw_output, &matcher)?;

    for warning in &warnings {
        eprintln!("Warning: {}", warning);
    }

    Ok(cleaned)
}
