# 🚀 rocket-factory

## STILL UNDER CONSTRUCTION

A modular Rust code generation engine that converts real PostgreSQL schema files into complete, memory safe, Axum based API services.

rocket-factory ingests a PostgreSQL schema dump, parses it, converts it into a unified Intermediate Representation (IR), and then generates fully typed Rust code for models, routes, database layers, and a complete project structure. The goal is to eliminate boilerplate, remove hand-written glue code, and upgrade existing DB-centric API designs into modern, safe, high performance Rust infrastructure with minimal effort.

---

# 🎯 Project Goals

rocket-factory is designed to:

- Transform real SQL schemas into full Rust services
- Replace legacy CRUD stacks with safe, modern Axum-based APIs
- Provide a stable IR so multiple backends can be supported later
- Reduce time spent writing models, routes, and validation logic
- Build a foundation that stays backend and database agnostic

rocket-factory converts low level database definitions into high level, secure Rust infrastructure.

---

# 📥 Input Format

rocket-factory does not use YAML or any DSL.  
You provide a PostgreSQL schema file.

Example:

    pg_dump --schema-only mydb > schema.sql

The parser reads:

- CREATE TABLE definitions
- Columns and Rust type mapping
- Nullability
- Primary keys
- Foreign keys
- Unique constraints
- Indexes
- Check constraints
- Table level metadata

Support for MySQL, SQLite, MongoDB, and other schema formats will be added later through additional parser crates.

---

# 🔧 System Overview

The pipeline is divided into four layers.

## 1. Schema Parser Layer

The parser reads PostgreSQL syntax and produces an internal Model list.  
This includes:

- Table name
- Columns and Rust type mapping
- Nullability
- Primary key and unique constraints
- Foreign key graph
- Index information
- Default expressions

Output is normalized so different schemas produce the same internal shape.

## 2. IR (Intermediate Representation)

The IR is a normalized abstraction that all codegen backends rely on.

Example IR:

    Model {
        name: "users",
        fields: [
            Field { name: "id", type: Uuid, is_primary_key: true },
            Field { name: "email", type: String, is_not_null: true, is_unique: true }
        ],
        relations: [
            Relation { many_to_one, target: "orgs", source_field: "org_id" }
        ]
    }

The IR acts as the canonical schema between all generators and backends.

## 3. Codegen Engine

This takes IR and generates a full Axum service using sqlx for PostgreSQL.

Generated output includes:

- src/main.rs
- src/models.rs
- src/routes/*.rs
- src/db.rs
- Cargo.toml
- Dockerfile
- Project layout and modules

The codegen layer only depends on IR traits and backend traits, never on SQL or Axum directly.

## 4. Output Project

Generated code compiles into a full Axum server with:

- Typed request and response handlers
- Typed sqlx queries based on your schema
- Model structs
- CRUD endpoints
- Basic error handling
- Ready to run project structure

---

# 📁 Repository Layout

The repository is divided into modular crates.

    rocket-factory/
      crates/
        factory-ir/                 # IR types and validation
        factory-schema-postgres/    # PostgreSQL parser
        factory-codegen/            # Core generator logic
        factory-http-axum/          # Axum backend codegen
        factory-db-postgres-sqlx/   # Postgres sqlx backend codegen
        factory-core/               # Orchestration entrypoints
        factory-cli/                # CLI frontend

This layout allows you to easily add:

- New HTTP backends
- New database backends
- New schema parsers
- Custom codegen plugins

---

# 🚀 Getting Started

## 1. Install the CLI

(After initial release)

    cargo install rocket-factory-cli

## 2. Extract your database schema

    pg_dump --schema-only mydb > schema.sql

## 3. Generate the project

    rocket-factory generate --schema schema.sql --out my_api

## 4. Run the generated Axum service

    cd my_api
    cargo run

---

# 🔮 Roadmap

- MySQL schema parser
- SQLite schema parser
- MongoDB JSON schema parser
- Additional HTTP backends (Rocket, Actix)
- More advanced validation
- Automatic migration generation
- Type overrides and transformation rules
- Authentication module hooks
- Multi tenant configuration generation
- Deployment friendly templates

---

# 🤝 Contributing

Issues and PRs are welcome. The system is intentionally modular so more backends and parsers can be added over time.

---

# 📝 License

MIT license for all open modules.
