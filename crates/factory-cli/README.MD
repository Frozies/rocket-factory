# factory-cli

`factory-cli` is the command line frontend for `rocket-factory`.

It provides a simple `rocket-factory` executable that:

- Accepts a PostgreSQL schema file as input
- Uses `factory-core` to parse and validate the schema
- Runs code generation using Axum and Postgres backends
- Writes a complete Rust API project to disk

The CLI is intentionally thin. All business logic lives in `factory-core`. The CLI is responsible only for:

- Argument parsing
- Friendly console output
- Exit codes

---

## 🎯 Goals

- One command to go from schema to runnable project
- Stable, human friendly interface for local use
- Thin wrapper over `factory-core` with minimal logic
- Easy to extend with new subcommands later

---

## 🧩 Responsibilities

`factory-cli` should:

- Accept paths to schema files and output directories
- Build a `GeneratorConfig` for `factory-core`
- Select sensible defaults for HTTP and DB backends
- Show clear messages on success or failure
- Provide help and version information

`factory-cli` should not:

- Know how to parse SQL itself
- Know about Axum or sqlx details
- Implement any code generation by hand

---

## 🔧 Command Design

### Binary name

The binary is:

    rocket-factory

Installed via:

    cargo install rocket-factory-cli

### Primary command

    rocket-factory generate --schema schema.sql --out my_api

Options:

- `--schema <PATH>`  
  Path to the input PostgreSQL schema file.

- `--out <PATH>`  
  Output directory where the Rust project will be generated.

- `--project-name <NAME>` (optional)  
  Name of the generated Cargo project. Defaults to the directory name of `--out`.

- `--http-backend <NAME>` (optional, default: `axum`)  
  Name of the HTTP backend to use. Initially only `axum` is supported, but the CLI is built to allow more backends later.

- `--db-backend <NAME>` (optional, default: `postgres-sqlx`)  
  Name of the database backend to use. Initially only `postgres-sqlx` is supported.

- `--input-format <FORMAT>` (optional, default: `postgres-sql-file`)  
  Input format hint. For MVP this is fixed to PostgreSQL schema files, but the CLI will accept additional formats later.

### Example usage

Basic example:

    rocket-factory generate \
        --schema schema.sql \
        --out my_api

With explicit project name:

    rocket-factory generate \
        --schema schema.sql \
        --out ./services/billing-api \
        --project-name billing-api

With explicit backend selection (future safe):

    rocket-factory generate \
        --schema schema.sql \
        --out my_api \
        --http-backend axum \
        --db-backend postgres-sqlx

### Help and version

Standard flags:

    rocket-factory --help
    rocket-factory --version

---

## 📦 Implementation Plan

Use `clap` for argument parsing.

Suggested crate structure:

    factory-cli/
      src/
        main.rs
        opts.rs
        output.rs

### `opts.rs`

Defines the CLI argument struct and Clap integration.

Example:

    pub struct GenerateOpts {
        pub schema: PathBuf,
        pub out: PathBuf,
        pub project_name: Option<String>,
        pub http_backend: Option<String>,
        pub db_backend: Option<String>,
        pub input_format: Option<String>,
    }

And a top level enum:

    pub enum Command {
        Generate(GenerateOpts),
    }

### `output.rs`

Helpers for printing:

- Step messages such as:
    - "Reading schema from ..."
    - "Validating schema"
    - "Generating project into ..."
- Error messages that include context and suggestions

### `main.rs`

Responsible for:

1. Parsing arguments into `Command`
2. Matching on the command
3. Building a `GeneratorConfig` for `factory-core`
4. Calling `factory_core::generate_from_file`
5. Handling any `CoreError` and mapping it to:
    - Exit code 0 on success
    - Non zero exit code on error
6. Printing a short success message such as:

       Generated project at ./my_api
       Next steps:
         cd ./my_api
         cargo run

---

## 🔗 Interaction with factory-core

`factory-cli` constructs a `GeneratorConfig` like:

    let config = GeneratorConfig {
        project_name,
        input_format: InputFormat::PostgresSqlFile,
        backends: BackendSelection {
            http_backend: http_backend.unwrap_or_else(|| "axum".to_string()),
            db_backend: db_backend.unwrap_or_else(|| "postgres-sqlx".to_string()),
        },
        extra_options: HashMap::new(),
    };

Then calls:

    factory_core::generate_from_file(&schema_path, &config, &out_dir)

Errors from `factory-core` are caught and rendered as readable messages for the user.

---

## 🧪 Testing Plan

### Unit tests

- Argument parsing:
    - Missing required flags should produce errors
    - `--schema` and `--out` must be present
    - Optional flags parsed correctly

- Config building:
    - Default http_backend and db_backend are applied when not provided
    - Explicit values override defaults

### Integration tests

- Use a small fixed `schema.sql` in test fixtures
- Run a test harness that:
    1. Creates a temporary output directory
    2. Invokes `factory_core::generate_to_memory` directly in tests or
       uses `generate_from_file` with a temporary path
    3. Verifies that:
        - A Cargo.toml file exists
        - src/main.rs exists
        - src/models.rs exists

Later you can add CLI level integration tests using `assert_cmd` and `tempfile` to ensure:

- CLI exits with status 0 on success
- CLI exits with non zero on missing schema file
- CLI prints reasonable help text

---

## 🚀 Roadmap for factory-cli

- Add a `list-backends` command
- Add a `validate` command that only parses and validates schema without generation
- Add a `plan` command that prints a summary of what would be generated
- Add quiet and verbose logging flags
- Add JSON output mode for machine readable integrations

---

## ✅ Summary

`factory-cli` is the user facing entrypoint for rocket-factory. It should:

- Stay thin and dumb
- Delegate all heavy lifting to `factory-core`
- Provide a friendly, stable command line interface
- Make going from `schema.sql` to a runnable Axum project a single command operation
