# factory-http-axum

`factory-http-axum` is the Axum HTTP backend for `rocket-factory`.

It takes a validated `Schema` from `factory-ir` and generates an idiomatic, safe, fully typed Axum HTTP layer for the service. This includes:

- `src/main.rs` (Axum router + db pool initialization)
- `src/routes/mod.rs` (dynamic module wiring)
- `src/routes/<resource>.rs` (CRUD handlers)
- Basic response types, error mappers, and JSON helpers

This crate implements the `HttpBackend` trait from `factory-codegen` and is selected by `factory-core` whenever the user chooses Axum as the HTTP framework.

---

# 🎯 Goals

`factory-http-axum` is responsible for producing:

- A fully functional Axum router based on the schema IR
- CRUD endpoints for each table (GET all, GET by PK, POST, PUT, DELETE)
- Json extraction and response handling
- Path extractor types based on primary key fields
- Minimal boilerplate for handler wiring
- Error types that map to correct HTTP status codes

Key design goals:

- Keep generated handlers minimal and idiomatic
- Use `sqlx`-friendly async semantics
- Keep HTTP logic separated from DB and schema parsing
- Guarantee compile-time soundness of generated types

---

# 🧱 Dependencies and Boundaries

Direct dependencies:

- `factory-ir`
- `factory-codegen` (for the `HttpBackend` trait)
- `axum`, `serde`, and `sqlx` **only in the generated output**, not in this crate’s runtime

This crate should **not**:

- Interact with the database directly
- Know about Postgres specifics
- Parse SQL or manage backend details
- Handle CLI parsing or deployment logic

It is strictly an Axum code generator.

---

# 🔧 Responsibilities

`factory-http-axum` must produce:

1. `src/main.rs` with:
    - Axum router
    - Mount points for generated routes
    - Initialization of the DB pool (created by the DB backend)
    - A clean `#[tokio::main]` entrypoint

2. `src/routes/mod.rs` with:
    - `pub mod <resource>;` entries
    - A `pub fn routes() -> Router` function that nests each module

3. `src/routes/<table>.rs` for every model:
    - CRUD routes
    - JSON extraction via `Json<T>`
    - Path extraction: `Path<Uuid>` or `Path<i32>` depending on PK type
    - Async handlers with `Result<impl IntoResponse, ApiError>`
    - Use of typed sqlx queries from the DB backend’s models

For example, a generated CRUD file might include:

- `GET    /posts`
- `GET    /posts/:id`
- `POST   /posts`
- `PUT    /posts/:id`
- `DELETE /posts/:id`

Handlers should be small and structured like:

    pub async fn list(State(pool): State<DbPool>) -> Result<Json<Vec<Post>>, ApiError>;

    pub async fn get(Path(id): Path<Uuid>, State(pool): State<DbPool>)
        -> Result<Json<Post>, ApiError>;

    pub async fn create(State(pool): State<DbPool>, Json(payload): Json<Post>)
        -> Result<Json<Post>, ApiError>;

The SQL queries themselves may be written inline or provided by the DB backend later.

---

# 📦 Module Layout Plan

Recommended structure:

    factory-http-axum/
      src/
        lib.rs
        backend.rs
        main_module.rs
        routes_mod.rs
        resource_routes.rs
        error.rs
        helpers/
          naming.rs
          template.rs

### `lib.rs`

Re-exports the main backend:

    pub use crate::backend::AxumHttpBackend;

### `backend.rs`

Implements the `HttpBackend` trait:

    pub struct AxumHttpBackend;

    impl HttpBackend for AxumHttpBackend {
        fn name(&self) -> &'static str { "axum" }

        fn generate_http_layer(
            &self,
            schema: &Schema,
            project_name: &str,
        ) -> Vec<GeneratedFile> {
            // delegates to modules below
        }
    }

It calls:

- `main_module::render_main(...)`
- `routes_mod::render_routes_mod(...)`
- `resource_routes::render_resource_routes(...)`

### `main_module.rs`

Generates `src/main.rs`.

Includes:

- Imports for Axum, sqlx pool, models, routes
- `#[tokio::main]`
- `fn main() {}` wrapper
- Router bootstrapping
- DB initialization (calls into db.rs from the DB backend)

### `routes_mod.rs`

Generates `src/routes/mod.rs`.

Produces:

- `pub mod users;`
- `pub mod posts;`
- A router builder:

  pub fn routes() -> Router {
  Router::new()
  .nest("/users", users::routes())
  .nest("/posts", posts::routes())
  }

### `resource_routes.rs`

Generates a file per resource:

- `src/routes/user.rs`
- `src/routes/post.rs`
- etc.

Each file defines:

- Handler functions
- The subrouter: `pub fn routes() -> Router`
- SQL queries (inline, provided by Postgres backend)

### `error.rs`

Provides Axum friendly error types:

- `ApiError`
- `impl IntoResponse for ApiError`

Maps:

- Row not found -> `StatusCode::NOT_FOUND`
- DB errors -> `StatusCode::INTERNAL_SERVER_ERROR`
- Validation errors -> `StatusCode::BAD_REQUEST`

### `helpers/`

Utility functions:

- naming conventions
- indentation helpers
- shared template snippets

---

# 🌱 MVP Scope

The first working version should include:

- Basic CRUD generation
- Only Axum backend (`GET`, `GET/:id`, `POST`, `PUT/:id`, `DELETE/:id`)
- Only typed ID extractors (`Uuid`, `i32`)
- Only table level routes (no joins or nested resources yet)
- Inline sqlx queries inside handlers

The first milestone:  
**Generate an Axum project that compiles and runs against a simple Postgres DB.**

---

# 🔍 Testing Plan

### Unit tests

- Ensure generated `main.rs` contains `#[tokio::main]`
- Ensure all route files contain correct imports
- Ensure route paths match pluralized table names

### Integration tests

- Provide a minimal in-memory schema:
    - `users(id uuid pk, email text)`
- Generate files via `AxumHttpBackend`
- Ensure:
    - `src/main.rs` exists
    - `src/routes/users.rs` exists
    - File contents include expected handler names
    - Generated code compiles (through a future “compile test” harness)

---

# 🔗 Interaction with Other Crates

`factory-core`:

- Calls `AxumHttpBackend::generate_http_layer`
- Merges results with DB backend files
- Produces a final `GenerationPlan`

`factory-db-postgres-sqlx`:

- Supplies the `DbPool` type and models used in handlers
- Axum backend imports:
    - `use crate::db::DbPool;`
    - `use crate::models::*;`

`factory-ir`:

- Provides `Schema`, `Model`, `Field`, `FieldType`

`factory-codegen`:

- Defines `HttpBackend` and `GeneratedFile` traits used here

---

# ✅ Summary

`factory-http-axum` is the HTTP code generator for Axum powered services built by `rocket-factory`.

It:

- Generates handlers, routers, and main entrypoint
- Uses the IR to build strongly typed request/response models
- Stays independent from DB internals
- Works alongside other backends in a modular architecture

This separates concerns cleanly and allows Axum support to evolve independently from SQL or NoSQL backends.
