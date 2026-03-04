use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use colored::Colorize;
use hoshi_core::markdown::{inject_spec, parse_markdown};
use hoshi_core::spec::builtin_spec;
use hoshi_llm::{translate_prompt, LlmBackend, TranslateResult};

pub async fn run(file: Option<&str>, model: Option<&str>, force: bool) -> Result<()> {
    let spec = builtin_spec();

    let files = collect_files(file)?;
    if files.is_empty() {
        println!("{}", "No .md files found in hoshi/ directory.".yellow());
        println!("Run {} to create the hoshi/ directory.", "hoshi init".cyan());
        return Ok(());
    }

    // Skip already-translated files unless --force
    let mut to_translate = Vec::new();
    for file_path in &files {
        let content = std::fs::read_to_string(file_path)
            .context(format!("Failed to read {}", file_path.display()))?;
        let md = parse_markdown(&content)?;
        if md.spec.is_some() && !force {
            println!(
                "{} {} — already translated, skipping (use --force to re-translate)",
                "⏭".cyan(),
                file_path.display()
            );
        } else {
            to_translate.push(file_path.clone());
        }
    }

    if to_translate.is_empty() {
        return Ok(());
    }

    let backend = resolve_backend(model)?;
    let context = load_project_context();

    for file_path in &to_translate {
        translate_file(file_path, &backend, &spec, context.as_deref()).await?;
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
    context: Option<&str>,
) -> Result<()> {
    let content =
        std::fs::read_to_string(file_path).context(format!("Failed to read {}", file_path.display()))?;

    let md = parse_markdown(&content)?;

    println!(
        "{} Translating {}...",
        "→".cyan().bold(),
        file_path.display()
    );

    let TranslateResult {
        spec: spec_content,
        warnings,
        missing_steps,
    } = translate_prompt(&md.prompt, spec, backend, context).await?;

    for warning in &warnings {
        println!("  {} {}", "⚠".yellow(), warning);
    }

    if !missing_steps.is_empty() {
        println!(
            "  {} Insufficient step patterns to fully implement this behavior:",
            "⚠".yellow()
        );
        for step in &missing_steps {
            println!("    - {}", step);
        }
        println!(
            "  Consider contributing new step definitions to the project."
        );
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

/// Load project context from AGENTS.md (project root) and hoshi/CONTEXT.md.
/// Returns the combined content, or None if neither file exists.
fn load_project_context() -> Option<String> {
    let mut parts = Vec::new();

    if let Ok(content) = std::fs::read_to_string("AGENTS.md") {
        parts.push(content);
    }

    if let Ok(content) = std::fs::read_to_string("hoshi/CONTEXT.md") {
        parts.push(content);
    }

    if parts.is_empty() {
        None
    } else {
        Some(parts.join("\n\n"))
    }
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
                .filter(|p| {
                    p.extension().map_or(false, |ext| ext == "md")
                        && p.file_name().map_or(true, |name| name != "CONTEXT.md")
                })
                .collect();
            files.sort();
            Ok(files)
        }
    }
}
