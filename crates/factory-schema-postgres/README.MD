# factory-schema-postgres

factory-schema-postgres is the PostgreSQL schema parser for rocket-factory.

It reads PostgreSQL schema files (for example created with pg_dump --schema-only), parses CREATE TABLE, ALTER TABLE, and constraint declarations, and converts them into the unified Intermediate Representation (IR) defined in factory-ir.

This crate is the first stage in the pipeline when building Rust API services from real PostgreSQL databases.

---

# 🎯 Goals

factory-schema-postgres is responsible for:

- Parsing PostgreSQL schema text into a structured form
- Extracting tables, columns, types, constraints, and relations
- Handling primary keys, foreign keys, uniqueness, and nullability
- Mapping PostgreSQL types into IR FieldType variants
- Producing a Schema IR that can then be validated and used by codegen

Design priorities:

- Be robust to pg_dump style SQL
- Support incremental extension to more complex types and constraints
- Keep Postgres specific logic isolated in this crate
- Expose only the IR to callers, not the internal parsing structures

---

# 📥 Input Format

The parser consumes raw PostgreSQL schema SQL, typically generated as:

    pg_dump --schema-only mydb > schema.sql

Example snippet:

    CREATE TABLE public.users (
        id uuid NOT NULL,
        email text NOT NULL,
        created_at timestamptz NOT NULL,
        org_id uuid,
        PRIMARY KEY (id),
        UNIQUE (email)
    );

    ALTER TABLE public.users
        ADD CONSTRAINT users_org_id_fkey FOREIGN KEY (org_id)
        REFERENCES public.orgs(id);

factory-schema-postgres must understand:

- CREATE TABLE
- Column definitions
- Inline constraints (PRIMARY KEY, UNIQUE, NOT NULL)
- Table level constraints
- ALTER TABLE ... ADD CONSTRAINT (for foreign keys)

All of this is normalized into factory-ir types.

---

# 🧱 Public API

factory-schema-postgres should expose a small API to callers (for example factory-core):

    pub fn parse_postgres_schema(input: &str) -> Result<Schema, SchemaError>;

Where:

- input is the full text of schema.sql
- Schema is factory-ir::Schema
- SchemaError is an error type with human readable messages

Callers like factory-core will:

1) Read the schema file into a string
2) Call parse_postgres_schema
3) Run factory-ir validation on the resulting Schema
4) Pass the Schema into factory-codegen

---

# 📦 Module Layout Plan

Suggested internal structure:

    factory-schema-postgres/
      src/
        lib.rs          // public entrypoint
        parser.rs       // SQL splitting, pattern detection
        ast.rs          // lightweight structures for tables, columns, constraints
        mapping.rs      // AST to IR conversion
        helpers.rs      // identifier and string utilities

## lib.rs

- Re-exports the main parse_postgres_schema function
- Defines and re-exports SchemaError
- Contains minimal glue, delegates logic to parser and mapping

## parser.rs

Responsibilities:

- Split input SQL into individual statements
- Identify:
    - CREATE TABLE statements
    - ALTER TABLE ... ADD CONSTRAINT statements
- Extract table definitions:
    - Table name (including schema prefix handling)
    - Raw column lines
    - Raw constraint lines

Output:

- A vector of TableDef values (from ast.rs)
- A vector of extra constraints (for example ALTER TABLE foreign keys)

Parsing strategy for v1 can be pragmatic:

- Use simple string scanning and patterns tailored to pg_dump output
- Avoid a full general SQL parser for now

## ast.rs

Defines intermediate structures before mapping to IR. Example idea:

    pub struct TableDef {
        pub name: String,             // logical table name without schema prefix
        pub schema: Option<String>,   // for example "public"
        pub columns: Vec<ColumnDef>,
        pub constraints: Vec<ConstraintDef>,
    }

    pub struct ColumnDef {
        pub name: String,
        pub sql_type: String,
        pub is_not_null: bool,
        pub default: Option<String>,
        pub inline_constraints: Vec<InlineConstraint>,
    }

    pub enum InlineConstraint {
        PrimaryKey,
        Unique,
    }

    pub enum ConstraintDef {
        PrimaryKey { columns: Vec<String> },
        Unique { columns: Vec<String> },
        ForeignKey {
            columns: Vec<String>,
            target_table: String,
            target_columns: Vec<String>,
        },
    }

These structures should be simple and designed to match typical pg_dump output.

## mapping.rs

Maps AST into factory-ir::Schema.

Responsibilities:

- Create a Schema with a collection of Models
- For each TableDef:
    - Create Model with name and table_name
    - For each ColumnDef:
        - Convert sql_type to FieldType
        - Infer nullability from NOT NULL flag
        - Set default to a string representation if present
        - Collect inline constraints (primary key, unique) as Field flags
    - For each ConstraintDef:
        - Propagate primary key info to the relevant fields (for v1 assume single column PK)
        - Propagate uniqueness to the correct fields (for v1 assume single column UNIQUE)
        - Record foreign keys as Field.foreign_key and create Relation entries

- After building all Models:
    - Populate Schema.models and any lookup indexes
    - Build Relation objects for ManyToOne and OneToMany (similar to how you had before)

Type mapping example (v1):

    "integer" or "int4"            -> FieldType::Int32
    "bigint" or "int8"             -> FieldType::Int64
    "uuid"                         -> FieldType::Uuid
    "boolean" or "bool"            -> FieldType::Bool
    "text"                         -> FieldType::Text
    "character varying(...)"       -> FieldType::String
    "varchar(...)"                 -> FieldType::String
    "timestamp with time zone"     -> FieldType::DateTime
    "timestamp without time zone"  -> FieldType::DateTime
    "timestamptz"                  -> FieldType::DateTime
    "jsonb" or "json"              -> FieldType::Json

