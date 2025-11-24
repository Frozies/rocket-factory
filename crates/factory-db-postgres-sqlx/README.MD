# factory-db-postgres-sqlx

`factory-db-postgres-sqlx` is the PostgreSQL database backend for `rocket-factory` that targets `sqlx`.

It takes a validated `Schema` from `factory-ir` and generates all the database facing Rust code for a Postgres based Axum service. This includes:

- Database connection setup with `sqlx::PgPool`
- Rust structs that mirror table layouts
- Basic CRUD building blocks for queries
- Type mappings from IR field types to Rust and SQL types

This crate implements the `DbBackend` trait defined in `factory-codegen` and is selected by `factory-core` when the user chooses `postgres-sqlx` as the database backend.

---

# 🎯 Goals

`factory-db-postgres-sqlx` is responsible for:

- Mapping `Schema` (tables, columns, relations) onto Postgres types
- Generating database specific code that uses `sqlx`
- Providing a `DbBackend` implementation that `factory-core` can call
- Staying focused on Postgres details and not leaking them into generic layers

Key design goals:

- Provide clean, idiomatic `sqlx` code
- Hide Postgres specific quirks behind a stable `DbBackend` interface
- Keep the mapping between IR and Postgres types explicit and testable
- Generate code that is safe, typed, and ready for use with Axum HTTP handlers

---

# 🧱 Dependencies and Boundaries

Direct dependencies:

- `factory-ir`
    - Uses `Schema`, `Model`, `Field`, `FieldType`, `Relation`

- `factory-codegen`
    - Uses `GeneratedFile`
    - Implements the `DbBackend` trait from `factory-codegen::traits`

- `sqlx`
    - Used only in generated code content, not at runtime inside this crate

This crate should not:

- Know about Axum routing or HTTP handlers
- Parse SQL or introspect the database
- Touch CLI or environment variables
- Generate non database files such as Dockerfile or Cargo.toml

Those concerns are handled elsewhere by `factory-http-axum` and higher layers.

---

# 🔧 Responsibilities

From the point of view of `factory-core`, `factory-db-postgres-sqlx` must:

1. Accept a `Schema` and project name.
2. Generate a set of `GeneratedFile` instances that implement:
    - `src/db.rs`
    - `src/models.rs`
    - Optional `migrations` folder (future)
3. Use Postgres specific type mapping for:
    - `FieldType::Int` -> `i32` and `integer`
    - `FieldType::Uuid` -> `uuid::Uuid` and `uuid`
    - `FieldType::Bool` -> `bool` and `boolean`
    - `FieldType::String` -> `String` and `text` or `varchar`
    - `FieldType::Text` -> `String` and `text`
    - `FieldType::DateTime` -> `chrono::NaiveDateTime` or `timestamptz`

4. Generate `sqlx::FromRow` derived structs that map 1 to 1 with table columns.

---

# 📦 Module Layout Plan

Suggested internal module structure:

    factory-db-postgres-sqlx/
      src/
        lib.rs
        backend.rs
        type_mapping.rs
        db_module.rs
        models_module.rs
        queries.rs

### `lib.rs`

Exports the main backend implementation and any public helpers.

Example:

- `pub use crate::backend::PostgresSqlxBackend;`

Implements the trait required by `factory-codegen` so that `factory-core` can instantiate and use this backend.

### `backend.rs`

Contains the struct that implements `DbBackend` from `factory-codegen`.

Example:

    pub struct PostgresSqlxBackend;

    impl DbBackend for PostgresSqlxBackend {
        fn name(&self) -> &'static str {
            "postgres-sqlx"
        }

        fn generate_db_layer(
            &self,
            schema: &Schema,
            project_name: &str,
        ) -> Vec<GeneratedFile> {
            // call db_module, models_module, queries
        }
    }

`generate_db_layer` calls into helper modules to build `GeneratedFile` vectors for `db.rs`, `models.rs`, and any additional files.

### `type_mapping.rs`

Responsible for mapping `FieldType` and other IR concepts into:

- Rust types used in generated structs
- Postgres column types (if needed in migrations or helper comments)
- `sqlx` attribute helpers if necessary

Typical functions:

    pub fn rust_type_for_field(field: &Field) -> String;
    pub fn postgres_type_for_field(field: &Field) -> String;

This module should be heavily tested, since correct type mapping is critical.

### `db_module.rs`

Generates `src/db.rs`.

Responsibilities:

