# Feature Specification: Docker Integration Test

**Feature Branch**: `001-docker-integration-test`  
**Created**: 2025-11-21  
**Status**: Ready for planning

## User Scenarios & Testing

P1 — Automated test harness starts docker compose, waits for readiness, runs tests, and tears down.
- Health check: GET /health => 200
- API binary: `rocket-forge` listening on port 8000 inside the container; host port is dynamically mapped per run
- Postgres DB name: per-run unique `blog_service_<short-uid>` (created via env override)
- SQL init: enables `pgcrypto`, creates `users` and `posts` with UUID PKs (`gen_random_uuid()`/`uuid_generate_v4()`) and `created_at` DEFAULT now()
- Tests exercise POST/GET/PUT/DELETE on `/users` and `/posts` using UUID ids

## Functional Requirements

- FR-001: Provide a multi-stage `Dockerfile` that builds `rocket-forge` and produces a minimal runtime image named to run the `rocket-forge` binary.
- FR-002: Add `docker-compose.yml` with `postgres:15.4` and an `api` service; publish container port 8000 to a dynamically-assigned host port so multiple test runs can run concurrently. Allow Postgres envs to be overridden via environment variables (POSTGRES_USER, POSTGRES_PASSWORD, POSTGRES_DB).
- FR-003: Add `docker/init.sql` enabling `pgcrypto` and creating `users` and `posts` schemas (UUID PKs, created_at defaults). This `init.sql` is the canonical DB initialization for the integration test harness.
- FR-004: Add `tests/integration_docker.rs` that programmatically starts `docker compose up -d` with a unique `COMPOSE_PROJECT_NAME` and `POSTGRES_DB`, discovers the mapped host port, waits/retries for DB and health endpoint, runs the CRUD sequence, then runs `docker compose down -v` to teardown.

## Success Criteria

- SC-001: Integration test completes end-to-end under 90s on CI-standard runner.
- SC-002: All CRUD calls return expected HTTP statuses and JSON; health endpoint returns 200.
- SC-003: Tests are repeatable and isolated; each run uses a unique DB and project name to avoid cross-run contamination.

## Key Entities

- User: id (UUID), name, email, created_at
- Post: id (UUID), user_id (UUID), title, body, created_at

## Assumptions

- Tests will programmatically start and stop docker compose using the local `docker` executable and `COMPOSE_PROJECT_NAME` to isolate runs.
- API reads `DATABASE_URL` (full connection string) and listens on 0.0.0.0:8000. The integration test harness will set `DATABASE_URL` to point at an application role created by `docker/init.sql` (see Notes).
- Health endpoint for readiness is GET /health returning 200.

## Notes

This spec documents deterministic test orchestration: unique per-run DB, dynamic host port mapping for the API, and automatic lifecycle for compose to ensure isolation and repeatability.

- DB initialization: the integration test harness uses the static `docker/init.sql` file (FR-003) applied by Postgres on container init as the canonical source-of-truth for the test schema.
- DB role policy: `docker/init.sql` will be written to run under the Postgres superuser (the container's initial admin). As part of init it will create a limited application role (example: `app_user`) with only the privileges required by the API and a password. The test harness will supply a `DATABASE_URL` that uses that application role for the API process. (This follows the pattern: superuser sets up DB and limited role, API runs with limited role credentials.)
