# deployment-agent

A small long-running Rust daemon that polls a Postgres `deployments` table for jobs and executes Start/Stop/Restart using Docker CLI. It is designed to be portable (uses a Docker CLI trait) and safe to run as a systemd service.

Environment variables

- DATABASE_URL: Postgres connection string (required)
- POLL_INTERVAL_SECONDS: how often to poll for new jobs (default 5)
- MAX_RETRIES: default maximum retry attempts (default 5)
- BACKOFF_BASE_SECONDS: base seconds for exponential backoff (default 2)

Systemd unit example

[Unit]
Description=Deployment Agent
After=network.target

[Service]
Type=simple
Environment=DATABASE_URL=postgres://user:pass@localhost/dbname
Environment=MAX_RETRIES=5
Environment=POLL_INTERVAL_SECONDS=5
ExecStart=/usr/bin/deployment-agent
Restart=on-failure

[Install]
WantedBy=multi-user.target

Notes
- The agent expects a `deployments` table to exist. See migrations/V2__create_deployments_table.sql for schema.
- The Docker execution is performed via the system's `docker` CLI. The implementation is behind a trait so it can be replaced with a Docker API in the future.

