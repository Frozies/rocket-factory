# factory-codegen

`factory-codegen` is the core code generation engine for `rocket-factory`.

It takes a validated schema IR (Intermediate Representation) and uses pluggable backends to generate complete Rust projects. It does not know about command line flags or HTTP routing, and it does not parse SQL. Its only concern is turning IR into a set of `GeneratedFile` values that can be written to disk or used in memory.

`factory-codegen` defines the traits and abstractions that all concrete backends implement, such as the Axum HTTP backend and the Postgres sqlx backend.

---

## 🎯 Goals

`factory-codegen` is responsible for:

- Defining the common traits for backends:
    - HTTP backend (routes, main, handlers)
    - Database backend (db module, queries, types)
    - Combined codegen backend (project layout, glue)
- Accepting a `Schema` from `factory-ir` and producing a `GenerationPlan`
- Producing a list of `GeneratedFile` items for the project
- Providing a backend registry that can look up backends by name
- Staying independent of any specific framework or database

Key design goals:

- Separate core codegen logic from concrete frameworks
- Make it easy to add new HTTP and DB backends
- Keep the interface stable so `factory-core` can rely on it
- Allow backends to be tested in isolation

---

## 🧱 Dependencies and Boundaries

Direct dependencies:

- `factory-ir`
    - Uses `Schema`, `Model`, `Field`, `FieldType`, `Relation`
    - Uses IR validation as a precondition

`factory-codegen` should not depend directly on:

- Axum, Rocket, Actix
- sqlx or any specific database driver
- CLI or HTTP server crates

Concrete backends such as `factory-http-axum` and `factory-db-postgres-sqlx` will depend on this crate and on their own framework specific crates.

---

## 🧩 Core Types and Traits

The central job of `factory-codegen` is to define:

- A unified representation of generated files
- A plan that backends can build
- Traits that backends must implement

### `GeneratedFile`

A simple representation of a file that will be written to disk or returned in memory.

Example:

    pub struct GeneratedFile {
        pub path: String,
        pub contents: String,
    }

Paths are relative to the root of the generated project.

### `GenerationPlan`

Represents the overall codegen output and optional metadata.

Example:

    pub struct GenerationPlan {
        pub project_name: String,
        pub files: Vec<GeneratedFile>,
        // optional: warnings, notes, backend metadata
    }

`GenerationPlan` can be extended later with additional information, such as hints for CI or deployment.

### `HttpBackend`

Defines how an HTTP backend should generate its files.

Example sketch:

    pub trait HttpBackend {
        fn name(&self) -> &'static str;

        fn generate_http_layer(
            &self,
            schema: &Schema,
            project_name: &str,
        ) -> Vec<GeneratedFile>;
    }

The Axum backend, for example, will generate:

- src/main.rs
- src/routes/mod.rs
- src/routes/<resource>.rs
- any HTTP specific helpers

### `DbBackend`

Defines how a database backend should generate its files.

Example sketch:

    pub trait DbBackend {
        fn name(&self) -> &'static str;

        fn generate_db_layer(
            &self,
            schema: &Schema,
            project_name: &str,
        ) -> Vec<GeneratedFile>;
    }

The Postgres sqlx backend, for example, will generate:

- src/db.rs
- possibly migration files
- optional type mapping helpers

### `CodegenBackend`

Combines HTTP and DB backends into a full project generator.

Example sketch:

    pub trait CodegenBackend {
        fn name(&self) -> &'static str;

        fn generate_project(
            &self,
            schema: &Schema,
            project_name: &str,
        ) -> GenerationPlan;
    }

A simple implementation can internally hold a `Box<dyn HttpBackend>` and a `Box<dyn DbBackend>`, and glue their file sets together, adding Cargo.toml and any common modules.

---

## 📦 Module Layout Plan

Suggested internal module structure:

    factory-codegen/
      src/
        lib.rs
        types.rs
        traits.rs
        registry.rs
        plan.rs
        helpers/
          naming.rs
          imports.rs
          formatting.rs

### `lib.rs`

Re-exports the main public pieces:

- `GeneratedFile`
- `GenerationPlan`
- `HttpBackend`
- `DbBackend`
- `CodegenBackend`
- Registry functions

