mod ir;
mod schema_parser;
mod validation;
mod factories;
mod util;

use crate::ir::Schema;
use crate::factories::{
    cargo_toml_factory::CargoTomlFactory,
    main_rs_factory::MainRsFactory,
    db_factory::DbModuleFactory,
    routes_mod_factory::RoutesModFactory,
    single_resource_routes_factory::SingleResourceRoutesFactory,
    FileFactory,
};
use crate::schema_parser::parse_schema_file;
use crate::validation::validate_schema;
use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use std::fs;
use std::path::{Path, PathBuf};
use crate::factories::model_factory::ModelsFactory;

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
        Commands::Generate { schema, out } => run_generate(&schema, &out)?,
    }

    Ok(())
}

fn run_generate(schema_path: &Path, out_dir: &Path) -> Result<()> {
    println!("Reading schema from {}", schema_path.display());
    let schema: Schema = parse_schema_file(schema_path)?;

    println!("Validating schema...");
    validate_schema(&schema).context("Schema validation failed")?;

    println!("Generating Rocket.rs project into {}", out_dir.display());
    generate_project(&schema, out_dir)?;

    println!();
    println!("Generated Rocket API project at {}", out_dir.display());
    println!("Next steps:");
    println!("  cd {} && cargo run", out_dir.display());

    Ok(())
}

fn generate_project(schema: &Schema, out_dir: &Path) -> Result<()> {
    if !out_dir.exists() {
        fs::create_dir_all(out_dir)
            .with_context(|| format!("Failed to create output directory {}", out_dir.display()))?;
    }

    let factories: Vec<Box<dyn FileFactory>> = vec![
        Box::new(CargoTomlFactory),
        Box::new(MainRsFactory),
        Box::new(DbModuleFactory),
        Box::new(ModelsFactory),
        Box::new(RoutesModFactory),
        Box::new(SingleResourceRoutesFactory),
    ];

    let mut generated_files = Vec::new();
    for factory in factories {
        let mut files = factory.render(schema);
        generated_files.append(&mut files);
    }

    for file in generated_files {
        let target_path = out_dir.join(file.path);
        if let Some(parent) = target_path.parent() {
            fs::create_dir_all(parent).with_context(|| {
                format!("Failed to create directory {}", parent.display())
            })?;
        }
        fs::write(&target_path, file.contents).with_context(|| {
            format!("Failed to write file {}", target_path.display())
        })?;
    }

    Ok(())
}
