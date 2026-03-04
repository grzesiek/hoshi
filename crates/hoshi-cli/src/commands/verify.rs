use std::path::{Path, PathBuf};
use anyhow::{Context, Result};
use colored::Colorize;
use hoshi_core::markdown::{parse_markdown, resolve_scenarios};
use hoshi_core::matcher::StepMatcher;
use hoshi_core::runner::{execute_step, StepContext};
use hoshi_core::spec::builtin_spec;
use hoshi_core::types::{ScenarioResult, StepResult, VerifyResult};

pub async fn run(file: Option<&str>, filter: Option<&str>) -> Result<()> {
    let spec = builtin_spec();
    let matcher = StepMatcher::from_spec(&spec)?;

    let files = collect_files(file)?;
    if files.is_empty() {
        println!("{}", "No .md files found in hoshi/ directory.".yellow());
        println!("Run {} to create the hoshi/ directory.", "hoshi init".cyan());
        return Ok(());
    }

    let mut all_results: Vec<VerifyResult> = Vec::new();

    for file_path in &files {
        let result = verify_file(file_path, &spec, &matcher, filter).await?;
        all_results.push(result);
    }

    // Print summary
    println!();
    let total_scenarios: usize = all_results.iter().map(|r| r.scenario_results.len()).sum();
    let total_passed: usize = all_results.iter().map(|r| r.passed_scenarios()).sum();
    let total_failed: usize = all_results.iter().map(|r| r.failed_scenarios()).sum();
    let total_steps: usize = all_results.iter().map(|r| r.total_steps()).sum();

    let summary = format!(
        "Results: {} passed, {} failed ({} scenarios, {} steps)",
        total_passed, total_failed, total_scenarios, total_steps
    );

    if total_failed > 0 {
        println!("{}", summary.red().bold());
        std::process::exit(1);
    } else {
        println!("{}", summary.green().bold());
    }

    Ok(())
}

async fn verify_file(
    file_path: &Path,
    spec: &hoshi_core::spec::HoshiSpec,
    matcher: &StepMatcher,
    filter: Option<&str>,
) -> Result<VerifyResult> {
    let content =
        std::fs::read_to_string(file_path).context(format!("Failed to read {}", file_path.display()))?;

    let md = parse_markdown(&content)?;

    if md.scenarios.is_empty() {
        println!(
            "{} {} — no scenarios found",
            "⚠".yellow(),
            file_path.display()
        );
        return Ok(VerifyResult {
            file: file_path.display().to_string(),
            scenario_results: vec![],
        });
    }

    let scenarios = resolve_scenarios(&md.scenarios, matcher)?;

    // Working dir is the project root (parent of the hoshi/ directory)
    let canonical = std::fs::canonicalize(file_path)?;
    let working_dir = canonical
        .parent()
        .and_then(|p| p.parent())
        .unwrap_or_else(|| Path::new("."));

    println!("{}", file_path.display().to_string().bold().underline());

    let mut scenario_results = Vec::new();

    for scenario in &scenarios {
        if let Some(filter) = filter {
            if !scenario.name.to_lowercase().contains(&filter.to_lowercase()) {
                continue;
            }
        }

        println!("  {}: {}", "Scenario".bold(), scenario.name);

        let mut step_results = Vec::new();
        let mut scenario_failed = false;
        let mut context = StepContext::new();

        for step in &scenario.steps {
            let step_display = format!("    {} {}", step.kind, step.text);

            if scenario_failed {
                println!("{} ... {}", step_display, "SKIPPED".dimmed());
                step_results.push((
                    step.clone(),
                    StepResult::Failed {
                        duration_ms: 0,
                        stderr: "Skipped due to previous failure".to_string(),
                    },
                ));
                continue;
            }

            let result = execute_step(step, spec, working_dir, &mut context).await;

            match result {
                Ok(StepResult::Passed { duration_ms }) => {
                    println!(
                        "{} ... {} ({}ms)",
                        step_display,
                        "OK".green().bold(),
                        duration_ms
                    );
                    step_results.push((step.clone(), StepResult::Passed { duration_ms }));
                }
                Ok(StepResult::Failed {
                    duration_ms,
                    ref stderr,
                }) => {
                    println!("{} ... {}", step_display, "FAIL".red().bold());
                    if !stderr.is_empty() {
                        for line in stderr.lines().take(5) {
                            println!("      {}: {}", "stderr".dimmed(), line);
                        }
                    }
                    step_results.push((
                        step.clone(),
                        StepResult::Failed {
                            duration_ms,
                            stderr: stderr.clone(),
                        },
                    ));
                    scenario_failed = true;
                }
                Err(e) => {
                    println!("{} ... {}", step_display, "ERROR".red().bold());
                    println!("      {}", e.to_string().red());
                    step_results.push((
                        step.clone(),
                        StepResult::Failed {
                            duration_ms: 0,
                            stderr: e.to_string(),
                        },
                    ));
                    scenario_failed = true;
                }
            }
        }

        println!();
        scenario_results.push(ScenarioResult {
            scenario: scenario.clone(),
            step_results,
        });
    }

    Ok(VerifyResult {
        file: file_path.display().to_string(),
        scenario_results,
    })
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