- Define `DbPool` type alias (for example `type DbPool = PgPool;`)
- Provide an async `init_pool` function that reads `DATABASE_URL` from environment
- Provide any connection helpers if needed

Example generated content idea:

    use sqlx::postgres::PgPoolOptions;
    use sqlx::PgPool;
    use std::env;

    pub type DbPool = PgPool;

    pub async fn init_pool() -> Result<DbPool, sqlx::Error> {
        let database_url = env::var("DATABASE_URL")
            .expect("DATABASE_URL environment variable must be set");
        PgPoolOptions::new()
            .max_connections(5)
            .connect(&database_url)
            .await
    }

The exact text lives in `db_module.rs` as template code.

### `models_module.rs`

Generates `src/models.rs`.

Responsibilities:

- For each `Model` in `Schema`:
    - Generate a Rust struct with fields
    - Apply `#[derive(sqlx::FromRow, serde::Serialize, serde::Deserialize, Debug, Clone)]`
    - Use correct Rust types from `type_mapping.rs`

Example generated snippet:

    #[derive(Debug, Clone, serde::Serialize, serde::Deserialize, sqlx::FromRow)]
    pub struct User {
        pub id: uuid::Uuid,
        pub email: String,
        pub created_at: chrono::NaiveDateTime,
    }

This module should use consistent naming helpers from `factory-codegen` to ensure field names are snake cased and struct names are in PascalCase.

### `queries.rs` (optional for MVP)

For the first iteration, handlers in `factory-http-axum` can build queries directly. Later, this module can:

- Generate reusable query functions per model
- Provide small repository style helpers
- Encapsulate `sqlx::query_as` calls in dedicated functions

---

# 🌱 MVP Scope

For the first working version of `factory-db-postgres-sqlx`, keep it small and focused.

MVP features:

- Generate `src/db.rs` with a simple pool initializer
- Generate `src/models.rs` with `FromRow` structs for all tables
- Map core field types:
    - Int, Bool, String, Text, Uuid, DateTime
- Handle basic nullability:
    - Not null -> direct Rust type
    - Nullable -> `Option<T>`

No migrations, advanced constraints, or index helpers are required for the first version.

MVP `DbBackend::generate_db_layer` steps:

1. Use `db_module::render_db_module()` to generate a `GeneratedFile` for `src/db.rs`.
2. Use `models_module::render_models(schema)` to generate a `GeneratedFile` for `src/models.rs`.
3. Return both files in a vector.

---

# 🔍 Testing Plan

### Unit tests

- `type_mapping.rs`:
    - `FieldType::Int` maps to `i32`
    - `FieldType::Uuid` maps to `uuid::Uuid`
    - `FieldType::DateTime` maps to `chrono::NaiveDateTime`
    - Nullable fields map to `Option<T>`

- `db_module.rs`:
    - Generated string contains `init_pool`
    - Generated string references `DATABASE_URL`
    - Generated string defines `DbPool`

- `models_module.rs`:
    - Given a simple `Schema` with one model:
        - Output contains a `pub struct` with correct name
        - Output contains correct field names and types
        - Struct derives `FromRow` and serde traits

### Integration tests

- Construct a tiny `Schema` in tests:
    - Table `users` with `id`, `email`, `created_at`
- Run `PostgresSqlxBackend::generate_db_layer`
- Assert:
    - `src/db.rs` is present
    - `src/models.rs` is present
    - `models.rs` compiles when used in a small `cargo check` harness (optional later step)

---

# 🔗 Interaction with Other Crates

`factory-core` will:

1. Resolve this backend by name (`"postgres-sqlx"`).
2. Call `generate_db_layer(schema, project_name)`.
3. Combine returned `GeneratedFile` items with those from the HTTP backend and other generators.

`factory-http-axum` will:

- Reference the generated models and db modules in its own templates:
    - `use crate::db::DbPool;`
    - `use crate::models::User;`

This separation allows the DB layer to evolve independently of HTTP routing while the generator remains consistent.

---

# ✅ Summary

`factory-db-postgres-sqlx` is the Postgres specific database backend for `rocket-factory`. It:

- Implements the `DbBackend` interface for Postgres with `sqlx`
- Generates `db.rs` and `models.rs` from a normalized IR
- Provides correct type mapping and basic CRUD support
- Stays focused on database code generation and nothing else

As the project grows, this crate can be extended with:

- Migration generation
- Repository patterns
- Advanced type support such as enums, arrays, and jsonb
- Optional RLS and multi tenant helpers
