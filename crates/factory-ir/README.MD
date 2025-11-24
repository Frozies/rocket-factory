# factory-ir

`factory-ir` defines the **Intermediate Representation (IR)** used by `rocket-factory`.

It is the single, canonical schema model that all other crates work with.  
Parsers (like `factory-schema-postgres`) produce IR.  
Code generators (like `factory-http-axum` and `factory-db-postgres-sqlx`) consume IR.

`factory-ir` does not parse SQL, does not generate code, and does not depend on HTTP or database frameworks.  
Its only job is to model schemas in a framework agnostic, backend agnostic, and language neutral way.

---

# 🎯 Goals

`factory-ir` is responsible for:

- Representing database and collection schemas in a rich but minimal Rust type system
- Being the common contract between schema parsers and generators
- Providing validation helpers for structural correctness
- Being easy to extend without breaking existing backends

Key design goals:

- Expressive enough to model real PostgreSQL schemas
- Generic enough to later cover MySQL, SQLite, MongoDB, and others
- Stable enough that codegen backends can rely on it
- Easy to serialize or inspect for debugging and testing

---

# 🧱 What the IR Represents

At a high level, the IR answers these questions:

- What models (tables or collections) exist
- What fields each model has
- What types those fields have
- Which fields are primary keys, foreign keys, or unique
- How models relate to each other
- Optional extended metadata for future features

Core concepts:

- `Schema`  
  Top level container for the whole database schema.

- `Model`  
  Represents a table in SQL or a collection in NoSQL.

- `Field`  
  Describes a single column or field.

- `FieldType`  
  Abstract data types covering integers, booleans, strings, timestamps, binary blobs, JSON, etc.

- `Relation`  
  Describes relationships between models, such as many to one or one to many.

These types are enough for the first version to support strongly typed Axum and Postgres code generation.

---

# 📦 Module Layout Plan

Suggested structure:

    factory-ir/
      src/
        lib.rs
        schema.rs
        types.rs
        relation.rs
        validation.rs

### `lib.rs`

Re-exports all public IR types and helpers.

Examples:

- `pub use crate::schema::Schema;`
- `pub use crate::types::{Model, Field, FieldType};`
- `pub use crate::relation::{Relation, RelationType};`
- `pub use crate::validation::validate_schema;`

### `schema.rs`

Defines the `Schema` type and basic methods.

Example ideas:

    pub struct Schema {
        pub name: String,
        pub models: Vec<Model>,
        // internal indexes for fast lookup
        pub models_by_name: HashMap<String, usize>,
    }

Methods like:

- `fn find_model(&self, name: &str) -> Option<&Model>`
- `fn primary_key(&self, model: &Model) -> Option<&Field>`

### `types.rs`

Defines `Model`, `Field`, and `FieldType`.

Possible structure:

    pub struct Model {
        pub name: String,
        pub table_name: String,
        pub fields: Vec<Field>,
        pub relations: Vec<Relation>,
        // optional metadata
    }

    pub struct Field {
        pub name: String,
        pub field_type: FieldType,
        pub is_primary_key: bool,
        pub is_not_null: bool,
        pub is_unique: bool,
        pub default: Option<FieldDefault>,
        pub foreign_key: Option<ForeignKeyRef>,
        // optional metadata
    }

    pub enum FieldType {
        Int32,
        Int64,
        Bool,
        String,
        Text,
        Uuid,
        DateTime,
        Json,
        // future: Decimal, Enum, Array, custom types
    }

You can start with a minimal subset and expand as new use cases appear.

### `relation.rs`

Defines `Relation` and `RelationType`.

For example:

    pub struct Relation {
        pub relation_type: RelationType,
        pub source_model: String,
        pub target_model: String,
        pub source_field: String,
        pub target_field: String,
    }

    pub enum RelationType {
        ManyToOne,
        OneToMany,
        ManyToMany,
    }

Relations will usually be inferred by schema parsers (for example from foreign keys in Postgres).

### `validation.rs`

Provides validation helpers such as:

- Model names must be unique
- Field names within a model must be unique
- Every model must have exactly one primary key field (for initial version)
- Foreign keys must reference existing models and fields
- Types used must be supported by the current IR

API example:

    pub fn validate_schema(schema: &Schema) -> Result<(), ValidationError>;

Where `ValidationError` is a structured error type that can carry user friendly messages.

---

# 📏 Version 1 Scope

For the initial version supporting Postgres and Axum, IR can focus on:

- Scalar field types:
    - Int32, Int64, Bool, String, Text, Uuid, DateTime, Json
- Single column primary keys
- Single column foreign keys
- One to many and many to one relations
- Basic uniqueness and nullability

Things that can come later:

- Composite primary keys
- Composite foreign keys
- Enums
- Arrays
- Check constraints
- Index definitions
- RLS rules

Keeping the first version small allows you to prove the end to end flow and then evolve IR gradually.

---

# 🔍 Testing Plan

### Unit tests

For `schema.rs`:

- `find_model` returns correct models
- `primary_key` returns the expected field or none

For `types.rs`:

- Construct `Model` and `Field` instances and verify fields

For `relation.rs`:

- Ensure relation objects are created correctly when given foreign key info

For `validation.rs`:

- Valid schema passes
- Duplicate model names fail
- Duplicate field names fail
- Missing primary key fails
- Multiple primary keys fail (for the first version)
- Foreign keys referencing non existing models or fields fail

### Integration tests with parsers

As parsers (for example `factory-schema-postgres`) are implemented, tests can create IR via parser functions and then run validation to ensure:

- Parsing and IR mapping produce a valid schema
- Common Postgres patterns are handled correctly

---

# 🔗 Interaction with Other Crates

- `factory-schema-postgres`  
  Reads PostgreSQL schema files and outputs `Schema`.

- `factory-codegen`  
  Accepts `Schema` to generate `GeneratedFile` sets.

- `factory-http-axum` and `factory-db-postgres-sqlx`  
  Consume IR to generate HTTP handlers and DB modules.

- `factory-core`  
  Orchestrates:
    1. Parse schema into `Schema`
    2. Validate using `factory-ir::validation`
    3. Pass `Schema` to codegen backends

---

# ✅ Summary

`factory-ir` is the heart of `rocket-factory`:

- It defines the canonical schema representation
- It acts as the contract between parsing and generation
- It aims to be stable, extensible, and precise enough for safe codegen
- It keeps all higher level crates decoupled from SQL parsing and database specifics

Once `factory-ir` is solid, the rest of the system can grow around it with confidence.
