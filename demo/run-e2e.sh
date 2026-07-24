#!/usr/bin/env bash
# End-to-end demo: create three persons, list, delete Harry, statistics.
set -euo pipefail
DIR="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$DIR/.." && pwd)"
CMD_URL="${CMD_URL:-http://localhost:8080}"
QRY_URL="${QRY_URL:-http://localhost:8081}"
export SQLITE_URL="${SQLITE_URL:-sqlite:${ROOT}/data/cqrs-events.db}"
export DATABASE_URL="${DATABASE_URL:-sqlite:${ROOT}/data/cqrs-query.db}"
export ENABLE_NAME_UNIQUENESS="${ENABLE_NAME_UNIQUENESS:-1}"
mkdir -p "${ROOT}/data"

cleanup() {
  [[ -n "${CMD_PID:-}" ]] && kill "$CMD_PID" 2>/dev/null || true
  [[ -n "${QRY_PID:-}" ]] && kill "$QRY_PID" 2>/dev/null || true
}
trap cleanup EXIT

cd "$ROOT"
cargo build -p cqrs4r-example-axum-command -p cqrs4r-example-axum-query
cargo run -p cqrs4r-example-axum-command &
CMD_PID=$!
cargo run -p cqrs4r-example-axum-query &
QRY_PID=$!

echo "Waiting for services..."
for i in $(seq 1 60); do
  if curl -sf "${CMD_URL}/persons/create" -o /dev/null -w '' -X OPTIONS 2>/dev/null \
     || curl -sf "${QRY_URL}/persons" -o /dev/null; then
    break
  fi
  sleep 1
done
sleep 2

bash "${DIR}/create-persons.sh"
sleep 2
echo "=== GET /persons ==="
curl -sS "${QRY_URL}/persons" | tee /tmp/persons.json
echo
bash "${DIR}/delete-harry-osborn.sh"
sleep 2
echo "=== GET /persons (after delete) ==="
curl -sS "${QRY_URL}/persons"
echo
echo "=== GET /statistics ==="
curl -sS "${QRY_URL}/statistics"
echo
echo "E2E demo finished."
