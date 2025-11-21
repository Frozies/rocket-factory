#!/usr/bin/env bash
set -euo pipefail

# Idempotent cleanup for docker compose integration tests
PREFIX=${1:-rf_test_}

# Find compose projects matching prefix
projects=$(docker compose ls --format json 2>/dev/null | jq -r '.[]?.Name' 2>/dev/null || true)
if [ -z "$projects" ]; then
  echo "no compose projects found"
  exit 0
fi

for p in $projects; do
  if [[ "$p" == ${PREFIX}* ]]; then
    echo "Cleaning project: $p"
    COMPOSE_PROJECT_NAME=$p docker compose down -v --remove-orphans || true
  fi
done

# Remove volumes that match prefix
vols=$(docker volume ls --format '{{.Name}}' 2>/dev/null || true)
for v in $vols; do
  if [[ "$v" == ${PREFIX}* ]]; then
    echo "Removing volume: $v"
    docker volume rm -f "$v" || true
  fi
done

