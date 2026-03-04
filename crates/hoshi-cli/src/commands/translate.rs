use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use colored::Colorize;
use hoshi_core::markdown::{inject_spec, parse_markdown};
use hoshi_core::matcher::StepMatcher;
use hoshi_core::spec::builtin_spec;
use hoshi_llm::{translate_prompt, LlmBackend};

pub async fn run(file: Option<&str>, model: Option<&str>) -> Result<()> {
    let backend = resolve_backend(model)?;

    let spec = builtin_spec();
    let matcher = StepMatcher::from_spec(&spec)?;

    let files = collect_files(file)?;
    if files.is_empty() {
        println!("{}", "No .md files found in hoshi/ directory.".yellow());
        println!("Run {} to create the hoshi/ directory.", "hoshi init".cyan());
        return Ok(());
    }

    for file_path in &files {
        translate_file(file_path, &backend, &spec, &matcher).await?;
    }

    Ok(())
}

/// Determine which LLM backend to use:
/// 1. If ANTHROPIC_API_KEY is set, use the API directly.
/// 2. If `claude` CLI is available on PATH, shell out to it.
/// 3. Otherwise, return an error.
fn resolve_backend(model: Option<&str>) -> Result<LlmBackend<'static>> {
    if let Ok(api_key) = std::env::var("ANTHROPIC_API_KEY") {
        let model = model.unwrap_or("claude-sonnet-4-20250514");
        // Leak the strings so they live for 'static — these are one-shot CLI values.
        let api_key: &'static str = Box::leak(api_key.into_boxed_str());
        let model: &'static str = Box::leak(model.to_string().into_boxed_str());
        return Ok(LlmBackend::Api { api_key, model });
    }

    if claude_cli_available() {
        return Ok(LlmBackend::Cli);
    }

    anyhow::bail!(
        "No LLM backend available.\n\
         Either set ANTHROPIC_API_KEY or install the `claude` CLI.\n\
         \n\
         Option 1: export ANTHROPIC_API_KEY=your-key-here\n\
         Option 2: install `claude` from https://docs.anthropic.com/en/docs/claude-code"
    )
}

/// Check whether the `claude` CLI binary is available on PATH.
fn claude_cli_available() -> bool {
    std::process::Command::new("claude")
        .arg("--version")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

async fn translate_file(
    file_path: &Path,
    backend: &LlmBackend<'_>,
    spec: &hoshi_core::spec::HoshiSpec,
    matcher: &StepMatcher,
) -> Result<()> {
    let content =
        std::fs::read_to_string(file_path).context(format!("Failed to read {}", file_path.display()))?;

    let md = parse_markdown(&content)?;

    println!(
        "{} Translating {}...",
        "→".cyan().bold(),
        file_path.display()
    );

    let spec_content = translate_prompt(&md.prompt, spec, backend).await?;

    // Validate generated steps match known patterns
    let test_md = format!("# Validation\n\n<!-- hoshi:spec -->\n\n{}", spec_content);
    let test_parsed = parse_markdown(&test_md)?;
    for scenario in &test_parsed.scenarios {
        for step in &scenario.steps {
            match matcher.match_step(&step.text) {
                Ok(_) => {}
                Err(_) => {
                    println!(
                        "  {} Generated step doesn't match any pattern: {}",
                        "⚠".yellow(),
                        step.text
                    );
                }
            }
        }
    }

    let new_content = inject_spec(&content, &spec_content);
    std::fs::write(file_path, &new_content)
        .context(format!("Failed to write {}", file_path.display()))?;

    println!(
        "  {} Spec section written to {}",
        "✓".green().bold(),
        file_path.display()
    );

    Ok(())
}

fn collect_files(file: Option<&str>) -> Result<Vec<PathBuf>> {
    match file {
        Some(path) => {
            let p = PathBuf::from(path);
            if !p.exists() {
                anyhow::bail!("File not found: {}", path);
            }
            Ok(vec![p])
        }
        None => {
            let hoshi_dir = Path::new("hoshi");
            if !hoshi_dir.exists() {
                return Ok(vec![]);
            }
            let mut files: Vec<PathBuf> = std::fs::read_dir(hoshi_dir)?
                .filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| p.extension().map_or(false, |ext| ext == "md"))
                .collect();
            files.sort();
            Ok(files)
        }
    }
}
