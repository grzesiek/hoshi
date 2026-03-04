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

/// Result of translating a prompt into a spec.
pub struct TranslateResult {
    /// The generated spec markdown text.
    pub spec: String,
    /// Warnings about steps that don't match known patterns.
    pub warnings: Vec<String>,
    /// Step capabilities the LLM identified as missing.
    pub missing_steps: Vec<String>,
}

/// Translate a prompt section into a spec using the LLM.
pub async fn translate_prompt(
    prompt_text: &str,
    spec: &HoshiSpec,
    backend: &LlmBackend<'_>,
    context: Option<&str>,
) -> Result<TranslateResult> {
    let system_prompt = build_system_prompt(spec, context);
    let user_message = build_user_message(prompt_text);

    let raw_output = match backend {
        LlmBackend::Api { api_key, model } => {
            call_anthropic(&system_prompt, &user_message, api_key, model).await?
        }
        LlmBackend::Cli => call_claude_cli(&system_prompt, &user_message).await?,
    };

    let matcher = hoshi_core::matcher::StepMatcher::from_spec(spec)?;
    let (cleaned, warnings, missing_steps) = validate_spec_output(&raw_output, &matcher)?;

    Ok(TranslateResult {
        spec: cleaned,
        warnings,
        missing_steps,
    })
}
