# Implementation Plan: Docker Integration Test

**Branch**: `001-docker-integration-test` | **Date**: 2025-11-21 | **Spec**: `specs/001-docker-integration-test/spec.md`
**Input**: Feature specification from `/specs/001-docker-integration-test/spec.md`

## Summary

Add a reproducible Docker-based integration test harness that builds the `rocket-forge` API binary in a multi-stage `Dockerfile`, brings up a Postgres 15.4 service via `docker-compose.yml` with per-run overrides, initializes the DB from `docker/init.sql`, and runs `tests/integration_docker.rs` which orchestrates compose lifecycle, readiness checks, CRUD tests against `/users` and `/posts`, then tears everything down.

## Technical Context

**Language/Version**: Rust (stable, e.g., 1.76 - record in quickstart)  
**Primary Dependencies**: rocket (0.5), sqlx (Postgres), serde, uuid, chrono (as per constitution)  
**Storage**: PostgreSQL 15.4 (pinned image)  
**Testing**: cargo test; integration harness runs `docker compose` and executes HTTP-based CRUD tests  
**Target Platform**: Linux (local + CI runners supporting Docker)  
**Project Type**: CLI generator + generated Rocket.rs API; this feature adds CI-friendly integration tests  
**Performance Goals**: Test completes under 90s on CI-standard runner (SC-001)  
**Constraints**: Must follow project constitution: deterministic outputs, no secrets in VCS, generated outputs compile on stable Rust  

## Constitution Check

The plan is evaluated against the rocket-forge constitution (v1.0.0). Gates and status:

- Schema Format gate: N/A to this feature (no schema format changes). Status: PASS
- IR gate: No new IR fields or types are introduced; plan uses existing UUID/date types. Status: PASS
- Factory gate: No changes to code generation factories; tests and Docker artifacts are ancillary. Status: PASS
- Determinism gate: Plan ensures per-run uniqueness via environment overrides and deterministic DB init script; no randomness in generated sources. Status: PASS
- Rust Stability gate: All runtime and tests target stable Rust toolchain. Status: PASS

All gates pass; no violations.

## Technical Design

- Multi-stage Dockerfile (FR-001):
  - Stage 1 (builder): Use a pinned Rust toolchain image (e.g., rust:1.76-bullseye) to build `rocket-forge` with cargo --locked --release. Use explicit cargo target-dir and clean build steps.
  - Stage 2 (runtime): Use a minimal distroless base (pinned by digest) to minimize final image surface. Copy the `rocket-forge` binary into the runtime image, ensure any required CA certs are present, and set ENTRYPOINT to `./rocket-forge` and expose 8000.

- docker-compose.yml (FR-002):
  - Services: `postgres` (image: postgres:15.4, pinned) and `api` (built from local Dockerfile).
  - Postgres envs: POSTGRES_USER, POSTGRES_PASSWORD, POSTGRES_DB must be overridable via environment variables or an `.env` file.
  - `api` service maps container port 8000 to host using dynamic mapping and tests will discover mapped host port via `docker compose ps --format json` or `docker port`.
  - Use `depends_on` for compose but rely on active healthchecks in test harness for readiness.

- `docker/init.sql` (FR-003):
  - Enable pgcrypto and create `users` and `posts` tables as detailed in the spec. This static `init.sql` is applied by Postgres on first container startup and is the canonical DB initialization for the integration tests. It will also include SQL that creates an application role (example: `app_user`) with a password and grants it limited privileges for the `rocket-forge` API to use.

- Integration test harness (FR-004): `tests/integration_docker.rs`
  - Generate a short unique id (timestamp+random hex) for COMPOSE_PROJECT_NAME and POSTGRES_DB (e.g., blog_service_ab12cd). Note: randomness limited to test runtime only and not applied to generated sources.
  - Run `COMPOSE_PROJECT_NAME=$NAME POSTGRES_DB=$DB docker compose up -d --build`.
  - Discover mapped host port for `api` and construct base URL `http://127.0.0.1:<port>`.
  - Wait/retry strategy:
    - Postgres: attempt TCP connect to host:pg_port OR use `pg_isready` against container; retry up to 30s.
    - API health: GET /health with exponential backoff up to 60s.
  - CRUD sequence: POST /users -> 201, GET -> 200, PUT -> 200, DELETE -> 204; same for /posts referencing user id. Use UUIDs returned by API.
  - Teardown: `docker compose down -v --remove-orphans` with same COMPOSE_PROJECT_NAME.
  - On failure: collect `docker compose ps`, `docker compose logs --no-color`, and `docker inspect` outputs and write to `target/integration-logs/<short-uid>/` as artifacts.

## Sequencing (ordered steps)

1. Create `docker/init.sql` content and add to repo. (1h)
2. Add multi-stage `Dockerfile` with pinned images and build tests locally. (2h)
3. Add `docker-compose.yml` with env overrides and dynamic port mapping. (1h)
4. Implement `tests/integration_docker.rs` harness with lifecycle, discovery, retries, and log capture. (3h)
5. Add CI job: docker-enabled runner, timeouts, artifact upload on failure. (2h)
6. Run CI, iterate on flakiness and timeouts. (2h)

Total estimated: 11h

## Minimal API Contract Assumptions

- GET /health -> 200
- Users resource: POST /users -> 201 (returns JSON with id), GET /users/{id} -> 200, PUT /users/{id} -> 200, DELETE /users/{id} -> 204
- Posts resource: POST /posts -> 201, GET/PUT/DELETE similar; `user_id` required for post creation; IDs are UUID strings

## CI Considerations

- Runner: the CI will require self-hosted docker-capable runners (no DinD/host-socket assumptions). Document runner labels and any required capabilities in the workflow. Do not rely on privileged DinD setups in the example workflow.
- Timeouts: Job timeout ~15m; test-level timeout 90s.
- Artifacts: On failure, upload `target/integration-logs/<short-uid>/` and `docker-compose.yml`, `Dockerfile`, and `docker/init.sql` snapshots.

## Rollback & Cleanup

- Tests use unique COMPOSE_PROJECT_NAME and DB name to avoid collisions. Teardown always runs `docker compose down -v` in finally block. CI job includes a cleanup step that forcibly removes containers and volumes matching prefix if the test fails.

## Deliverables

- `docker/Dockerfile` (multi-stage)  
- `docker-compose.yml`  
- `docker/init.sql`  
- `tests/integration_docker.rs`  
- CI job snippet and doc in `specs/001-docker-integration-test/quickstart.md`

## Open Questions / Risks

- Exact pinned runtime base image (distroless vs slim) — chosen to use a minimal distroless base by default for smaller image size and stricter runtime surface. If distroless is chosen, ensure required CA certs and minimal libc are present or copied from builder stage.
