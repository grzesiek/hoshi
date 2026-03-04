use clap::{Parser, Subcommand};

mod commands;

#[derive(Parser)]
#[command(
    name = "hoshi",
    about = "Hoshi — Behavior Driven Development for the AI era",
    version
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Create hoshi/ directory with example.md in current project
    Init,

    /// Print the built-in spec definition (step patterns + step definitions)
    Spec,

    /// Translate markdown prompt to executable spec using LLM
    Translate {
        /// Path to a specific .md file (defaults to all files in hoshi/)
        file: Option<String>,

        /// Override LLM model
        #[arg(long)]
        model: Option<String>,

        /// Re-translate even if spec section already exists
        #[arg(long)]
        force: bool,
    },

    /// List all scenarios from spec files
    List {
        /// Path to a specific .md file (defaults to all files in hoshi/)
        file: Option<String>,
    },

    /// Verify specs by executing scenarios
    Verify {
        /// Path to a specific .md file (defaults to all files in hoshi/)
        file: Option<String>,

        /// Filter scenarios by name pattern
        #[arg(long)]
        filter: Option<String>,
    },
}

#[tokio::main]
async fn main() {
    ctrlc::set_handler(|| std::process::exit(130))
        .expect("Failed to set Ctrl+C handler");

    let cli = Cli::parse();

    let result = match cli.command {
        Commands::Init => commands::init::run(),
        Commands::Spec => commands::spec::run(),
        Commands::Translate { ref file, ref model, force } => {
            commands::translate::run(
                file.as_deref(),
                model.as_deref(),
                force,
            )
            .await
        }
        Commands::List { ref file } => commands::list::run(file.as_deref()),
        Commands::Verify { ref file, ref filter } => {
            commands::verify::run(
                file.as_deref(),
                filter.as_deref(),
            )
            .await
        }
    };

    if let Err(e) = result {
        eprintln!("{}: {:#}", colored::Colorize::red("Error"), e);
        std::process::exit(1);
    }
}
