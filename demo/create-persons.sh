#!/usr/bin/env bash
set -euo pipefail
DIR="$(cd "$(dirname "$0")" && pwd)"
CMD_URL="${CMD_URL:-http://localhost:8080}"
curl -sS -X POST "${CMD_URL}/persons/create" -H 'Content-Type: application/json' -d @"${DIR}/create-peter-parker-command.json"
echo
curl -sS -X POST "${CMD_URL}/persons/create" -H 'Content-Type: application/json' -d @"${DIR}/create-mary-jane-watson-command.json"
echo
curl -sS -X POST "${CMD_URL}/persons/create" -H 'Content-Type: application/json' -d @"${DIR}/create-harry-osborn-command.json"
echo
