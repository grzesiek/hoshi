use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use colored::Colorize;

const EXAMPLE_MD: &str = r#"# Example Behavior

Describe the behavior you want to test in plain English here.
For example: Users should be able to run a simple echo command
and verify its output.

<!-- hoshi:spec -->

## Scenario: Echo command works

- Given environment is loaded from `.env`
- When we run command `echo hello hoshi`
- Then exit code is `0`
- Then stdout contains `hello hoshi`
"#;

pub fn run() -> Result<()> {
    let hoshi_dir = Path::new("hoshi");

    if hoshi_dir.exists() {
        println!(
            "{} hoshi/ directory already exists",
            "Warning:".yellow().bold()
        );
        return Ok(());
    }

    fs::create_dir(hoshi_dir).context("Failed to create hoshi/ directory")?;
    fs::write(hoshi_dir.join("example.md"), EXAMPLE_MD)
        .context("Failed to write example.md")?;

    println!("{} Created hoshi/ directory with example.md", "✓".green().bold());
    println!();
    println!("Next steps:");
    println!("  1. Edit {} to describe your behavior", "hoshi/example.md".cyan());
    println!("  2. Run {} to see available step patterns", "hoshi spec".cyan());
    println!("  3. Run {} to translate your descriptions", "hoshi translate".cyan());
    println!("  4. Run {} to execute the specs", "hoshi verify".cyan());

    Ok(())
}
