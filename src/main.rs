mod ir;
mod schema_parser;
mod validation;
mod factories;
mod util;

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

/// Simple CLI for generating Rocket.rs APIs from a YAML schema file.
#[derive(Parser, Debug)]
#[command(name = "schema_to_rocket")]
#[command(version)]
#[command(about = "Generate Rocket.rs API projects from YAML schema definitions")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Generate a Rocket.rs API project from a schema file
    Generate {
        /// Path to the schema YAML file
        #[arg(long)]
        schema: PathBuf,
        /// Output directory for the generated Rocket project
        #[arg(long)]
        out: PathBuf,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Generate { schema, out } => {
            rocket_factory::run_generate(&schema, &out)?;
        }
    }

    Ok(())
}
