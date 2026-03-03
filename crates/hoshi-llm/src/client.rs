use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

const ANTHROPIC_API_URL: &str = "https://api.anthropic.com/v1/messages";
const ANTHROPIC_VERSION: &str = "2023-06-01";

#[derive(Debug, Serialize)]
struct Message {
    role: String,
    content: String,
}

#[derive(Debug, Serialize)]
struct MessagesRequest {
    model: String,
    max_tokens: u32,
    system: String,
    messages: Vec<Message>,
}

#[derive(Debug, Deserialize)]
struct MessagesResponse {
    content: Vec<ContentBlock>,
}

#[derive(Debug, Deserialize)]
struct ContentBlock {
    #[serde(rename = "type")]
    content_type: String,
    text: Option<String>,
}

/// Call the Anthropic Messages API with a system prompt and user message.
pub async fn call_anthropic(
    system_prompt: &str,
    user_message: &str,
    api_key: &str,
    model: &str,
) -> Result<String> {
    let client = reqwest::Client::new();

    let request = MessagesRequest {
        model: model.to_string(),
        max_tokens: 4096,
        system: system_prompt.to_string(),
        messages: vec![Message {
            role: "user".to_string(),
            content: user_message.to_string(),
        }],
    };

    let response = client
        .post(ANTHROPIC_API_URL)
        .header("x-api-key", api_key)
        .header("anthropic-version", ANTHROPIC_VERSION)
        .header("content-type", "application/json")
        .json(&request)
        .send()
        .await
        .context("Failed to send request to Anthropic API")?;

    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        anyhow::bail!(
            "Anthropic API returned status {}: {}",
            status,
            body
        );
    }

    let body: MessagesResponse = response
        .json()
        .await
        .context("Failed to parse Anthropic API response")?;

    let text = body
        .content
        .into_iter()
        .filter_map(|b| {
            if b.content_type == "text" {
                b.text
            } else {
                None
            }
        })
        .collect::<Vec<_>>()
        .join("");

    if text.is_empty() {
        anyhow::bail!("Anthropic API returned empty response");
    }

    Ok(text)
}
