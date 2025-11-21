# Implementation Plan: [FEATURE]

**Branch**: `[###-feature-name]` | **Date**: [DATE] | **Spec**: [link]
**Input**: Feature specification from `/specs/[###-feature-name]/spec.md`

**Note**: This template is filled in by the `/speckit.plan` command. See `.specify/templates/commands/plan.md` for the execution workflow.

## Summary

[Extract from feature spec: primary requirement + technical approach from research]

## Technical Context

<!--
  ACTION REQUIRED: Replace the content in this section with the technical details
  for the project. The structure here is presented in advisory capacity to guide
  the iteration process.
-->

**Language/Version**: Rust (stable, record exact toolchain in plan: e.g., 1.76 or NEEDS CLARIFICATION)  
**Primary Dependencies**: [e.g., clap, serde, sqlx, rocket or NEEDS CLARIFICATION]  
**Storage**: PostgreSQL (sqlx) or N/A  
**Testing**: cargo test (unit + integration) and generator output validation via compile checks  
**Target Platform**: Linux server (CI) and local development  
**Project Type**: CLI code generator + generated Rocket.rs API projects  
**Performance Goals**: [domain-specific, e.g., generation time targets or NEEDS CLARIFICATION]  
**Constraints**: Deterministic outputs, no network calls during generation, all generated code compiles on stable Rust  
**Scale/Scope**: [domain-specific, e.g., number of models/types expected]

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

This project adheres to the `rocket-forge` constitution. Before Phase 0 completes, the plan MUST verify the following gates:

- Schema Format gate: Feature must accept/produce YAML schema documents following the canonical schema DSL.
- IR gate: Plan must include IR validation rules for new model fields or types and an explicit error model.
- Factory gate: Any new file generation must follow the FileFactory trait pattern and add/modify factories explicitly.
- Determinism gate: Plans that propose variable outputs (timestamps, randomness) are rejected unless a deterministic alternative is provided.
- Rust Stability gate: Generated outputs and generator changes MUST compile on stable Rust; any deviation MUST include a strong justification and migration path.

Document the checks performed and point to tests or example schemas used to validate each gate.

## Project Structure

### Documentation (this feature)

```text
specs/[###-feature]/
├── plan.md              # This file (/speckit.plan command output)
├── research.md          # Phase 0 output (/speckit.plan command)
├── data-model.md        # Phase 1 output (/speckit.plan command)
├── quickstart.md        # Phase 1 output (/speckit.plan command)
├── contracts/           # Phase 1 output (/speckit.plan command)
└── tasks.md             # Phase 2 output (/speckit.tasks command - NOT created by /speckit.plan)
```

### Source Code (repository root)
<!--
  ACTION REQUIRED: Replace the placeholder tree below with the concrete layout
  for this feature. Delete unused options and expand the chosen structure with
  real paths (e.g., apps/admin, packages/something). The delivered plan must
  not include Option labels.
-->

```text
# [REMOVE IF UNUSED] Option 1: Single project (DEFAULT)
src/
├── models/
├── services/
├── cli/
└── lib/

tests/
├── contract/
├── integration/
└── unit/

# [REMOVE IF UNUSED] Option 2: Web application (when "frontend" + "backend" detected)
backend/
├── src/
│   ├── models/
│   ├── services/
│   └── api/
└── tests/

frontend/
├── src/
│   ├── components/
│   ├── pages/
│   └── services/
└── tests/

# [REMOVE IF UNUSED] Option 3: Mobile + API (when "iOS/Android" detected)
api/
└── [same as backend above]
```

**Structure Decision**: [Document the selected structure and reference the real
directories captured above]

## Complexity Tracking

> **Fill ONLY if Constitution Check has violations that must be justified**

| Violation | Why Needed | Simpler Alternative Rejected Because |
|-----------|------------|-------------------------------------|
| [e.g., 4th project] | [current need] | [why 3 projects insufficient] |
| [e.g., Repository pattern] | [specific problem] | [why direct DB access insufficient] |
