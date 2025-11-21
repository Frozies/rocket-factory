<!--
Sync Impact Report
- Version change: template -> 1.0.0
- Modified principles:
  - [PRINCIPLE_1_NAME] -> Project Identity
  - [PRINCIPLE_2_NAME] -> Schema Format
  - [PRINCIPLE_3_NAME] -> Internal Representation (IR)
  - [PRINCIPLE_4_NAME] -> Code Generation Rules
  - [PRINCIPLE_5_NAME] -> Determinism, Testing & Safety
- Added sections: Governance details and explicit Compliance & Amendment process
- Removed sections: none (template slots filled)
- Templates requiring updates:
  - .specify/templates/plan-template.md ✅ updated
  - .specify/templates/spec-template.md ⚠ pending (uses $ARGUMENTS placeholder intentionally)
  - .specify/templates/tasks-template.md ✅ updated
  - .specify/templates/commands/*.md ⚠ pending (directory missing)
- Follow-up TODOs:
  - 2025-11-21
  - Verify any external docs (README.md) reference this constitution and update if present
-->

# rocket-forge Constitution

## Core Principles

### Project Identity
Every artifact produced by the repository MUST be pure Rust and predictable. The repository's primary purpose
is a Rust command-line code generator that consumes a YAML schema DSL and emits a fully functional Rocket.rs
API project. The generator itself MUST be implemented in Rust and produce only Rust code in the generated project.
The generated project MUST NOT embed AI, external templates, or non-standard procedural macros beyond ordinary
derive macros. All components (generator and generated outputs) MUST compile on stable Rust unless a specific
section explicitly states otherwise.

Rationale: Clear project identity prevents scope creep and ensures generated projects meet ecosystem and
reviewer expectations.

### Schema Format
The project's canonical schema DSL is YAML. A valid schema MUST include:
- schema: a single name for the schema (string)
- models: map where each key is a model name and value contains at least a table name and a fields map

Fields support the following types: string, uuid, int, bool, datetime, text. Field modifiers MUST be one or
more of: primary key, not_null, unique, default VALUE, references Model.field. Parsing of the schema MUST be
deterministic and safe; implementors MUST use serde_yaml or an explicitly reviewed, hand-rolled parser with
equivalent safety guarantees.

Rationale: A strict schema contract enables deterministic generation, easier validation, and simple
interoperability with the generator's IR.

### Internal Representation (IR)
The IR is the authoritative in-memory model used by all code-generation factories. The IR MUST contain at least
these types: Schema, Model, Field, FieldType, ForeignKey, Relation, RelationType. All parsing errors MUST be
explicit and actionable (typed error variants with source context). Relations MUST be inferred from declared
foreign keys and validated to ensure referential integrity before any code generation runs.

Non-negotiable rules:
- The IR MUST be validated for consistency, naming collisions, and type correctness before factories run.
- Errors MUST include file/line context when available and must not be swallowed.

Rationale: A strong IR and clear errors make the generator reliable and maintainable.

### Code Generation Rules
The code generator MUST use a factory architecture. Each factory implements:

- trait FileFactory { fn render(&self, schema: &Schema) -> Vec<GeneratedFile>; }

Mandatory factories include: cargo_toml_factory, main_rs_factory, db_factory, models_factory,
routes_mod_factory, single_resource_routes_factory. Generated code MUST be self-contained and reproducible.
The generated Rocket API projects MUST target Rocket 0.5 (async), sqlx for Postgres, and include serde, uuid,
and chrono where required. The generated folder layout MUST include: Cargo.toml, src/main.rs, src/db.rs,
src/models.rs, src/routes/mod.rs, src/routes/<resource>.rs.

Rationale: A predictable factory layout improves testability and makes generated projects immediately runnable.

### Determinism, Testing & Safety
All generator behavior MUST be deterministic: no randomness, no timestamps embedded in generated sources, and
no machine-dependent variability. The generator and generated projects MUST be fully testable using native Rust
tools (cargo test). Unsafe code is DISCOURAGED and only allowed with explicit justification and code review.

Non-negotiable items:
- CLI must be implemented with clap and expose: `schema_to_rocket generate --schema <path> --out <path>`.
- On success: generator writes files to `--out` and prints the location. On failure: print a clear, typed error.
- No network calls or external service dependencies during generation.
- Generated code MUST use explicit types (prefer explicit signatures) and idiomatic Rust formatting.

Rationale: Determinism and explicit testing guarantees reproducible outputs and reliable CI.

## Compliance & Constraints
- Security: Generated projects MUST NOT include secrets or credentials; environment configuration MUST be
  externalized (e.g., env vars or configuration files excluded from VCS).
- Performance: Generators SHOULD aim for linear complexity in input size; costly operations MUST be documented
  and gated behind flags.
- Licensing: All code in this repository MUST have a compatible open-source license recorded in the project root
  (not enforced here — project maintainers MUST add it if missing).

## Development Workflow
- All code changes MUST include tests for new behavior. Tests for the generator SHOULD cover parsing, IR
  validation, and factory outputs (snapshots or AST comparisons).
- Pull requests that change generation outputs MUST include an example schema and the expected generated files or
  a clear delta description.
- Code review MUST verify: no AI-invocations, no network calls introduced, and generated examples compile on
  stable Rust.

## Governance
Amendments follow this procedure:
1. Proposed amendment submitted as a PR against this repository with a clear migration plan and a test or
   example demonstrating the change.
2. A semantic version bump recommendation MUST appear in the PR description with rationale (MAJOR / MINOR / PATCH
   per the constitution rules below).
3. Approval requires at least one reviewer other than the author and at least one maintainer sign-off.
4. Once merged, the PR author MUST update the `Last Amended` date and the constitution version in this file.

Versioning policy:
- MAJOR: Backward-incompatible governance or principle removals/semantic redefinitions.
- MINOR: New principle or materially expanded guidance without breaking older behavior.
- PATCH: Clarifications, typographical fixes, non-semantic refinements.

Compliance reviews:
- Every release that affects generator output MUST include a compliance checklist: schema compatibility, IR
  validation tests, and generated example that compiles with stable Rust.

**Version**: 1.0.0 | **Ratified**: 2025-11-21 | **Last Amended**: 2025-11-21