This mapping is where all the PostgreSQL specifics live.

## helpers.rs

Shared utilities:

- Identifier normalization:
    - Strip quotes from "users"
    - Remove schema prefix from "public.users"
- Simple token split helpers:
    - Split column lists like "(id, org_id)" into ["id", "org_id"]
- Utility to trim comments and extra whitespace where necessary

---

# 🌱 Version 1 Scope

To keep v1 implementable, constrain scope:

Supported:

- Simple CREATE TABLE body with:
    - Column name, type, NOT NULL, DEFAULT
    - Inline PRIMARY KEY and UNIQUE
    - Table level PRIMARY KEY and UNIQUE (single column)
- ALTER TABLE ... ADD CONSTRAINT for single column foreign keys
- Common column types:
    - integer, bigint
    - text, varchar(n)
    - uuid
    - boolean
    - timestamp, timestamptz
    - json, jsonb

Not required in v1:

- Composite primary keys
- Composite foreign keys
- Check constraints (beyond maybe storing them as metadata)
- Index definitions (for codegen they are not critical yet)
- User defined types and enums (can be mapped loosely to String or custom type later)

The idea is to support a realistic subset that lets you generate a full Axum + Postgres service for typical CRUD schemas.

---

# 🔍 Example Parsing Flow

Input:

    CREATE TABLE public.users (
        id uuid PRIMARY KEY,
        email text NOT NULL UNIQUE,
        org_id uuid,
        created_at timestamptz NOT NULL
    );

    ALTER TABLE public.users
        ADD CONSTRAINT users_org_id_fkey FOREIGN KEY (org_id)
        REFERENCES public.orgs(id);

AST (conceptual):

    TableDef {
        name: "users",
        schema: Some("public"),
        columns: [
            ColumnDef {
                name: "id",
                sql_type: "uuid",
                is_not_null: true,
                default: None,
                inline_constraints: [PrimaryKey],
            },
            ColumnDef {
                name: "email",
                sql_type: "text",
                is_not_null: true,
                default: None,
                inline_constraints: [Unique],
            },
            ColumnDef {
                name: "org_id",
                sql_type: "uuid",
                is_not_null: false,
                default: None,
                inline_constraints: [],
            },
            ColumnDef {
                name: "created_at",
                sql_type: "timestamptz",
                is_not_null: true,
                default: None,
                inline_constraints: [],
            },
        ],
        constraints: [
            ForeignKey {
                columns: ["org_id"],
                target_table: "public.orgs",
                target_columns: ["id"],
            }
        ],
    }

IR (simplified):

    Schema {
        name: "postgres_schema",
        models: [
            Model {
                name: "users",
                table_name: "users",
                fields: [
                    Field { name: "id", field_type: Uuid, is_primary_key: true, is_not_null: true, is_unique: false, default: None, foreign_key: None },
                    Field { name: "email", field_type: Text, is_primary_key: false, is_not_null: true, is_unique: true, default: None, foreign_key: None },
                    Field { name: "org_id", field_type: Uuid, is_primary_key: false, is_not_null: false, is_unique: false, default: None, foreign_key: Some(ForeignKey { target_model: "orgs", target_field: "id" }) },
                    Field { name: "created_at", field_type: DateTime, is_primary_key: false, is_not_null: true, is_unique: false, default: None, foreign_key: None },
                ],
                relations: [
                    Relation { relation_type: ManyToOne, source_model: "users", target_model: "orgs", source_field: "org_id", target_field: "id" },
                    Relation { relation_type: OneToMany, source_model: "orgs", target_model: "users", source_field: "id", target_field: "org_id" },
                ],
            }
        ],
    }

---

# 🔍 Testing Plan

Unit tests:

- parser.rs:
    - Extract tables and columns from simple CREATE TABLE examples
    - Handle inline PRIMARY KEY and UNIQUE
    - Handle table level PRIMARY KEY and UNIQUE
    - Parse ALTER TABLE ADD CONSTRAINT foreign keys

- mapping.rs:
    - Map sql_type strings to correct FieldType
    - Map constraints to IR flags and ForeignKey structures
    - Build Relation objects for each foreign key

Integration tests:

- Use realistic pg_dump snippets with:
    - Multiple tables
    - Multiple foreign keys
    - Enums and jsonb (at least mapped to valid IR types)
- Parse into Schema via parse_postgres_schema
- Run factory-ir validation
- Optionally feed the Schema into codegen for smoke tests

---

# 🔗 Interactions

- factory-ir
    - This crate outputs Schema values defined there.

- factory-core
    - Calls parse_postgres_schema on input text or file contents.
    - Handles errors and forwards Schema to validation and codegen.

- factory-codegen, factory-http-axum, factory-db-postgres-sqlx
    - Consume the IR that factory-schema-postgres produces.
    - They do not interact with this crate directly.

---

# ✅ Summary

factory-schema-postgres is the PostgreSQL front door to rocket-factory.

It:

- Reads real PostgreSQL schema SQL
- Parses tables, columns, and constraints into a clean AST
- Maps that AST into the unified factory-ir Schema
- Handles common pg_dump patterns and types
- Provides the starting point for safe, generated Axum plus Postgres Rust services

Once this crate is in place, the rest of the toolchain can assume a consistent, validated IR regardless of how complex the original SQL looked.
