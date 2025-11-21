pub mod ir;
pub mod schema_parser;
pub mod validation;
pub mod factories;
pub mod util;
pub mod api;

use anyhow::{Context, Result};
use std::fs;
use std::path::Path;

use crate::factories::FileFactory;

/// Generate a Rocket.rs project from a parsed `Schema` into `out_dir`.
pub fn generate_project(schema: &crate::ir::Schema, out_dir: &Path) -> Result<()> {
    if !out_dir.exists() {
        fs::create_dir_all(out_dir)
            .with_context(|| format!("Failed to create output directory {}", out_dir.display()))?;
    }

    let factories: Vec<Box<dyn FileFactory>> = vec![
        Box::new(crate::factories::cargo_toml_factory::CargoTomlFactory),
        Box::new(crate::factories::main_rs_factory::MainRsFactory),
        Box::new(crate::factories::db_factory::DbModuleFactory),
        Box::new(crate::factories::model_factory::ModelsFactory),
        Box::new(crate::factories::routes_mod_factory::RoutesModFactory),
        Box::new(crate::factories::single_resource_routes_factory::SingleResourceRoutesFactory),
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

/// Convenience wrapper that parses a schema file, validates it, and generates the project.
pub fn run_generate(schema_path: &Path, out_dir: &Path) -> Result<()> {
    println!("Reading schema from {}", schema_path.display());
    let schema: crate::ir::Schema = crate::schema_parser::parse_schema_file(schema_path)?;

    println!("Validating schema...");
    crate::validation::validate_schema(&schema).context("Schema validation failed")?;

    println!("Generating Rocket.rs project into {}", out_dir.display());
    generate_project(&schema, out_dir)?;

    println!();
    println!("Generated Rocket API project at {}", out_dir.display());
    println!("Next steps:");
    println!("  cd {} && cargo run", out_dir.display());

    Ok(())
}
