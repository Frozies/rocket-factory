# Tasks: Docker Integration Test (001-docker-integration-test)

Goal: Implement a repeatable, CI-friendly Docker-based integration test harness for the generated Rocket API.

Phase 1 — Setup (project artifacts)

- [X] T001 [P] Create DB init script at docker/init.sql
  - Paths: `docker/init.sql`
  - Description: Add SQL that enables `pgcrypto` and creates `users` and `posts` tables with UUID PK defaults and `created_at` defaults.
  - Steps:
    - Write `CREATE EXTENSION IF NOT EXISTS pgcrypto;` and table DDL from plan.
    - Add comment explaining usage and that it is applied by compose volume mount.
  - Est: 1h | Owner: dev
  - Acceptance: `docker run --rm -e POSTGRES_PASSWORD=postgres -e POSTGRES_DB=tmpdb -e POSTGRES_USER=postgres -v $(pwd)/docker/init.sql:/docker-entrypoint-initdb.d/init.sql postgres:15.4` results in tables present when connecting with psql.
  - Dependencies: none
  - CI notes: included as volume mount so CI can rebuild DB per-run
  - Rollback/cleanup: delete `docker/init.sql` and re-run compose; no DB migration performed here

- [X] T002 [P] Add multi-stage Dockerfile at docker/Dockerfile
  - Paths: `docker/Dockerfile`
  - Description: Builder stage (rust:1.76-bullseye) builds `rocket-forge` with `cargo --locked --release`; runtime stage uses small base (default debian:bookworm-slim) and copies the binary; EXPOSE 8000 and ENTRYPOINT set.
  - Steps:
    - Create builder stage with explicit CARGO_HOME/CARGO_TARGET_DIR and `cargo build --release --locked`.
    - Copy target/release/rocket-forge into runtime image; set USER non-root if desired.
    - Document pinned images and rationale in comment header.
  - Est: 2h | Owner: dev
  - Acceptance: `docker build -f docker/Dockerfile -t rocket-forge:test .` yields image that runs and listens on port 8000 inside container (verify with `docker run -p 0:8000` and container listening check).
  - Dependencies: none (compose build will use this)
  - CI notes: build should use cache-friendly layers and `--pull` avoided in CI to reduce flakiness
  - Rollback/cleanup: remove built images via `docker image rm rocket-forge:test`

- [X] T003 Create docker-compose at docker/docker-compose.yml
  - Paths: `docker/docker-compose.yml`
  - Description: Define `postgres` (postgres:15.4) and `api` services. Allow overriding POSTGRES_* envs and map `api` container port 8000 to a dynamic host port.
  - Steps:
    - Add services for `postgres` (envs from env file) and `api` (build: ./docker).
    - Use compose v2 default dynamic port mapping (omit host port) and ensure `depends_on` exists for readability.
    - Add volume mount to inject `docker/init.sql` into Postgres initialization directory.
  - Est: 1h | Owner: dev
  - Acceptance: `COMPOSE_PROJECT_NAME=test1 POSTGRES_DB=blog_service_test docker compose -f docker/docker-compose.yml up -d --build` starts both services and Postgres contains initialized tables.
  - Dependencies: T001, T002 recommended before run
  - CI notes: use same file in CI; prefer `docker compose` plugin; ensure runner has compose v2
  - Rollback/cleanup: `COMPOSE_PROJECT_NAME=test1 docker compose -f docker/docker-compose.yml down -v`

Phase 2 — Foundational (docs, examples, CI pre-reqs)

- [X] T004 [P] Add `.env.example` and quickstart notes
  - Paths: `docker/.env.example`, `specs/001-docker-integration-test/quickstart.md`
  - Description: Provide example overrides for POSTGRES_USER, POSTGRES_PASSWORD, POSTGRES_DB and a short note how to run tests locally.
  - Steps:
    - Create `.env.example` with safe defaults (no secrets) and comments.
    - Add quickstart with commands to run compose and run the test locally.
  - Est: 0.5h | Owner: dev
  - Acceptance: Developer can follow quickstart to start compose with example envs
  - Dependencies: T003
  - CI notes: reference `.env.example` in pipeline docs
  - Rollback/cleanup: remove files if necessary

Phase 3 — User Story: P1 Automated Docker-based integration test

