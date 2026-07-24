#!/usr/bin/env bash
set -euo pipefail
DIR="$(cd "$(dirname "$0")" && pwd)"
CMD_URL="${CMD_URL:-http://localhost:8080}"
PERSON_ID="954177c4-aeb7-4d1e-b6d7-3e02fe9432cb"
curl -sS -X DELETE "${CMD_URL}/persons/${PERSON_ID}" -H 'Content-Type: application/json' -d @"${DIR}/delete-harry-osborn-command.json"
echo
