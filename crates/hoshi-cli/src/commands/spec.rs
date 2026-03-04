use anyhow::Result;
use colored::Colorize;
use hoshi_core::spec::builtin_spec;

pub fn run() -> Result<()> {
    let spec = builtin_spec();

    println!("{}", format!("Hoshi Spec Definition v{}", spec.version).bold());
    println!();

    println!("{}", "Step Patterns:".bold().underline());
    for step in &spec.steps {
        let kind_str = match step.kind {
            hoshi_core::types::StepKind::Given => "given".cyan(),
            hoshi_core::types::StepKind::When => "when".yellow(),
            hoshi_core::types::StepKind::Then => "then".green(),
        };

        // Highlight {param} placeholders in the pattern
        let pattern = highlight_params(&step.pattern);

        println!("  [{kind_str:5}] {pattern}");
        println!("          → run: {}", step.run.dimmed());
        println!();
    }

    println!("{}", "Step Definitions:".bold().underline());
    for run in &spec.runs {
        let args = run.args.join(" ");
        let env_note = run
            .env_from
            .as_ref()
            .map(|e| format!("  (env from {})", e))
            .unwrap_or_default();
        let fail_note = if run.allow_failure {
            "  (may fail)".to_string()
        } else {
            String::new()
        };
        println!(
            "  {:<20} {} {}{}{}",
            run.name.bold(),
            run.command.cyan(),
            args.dimmed(),
            env_note.dimmed(),
            fail_note.yellow()
        );
    }
    println!();

    Ok(())
}

fn highlight_params(pattern: &str) -> String {
    let mut result = String::new();
    let mut rest = pattern;

    while let Some(start) = rest.find('{') {
        if let Some(end) = rest[start..].find('}') {
            result.push_str(&rest[..start]);
            let param = &rest[start..start + end + 1];
            result.push_str(&format!("{}", param.bright_magenta()));
            rest = &rest[start + end + 1..];
        } else {
            break;
        }
    }
    result.push_str(rest);
    result
}
