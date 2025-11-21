#!/usr/bin/env bash
set -euo pipefail

# Script: scripts/run_export_test.sh
# Purpose: Build the generator, run it on a sample BlogService schema, and print/inspect generated files.
# Usage: bash scripts/run_export_test.sh

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT_DIR="$REPO_ROOT/tmp/generated_test"
SCHEMA_FILE="$REPO_ROOT/tmp/test_schema.yaml"

# Clean previous run
rm -rf "$OUT_DIR"
mkdir -p "$OUT_DIR"
mkdir -p "$(dirname "$SCHEMA_FILE")"

cat > "$SCHEMA_FILE" <<'YAML'
schema:
  name: BlogService
models:
  User:
    table: users
    fields:
      id: uuid primary key
      email: string not_null unique
      created_at: datetime

  Post:
    table: posts
    fields:
      id: uuid primary key
      user_id: uuid references User.id
      title: string not_null
      body: text
      created_at: datetime
YAML

echo "Building generator (cargo build)..."
cd "$REPO_ROOT"
cargo build

echo
echo "Running generator: cargo run -- generate --schema $SCHEMA_FILE --out $OUT_DIR"
# Pass args after -- to cargo run
cargo run -- generate --schema "$SCHEMA_FILE" --out "$OUT_DIR"

echo
echo "Generated files (relative to $OUT_DIR):"
find "$OUT_DIR" -type f | sed "s|$OUT_DIR/||g" | sort

# Helper to print a labeled file section
print_file() {
  local fpath="$1"
  echo
  echo "----- $fpath (first 200 lines) -----"
  if [ -f "$fpath" ]; then
    sed -n '1,200p' "$fpath"
  else
    echo "(missing)"
  fi
}

# Show key generated files
print_file "$OUT_DIR/Cargo.toml"
print_file "$OUT_DIR/src/models.rs"
print_file "$OUT_DIR/src/routes/mod.rs"

# Show each resource route file and highlight route macros and SQL snippets
if [ -d "$OUT_DIR/src/routes" ]; then
  for rf in "$OUT_DIR/src/routes"/*.rs; do
    [ -e "$rf" ] || continue
    echo
    echo "----- $(basename "$rf") routes and SQL snippets -----"
    echo "Route macros and handler names:"
    grep -E "#\[get|#\[post|#\[put|#\[delete|pub async fn" "$rf" || true
    echo
    echo "SQL snippets (SELECT/INSERT/UPDATE/DELETE lines):"
    grep -E "SELECT |INSERT INTO|UPDATE .* SET|DELETE FROM" "$rf" || true
  done
fi

# Basic checks
echo
echo "Basic checks:"
for expected in Cargo.toml src/main.rs src/db.rs src/models.rs src/routes/mod.rs; do
  if [ -f "$OUT_DIR/$expected" ]; then
    echo "OK: $expected exists"
  else
    echo "MISSING: $expected"
  fi
done

# Check for per-model route files
for mdl in user post; do
  if [ -f "$OUT_DIR/src/routes/$mdl.rs" ]; then
    echo "OK: routes/$mdl.rs exists"
  else
    echo "MISSING: routes/$mdl.rs"
  fi
done

echo
echo "Done. Inspect $OUT_DIR for full generated sources."

# Exit success
exit 0