- [X] T005 \[US1] Implement integration test harness at tests/integration_docker.rs
  - Paths: `tests/integration_docker.rs`
  - Description: Single, independently-runnable integration test that programmatically runs `docker compose up -d --build` with unique `COMPOSE_PROJECT_NAME` and `POSTGRES_DB`, waits for readiness, runs CRUD checks against `/users` and `/posts`, captures logs on failure, and tears down compose.
  - Steps:
    - Generate short UID (timestamp + random hex) for COMPOSE_PROJECT_NAME and POSTGRES_DB.
    - Spawn `docker compose -f docker/docker-compose.yml up -d --build` with env overrides.
    - Discover mapped host port for `api` (parse `docker compose ps --format json` or use `docker port`).
    - Wait for Postgres readiness (pg_isready or TCP connect) with timeout 30s and exponential backoff.
    - Poll `http://127.0.0.1:<port>/health` with exponential backoff up to 60s.
    - Execute CRUD flow: POST/GET/PUT/DELETE for `/users` and `/posts`, asserting expected HTTP statuses and JSON shapes.
    - On failure: capture `docker compose logs --no-color` and `docker compose ps --format json` and write to `target/integration-logs/<uid>/`.
    - Finally: run `docker compose down -v --remove-orphans` with same COMPOSE_PROJECT_NAME and remove created volumes.
  - Est: 3h | Owner: dev
  - Acceptance: `cargo test --test integration_docker` passes locally (CI: must finish <90s). Tests create logs on failure under `target/integration-logs/<uid>/`.
  - Dependencies: T001, T002, T003
  - CI notes: require docker-enabled runner; set test timeout to 90s; export artifacts on failure
  - Rollback/cleanup: ensure `down -v` runs in finally; include forced cleanup script in CI if leftovers remain

- [X] T006 [P] \[US1] Add test utilities for retries, port discovery, and log capture
  - Paths: `tests/common/integration.rs` (or `tests/util.rs`)
  - Description: Reusable helpers for readiness polling, docker port discovery, and atomic log capture to `target/integration-logs/<uid>/`.
  - Steps:
    - Implement exponential backoff helper with configurable timeout.
    - Implement `discover_api_port(compose_project: &str) -> Result<u16>` using `docker compose ps --format json`.
    - Implement log capture helper that writes logs/artifacts on error.
  - Est: 1h | Owner: dev
  - Acceptance: Unit tests (if added) validate helpers; integration test uses helpers and becomes concise.
  - Dependencies: T005
  - CI notes: mark as small, parallelizable change; safe to modify independently
  - Rollback/cleanup: remove helper files and inline helpers back into test if needed

Phase 4 — CI job, artifacts & cleanup

- [X] T007 Add CI job `.github/workflows/integration-docker.yml`
  - Paths: `.github/workflows/integration-docker.yml`
  - Description: Add a workflow that runs the integration test on a docker-enabled runner, uploads `target/integration-logs/<uid>/` on failure, and includes forced cleanup step.
  - Steps:
    - Create job with `runs-on: ubuntu-latest` (or runner with docker); checkout; set up Docker; run `cargo test --test integration_docker -- --nocapture` with timeout 15m; upload artifacts on failure.
    - Add a final cleanup step that lists and force-removes containers/volumes with the test prefix to avoid leaks.
  - Est: 2h | Owner: dev
  - Acceptance: CI run executes, artifacts available on failure; job completes within 15m.
  - Dependencies: T005, T006
  - CI notes: recommend privileged runner or use a self-hosted runner with Docker; add `CONTAINERD`/DinD notes in workflow
  - Rollback/cleanup: disable workflow or remove file to revert

- [X] T008 Cleanup & resilience improvements
  - Paths: `scripts/cleanup_docker_tests.sh`, updated CI job
  - Description: Add a simple cleanup script and tighten timeouts/retries in tests; ensure final cleanup always runs.
  - Steps:
    - Add script that removes containers and volumes matching `blog_service_*` or the composed prefix.
    - Update CI job to call cleanup script in `finally`/`post` steps.
  - Est: 0.5h | Owner: dev
  - Acceptance: No leftover containers/volumes after CI job or local test runs.
  - Dependencies: T007
  - CI notes: script must be idempotent and safe for non-test containers
  - Rollback/cleanup: remove script

Final Phase — Polish & cross-cutting

- [X] T009 [P] Add quick notes to `specs/001-docker-integration-test/README.md` summarizing how to run locally and CI expectations
  - Paths: `specs/001-docker-integration-test/README.md`
  - Est: 0.25h | Owner: dev
  - Acceptance: Developer can follow README to run tests locally
  - Dependencies: T004, T005

Dependencies (story completion order):
- T001, T002 -> T003 -> T005 -> T006 -> T007 -> T008 -> T009

Parallel execution examples:
- T001 and T002 can be worked on in parallel (different files). Marked [P].
- T004 and T006 are parallelizable to test harness implementation (docs vs helpers).

Implementation strategy (MVP-first):
- MVP: deliver T001, T002, T003, T005 (integration harness that runs end-to-end). Add CI (T007) after MVP stabilizes.

Summary metrics:
- Total tasks: 9
- Tasks for US1: 3 (T005, T006, T008)
- Parallel opportunities: T001/T002, T004/T006
