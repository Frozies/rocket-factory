# factory-core

`factory-core` is the central orchestration crate for `rocket-factory`.

It wires together:

- Schema readers (starting with PostgreSQL)
- The IR (Intermediate Representation) from `factory-ir`
- The codegen engine and backend registry from `factory-codegen`
- Concrete HTTP and DB backends such as `factory-http-axum` and `factory-db-postgres-sqlx`

The goal of `factory-core` is to expose a **small, stable API** that other frontends can call, such as:

- A CLI (factory-cli)
- An HTTP API service
- A background job runner
- Tests and integration tools

`factory-core` should not know about command line parsing, HTTP routing, authentication, or UI. It is the pure service layer.

---

## 🎯 Goals

`factory-core` is responsible for:

- Taking a schema input (file path or string)
- Selecting the right schema parser (PostgreSQL first)
- Producing a validated IR
- Selecting the configured HTTP and DB backends
- Running code generation
- Emitting files to disk or returning them in memory

Key design goals:

- Small and stable public API
- No direct coupling to Axum or sqlx
- Pluggable backends by name
- Clear error reporting for user facing tools
- Ease of unit testing and integration testing

---

## 🧱 Dependencies and Boundaries

`factory-core` sits in the middle of the system and depends on a few lower level crates.

Direct dependencies:

- `factory-ir`
    - Types: `Schema`, `Model`, `Field`, `FieldType`, `Relation`
    - Validation utilities

- `factory-schema-postgres`
    - Functions to parse PostgreSQL schema files
    - Later additional schema parsers will be behind a generic trait

- `factory-codegen`
    - Traits: `HttpBackend`, `DbBackend`, `CodegenBackend`
    - Types: `GeneratedFile`, `GenerationPlan`
    - Backend registry that maps names like "axum" or "postgres-sqlx" to implementations

- Concrete backends (initially):
    - `factory-http-axum`
    - `factory-db-postgres-sqlx`

`factory-core` does not depend on:

- Any CLI library
- Any HTTP framework
- Concrete runtimes beyond what backends need internally

---

## 📦 Module Layout Plan

A suggested module structure for `factory-core`:

    factory-core/
      src/
        lib.rs
        config.rs
        error.rs
        input.rs
        generate.rs
        backends.rs

### `lib.rs`

Re-exports the public API:

- `GeneratorConfig`
- `InputFormat`
- `BackendSelection`
- `GeneratedProject`
- `generate_from_file`
- `generate_from_str`
- `generate_to_memory`

It should contain very little logic and just delegate to `generate.rs`.

### `config.rs`

Holds configuration types for the generator.

Suggested types:

    pub enum InputFormat {
        PostgresSqlFile,
        // Future: MysqlSqlFile,
        // Future: SqliteSchema,
        // Future: MongoJsonSchema,
    }

    pub struct BackendSelection {
        pub http_backend: String,   // "axum"
        pub db_backend: String,     // "postgres-sqlx"
    }

    pub struct GeneratorConfig {
        pub project_name: String,
        pub input_format: InputFormat,
        pub backends: BackendSelection,
        pub extra_options: std::collections::HashMap<String, String>,
    }

`extra_options` leaves room for future flags such as:

- "include_dockerfile" -> "true"
- "include_tests" -> "false"
- "api_prefix" -> "/api"

### `error.rs`

Defines a central error type for factory-core.

Example:

    pub enum CoreError {
        Io(std::io::Error),
        Parse(String),
        Validation(String),
        BackendNotFound(String),
        Codegen(String),
        Unexpected(String),
    }

Implement `Display`, `std::error::Error`, and conversions from subcrate errors.

The idea is that CLI and API frontends can display or serialize a single structured error.

### `input.rs`

Helpers for reading schema input into a string or byte buffer.

Responsibilities:

- Load file from disk
- Verify existence and readability
- Optionally normalize line endings
- Optionally trim comments when needed

This module should be small, but keeps file IO separated from the generation logic.

### `backends.rs`

Responsible for selecting and instantiating backends.

Responsibilities:

- Resolve HTTP backend by name (for example "axum")
- Resolve DB backend by name (for example "postgres-sqlx")
- Combine them into a `CodegenBackend` if that is how `factory-codegen` is structured