### `types.rs`

Holds common types like `GeneratedFile` and any enums or support structures that multiple backends may need.

### `plan.rs`

Defines `GenerationPlan` and any associated helper methods, such as:

- Deduplicating files
- Checking for conflicting paths
- Sorting files for deterministic output

### `traits.rs`

Defines traits such as `HttpBackend`, `DbBackend`, and `CodegenBackend`. This file is the core contract between `factory-codegen` and backend crates.

### `registry.rs`

Provides helper functions to register and look up backends by name. For the initial version, this can be hard coded factory functions that know about the available backend implementations.

Example:

    pub fn resolve_http_backend(name: &str) -> Option<Box<dyn HttpBackend>>;
    pub fn resolve_db_backend(name: &str) -> Option<Box<dyn DbBackend>>;

Later, it can be extended to allow dynamic registration if needed.

### `helpers` submodule

Contains reusable codegen helpers that backend crates can use.

Examples:

- `naming.rs`
    - Conversions like table name to struct name
    - Conversions like column name to Rust field name
- `imports.rs`
    - Utility to generate common `use` statements
- `formatting.rs`
    - Utility functions for indentation and templates

---

## 🌱 MVP Scope

For the first version, keep `factory-codegen` simple and focused on a single full path:

- HTTP backend: Axum
- DB backend: Postgres with sqlx
- Input IR from a PostgreSQL schema only

MVP steps:

1. Implement `GeneratedFile` and `GenerationPlan`.
2. Define `HttpBackend`, `DbBackend`, and `CodegenBackend` traits.
3. Implement a minimal `AxumHttpBackend` in `factory-http-axum` that:
    - Generates `src/main.rs`
    - Generates `src/routes/mod.rs`
    - Generates `src/routes/<resource>.rs` files for a small subset of table patterns.
4. Implement a minimal `PostgresSqlxBackend` in `factory-db-postgres-sqlx` that:
    - Generates `src/db.rs`
    - Generates `src/models.rs`.
5. Implement a simple `CombinedBackend` in `factory-codegen` that:
    - Uses both backends
    - Adds `Cargo.toml`
    - Merges and deduplicates files into a single `GenerationPlan`.

`factory-core` will call into `CodegenBackend::generate_project` and receive the `GenerationPlan`.

---

## 🔍 Testing Plan

### Unit tests within `factory-codegen`

- Test `GeneratedFile` and `GenerationPlan` behavior.
- Test naming helpers for typical table and column names.
- Test registry behavior for resolving backends by name.

### Integration style tests (with mocked backends)

- Provide a small `Schema` from `factory-ir` test helpers.
- Implement fake `HttpBackend` and `DbBackend` in test modules.
- Verify that `CodegenBackend::generate_project`:
    - Calls both backends
    - Combines file sets correctly
    - Handles conflicts in a predictable way (for example, last wins or fail with an error)

Once real backends exist, additional integration tests can verify that:

- main.rs compiles when combined with other generated files
- models.rs contains expected fields for given IR

---

## ⚙ How Backends Use factory-codegen

Backend crates such as `factory-http-axum` and `factory-db-postgres-sqlx` will:

- Depend on `factory-codegen` and `factory-ir`
- Implement the traits declared in `traits.rs`
- Use helper functions in `helpers` for naming and formatting

For example, `factory-http-axum` might contain:

- `AxumHttpBackend` struct
- Implementation of `HttpBackend` trait
- Template functions for routes and handlers

`factory-db-postgres-sqlx` might contain:

- `PostgresSqlxBackend` struct
- Implementation of `DbBackend` trait
- Type mapping from `FieldType` to Rust and SQL types

---

## ✅ Summary

`factory-codegen` is the bridge between schema IR and generated Rust projects. It:

- Defines how code generation is structured
- Allows new HTTP and DB backends to be plugged in
- Keeps concrete framework code out of the core library
- Gives `factory-core` a stable way to request full project generation

Once this crate is in place, adding new backends becomes a matter of:

- Implementing the right traits
- Registering the backend by name
- Writing templates that turn IR into `GeneratedFile` items
