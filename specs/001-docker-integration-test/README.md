Docker Integration Test

This spec provides instructions to run the integration tests using Docker Compose.

Quick run:

1. Copy env: cp ../../docker/.env.example .env
2. Start services with a unique compose project name:

   export COMPOSE_PROJECT_NAME=rf_test_$(uuidgen | tr -d '-')
   docker compose -f ../../docker/docker-compose.yml up -d --build

3. Run the integration test:

   cargo test --test integration_docker -- --nocapture

4. Collect logs in target/integration-logs/<project> if failures occur.


