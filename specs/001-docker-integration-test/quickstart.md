Quickstart: Run integration test with docker compose

1. Copy environment example:

   cp ../../docker/.env.example .env

2. Start docker compose with a unique project name:

   export COMPOSE_PROJECT_NAME=rf_test_$(uuidgen | tr -d '-')
   docker compose -f ../../docker/docker-compose.yml up -d --build

3. Discover mapped host port and run tests:

   docker compose -f ../../docker/docker-compose.yml port api 8000
   cargo test --test integration_docker -- --nocapture

4. Tear down when done:

   docker compose -f ../../docker/docker-compose.yml down -v

