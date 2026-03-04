use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use colored::Colorize;
use hoshi_core::markdown::parse_markdown;

pub fn run(file: Option<&str>) -> Result<()> {
    let files = collect_files(file)?;
    if files.is_empty() {
        println!("{}", "No .md files found in hoshi/ directory.".yellow());
        println!("Run {} to create the hoshi/ directory.", "hoshi init".cyan());
        return Ok(());
    }

    for file_path in &files {
        list_file(file_path)?;
    }

    Ok(())
}

fn list_file(file_path: &Path) -> Result<()> {
    let content =
        std::fs::read_to_string(file_path).context(format!("Failed to read {}", file_path.display()))?;

    let md = parse_markdown(&content)?;

    if md.scenarios.is_empty() {
        return Ok(());
    }

    println!("{}", file_path.display().to_string().bold().underline());
    for scenario in &md.scenarios {
        println!("  {}", scenario.name.cyan());
    }
    println!();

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
