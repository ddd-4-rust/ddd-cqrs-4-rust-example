# Migration status

**Updated:** 2026-07-23  
**Java source_commit:** `445ae4b6e277fcfc4396f26f1a8d53ede38f312b` (Release 0.5.0)

## Summary

| Metric | Status |
|--------|--------|
| Domain behavior + unit tests | **complete** |
| Axum command/query bins | **complete** |
| Actix HTTP aligned to core | **complete** |
| Projector + SQLite query | **complete** |
| Demo scripts + compose | **complete** |
| CI fmt/clippy/test×2 | **complete** |
| Name uniqueness via query | **complete** (`ENABLE_NAME_UNIQUENESS=1`) |
| EventStoreDB as default app store | **deferred** — compose ships ESDB; app default is SQLite `SqliteEventStore` until upstream ESDB adapter exists; `USE_MEMORY_EVENT_STORE=1` for IT |

Ledger rows: see [file-map.csv](file-map.csv). Quarkus domain duplicates marked `shared-via-core`.

## Acceptance

```bash
cargo test --workspace --all-targets --all-features
./demo/run-e2e.sh
```
