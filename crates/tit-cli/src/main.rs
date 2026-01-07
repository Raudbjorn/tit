//! TIT CLI - Terminal Issue Tracker command-line interface.

use clap::{Parser, Subcommand};
use tracing_subscriber::EnvFilter;

/// Terminal Issue Tracker - AI-powered development orchestration.
#[derive(Parser)]
#[command(name = "tit")]
#[command(author, version, about, long_about = None)]
struct Cli {
    /// Increase verbosity (-v, -vv, -vvv).
    #[arg(short, long, action = clap::ArgAction::Count, global = true)]
    verbose: u8,

    /// Suppress output.
    #[arg(short, long, global = true)]
    quiet: bool,

    /// Config file path.
    #[arg(long, global = true)]
    config: Option<std::path::PathBuf>,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize TIT in current directory.
    Init {
        /// Skip GitHub setup.
        #[arg(long)]
        local_only: bool,
    },

    /// Show current status.
    Status {
        /// Show detailed status.
        #[arg(short, long)]
        detailed: bool,
    },

    /// Show version information.
    Version,
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    // Setup logging
    let filter = match cli.verbose {
        0 => "warn",
        1 => "info",
        2 => "debug",
        _ => "trace",
    };

    if !cli.quiet {
        tracing_subscriber::fmt()
            .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| filter.into()))
            .init();
    }

    match cli.command {
        Commands::Init { local_only } => {
            println!("Initializing TIT...");
            if local_only {
                println!("  (local only, skipping GitHub setup)");
            }

            // Create .tit directory
            std::fs::create_dir_all(".tit")?;

            // Create default config
            let config = tit_config::Config::default();
            config.save()?;

            println!("TIT initialized successfully!");
            println!("  Created: .tit/");
            println!("  Created: tit.toml");
        }

        Commands::Status { detailed } => {
            println!("TIT Status");
            println!("==========");

            if detailed {
                println!("\nNo active features or tasks.");
            } else {
                println!("Use --detailed for more information.");
            }
        }

        Commands::Version => {
            println!("tit {}", env!("CARGO_PKG_VERSION"));
        }
    }

    Ok(())
}