Internally it will call into registry helpers from `factory-codegen`, something like:

    pub fn resolve_http_backend(name: &str) -> Result<Box<dyn HttpBackend>, CoreError>
    pub fn resolve_db_backend(name: &str) -> Result<Box<dyn DbBackend>, CoreError>

Later it can support listing options, validating names, and default selection.

### `generate.rs`

This is where the main workflow lives. It uses:

- `config::GeneratorConfig`
- `input` helpers
- `factory-schema-postgres` for parsing
- `factory-ir` for IR representation and validation
- `backends` to get `HttpBackend` and `DbBackend`
- `factory-codegen` to generate files

Example public functions:

    pub fn generate_from_file(
        schema_path: impl AsRef<Path>,
        config: &GeneratorConfig,
        out_dir: impl AsRef<Path>,
    ) -> Result<(), CoreError>

    pub fn generate_from_str(
        schema_str: &str,
        config: &GeneratorConfig,
        out_dir: impl AsRef<Path>,
    ) -> Result<(), CoreError>

    pub fn generate_to_memory(
        schema_str: &str,
        config: &GeneratorConfig,
    ) -> Result<GeneratedProject, CoreError>

Where `GeneratedProject` is something like:

    pub struct GeneratedProject {
        pub files: Vec<GeneratedFile>,
    }

This struct comes from `factory-codegen` or is a thin wrapper around that type.

The internal logic of `generate_from_str` for Postgres MVP might look like:

1. Parse schema string into IR using `factory-schema-postgres`
2. Validate IR using `factory-ir`
3. Resolve HTTP backend (axum) and DB backend (postgres-sqlx)
4. Build a `GenerationPlan` via `factory-codegen`
5. Execute codegen to produce `Vec<GeneratedFile>`
6. Either:
    - Write files to disk (for generate_from_file / generate_from_str)
    - Return them in memory (for generate_to_memory)

---

## 🌱 MVP Scope for factory-core

For the very first version, keep `factory-core` focused and small.

### MVP Features

- InputFormat: only `PostgresSqlFile`
- HTTP backend: only "axum"
- DB backend: only "postgres-sqlx"
- Public functions:
    - `generate_from_file`
    - `generate_to_memory`
- Minimal configuration:
    - `project_name`
    - `input_format` (fixed to Postgres for now)
    - `backends` with defaults

### MVP Flow

1. User calls CLI:

       rocket-factory generate --schema schema.sql --out my_api

2. CLI builds `GeneratorConfig` with:
    - project_name: "my_api"
    - input_format: PostgresSqlFile
    - backends: { http_backend: "axum", db_backend: "postgres-sqlx" }

3. CLI calls:

       factory_core::generate_from_file("schema.sql", &config, "./my_api")

4. `factory-core`:
    - Reads file contents
    - Calls Postgres parser to get `Schema`
    - Validates `Schema`
    - Resolves axum and postgres-sqlx backends
    - Generates project files
    - Writes them into `./my_api`

---

## 🔍 Testing Plan for factory-core

Tests should focus on behavior and integration, not internal details.

### Unit tests

- `config.rs`:
    - Default values and validation of backends
- `backends.rs`:
    - Resolving existing backends
    - Failing for unknown backend names with clear errors
- `generate.rs` (with mock backends):
    - That it calls parser, validation, and codegen in the right order
    - That errors in parsing or validation are propagated

### Integration tests

Use a small Postgres test schema such as:

- One table with simple PK
- Two tables with a foreign key
- A small enum and jsonb field

Steps:

1. Load the schema into a string
2. Call `generate_to_memory`
3. Assert the returned `GeneratedProject` contains:
    - A `Cargo.toml` file
    - A `src/main.rs` file
    - A `src/models.rs` file
4. Optionally write the files to a temp directory and:
    - Run `cargo check` via a test harness (optional later step)

---

## 📌 Summary

`factory-core` is the high level API for rocket-factory. It should:

- Provide a simple way to go from "schema file + config" to "generated project"
- Hide the complexity of parsers and backends
- Stay small, stable, and easy to embed in other tools
- Make it trivial to add new schema parsers and backends over time

Once this plan is implemented, you can:

- Wire factory-cli on top of it with a very thin main.rs
- Later create an HTTP service using the same library
- Confidently grow the number of backends and input formats without touching frontends
