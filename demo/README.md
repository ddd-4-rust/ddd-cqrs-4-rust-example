# Demo scripts

```bash
# Start services (axum) then:
./create-persons.sh
curl http://localhost:8081/persons
./delete-harry-osborn.sh
curl http://localhost:8081/statistics

# Or one-shot:
./run-e2e.sh
```

Environment:

- `CMD_URL` (default `http://localhost:8080`)
- `QRY_URL` (default `http://localhost:8081`)
- `SQLITE_URL` / `DATABASE_URL` / `ENABLE_NAME_UNIQUENESS`
