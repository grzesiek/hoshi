use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use colored::Colorize;
use hoshi_core::markdown::{inject_spec, parse_markdown};
use hoshi_core::matcher::StepMatcher;
use hoshi_core::spec::builtin_spec;
use hoshi_llm::translate_prompt;

pub async fn run(file: Option<&str>, model: Option<&str>) -> Result<()> {
    let api_key = std::env::var("ANTHROPIC_API_KEY").context(
        "ANTHROPIC_API_KEY environment variable is required for translate.\n\
         Set it with: export ANTHROPIC_API_KEY=your-key-here",
    )?;

    let spec = builtin_spec();
    let matcher = StepMatcher::from_spec(&spec)?;

    let files = collect_files(file)?;
    if files.is_empty() {
        println!("{}", "No .md files found in hoshi/ directory.".yellow());
        println!("Run {} to create the hoshi/ directory.", "hoshi init".cyan());
        return Ok(());
    }

    let model = model.unwrap_or("claude-sonnet-4-20250514");

    for file_path in &files {
        translate_file(file_path, &api_key, model, &spec, &matcher).await?;
    }

    Ok(())
}

async fn translate_file(
    file_path: &Path,
    api_key: &str,
    model: &str,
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

    let spec_content = translate_prompt(&md.prompt, spec, api_key, model).await?;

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
