# ddd-cqrs-4-rust-example

> **End-to-end Rust example of DDD / CQRS / Event Sourcing**
> Idiomatic Rust translation of [`fuinorg/ddd-cqrs-4-java-example`](https://github.com/fuinorg/ddd-cqrs-4-java-example).
>
> [English](README.md) | [简体中文](README.zh-CN.md)

[![License](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.88%2B-orange?logo=rust)](https://www.rust-lang.org)
[![Edition](https://img.shields.io/badge/Edition-2024-orange)](https://doc.rust-lang.org/edition-guide/)
[![Workspace Resolver](https://img.shields.io/badge/Resolver-v3-blueviolet)](https://doc.rust-lang.org/cargo/reference/resolver.html)
[![Workspace Version](https://img.shields.io/badge/version-0.5.0-blue)](https://github.com/ddd-4-rust/ddd-cqrs-4-rust-example)
[![Org](https://img.shields.io/badge/Org-ddd--4--rust-6366f1)](https://github.com/ddd-4-rust)
[![Java Source](https://img.shields.io/badge/Port%20of-fuinorg/ddd--cqrs--4--java--example-green?logo=github)](https://github.com/fuinorg/ddd-cqrs-4-java-example)
[![Progress](https://img.shields.io/badge/Migration-ledger-green)](docs/migration/MIGRATION_STATUS.md)

Java baseline commit: `445ae4b6e277fcfc4396f26f1a8d53ede38f312b` (Release 0.5.0). See [docs/migration/file-map.csv](docs/migration/file-map.csv).

---

## What is this?

Runnable Person CQRS demo using:

- [`ddd-4-rust`](../ddd-4-rust) — aggregates, domain events, repositories
- [`cqrs-4-rust`](../cqrs-4-rust) — commands / SimpleResult
- `axum` (Spring Boot slot) / `actix-web` (Quarkus slot)
- SQLite event store + query projections (EventStoreDB container in compose for Phase F)

---

## Workspace layout

```text
crates/
  cqrs4r-example-core/           # Domain (shared)
  cqrs4r-example-axum-command/   # Command HTTP :8080
  cqrs4r-example-axum-query/     # Query HTTP :8081
  cqrs4r-example-actix-command/
  cqrs4r-example-actix-query/
demo/                            # curl scripts + run-e2e.sh
docker-compose.yml               # EventStoreDB + MariaDB
```

---

## Quick start (axum)

```bash
# From this repo (requires sibling ../ddd-4-rust and ../cqrs-4-rust)
mkdir -p data
export SQLITE_URL=sqlite:./data/cqrs-events.db
export DATABASE_URL=sqlite:./data/cqrs-query.db
export ENABLE_NAME_UNIQUENESS=1

cargo run -p cqrs4r-example-axum-command
cargo run -p cqrs4r-example-axum-query

# Create persons (demo JSON)
./demo/create-persons.sh
curl http://localhost:8081/persons
./demo/delete-harry-osborn.sh
curl http://localhost:8081/statistics

# Or full script:
./demo/run-e2e.sh
```

### Actix

```bash
cargo run -p cqrs4r-example-actix-command
cargo run -p cqrs4r-example-actix-query
```

### Build & test

```bash
cargo fmt --all --check
cargo check --workspace --all-targets --all-features
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-targets --all-features
cargo test --workspace --all-targets --all-features   # second round
```

### Compose (infra)

```bash
docker compose up -d   # EventStoreDB :2113 + MariaDB :3306
```

Default app event store remains SQLite (`SQLITE_URL`) until an upstream EventStoreDB adapter is wired; set `USE_MEMORY_EVENT_STORE=1` for in-process tests.

---

## API

| Side | Method | Path |
|------|--------|------|
| Command | POST | `/persons/create` |
| Command | DELETE | `/persons/{id}` |
| Query | GET | `/persons` |
| Query | GET | `/persons/{id}` |
| Query | GET | `/statistics` |

---

## License

Apache 2.0 — see [LICENSE](LICENSE). Port of fuinorg Apache-2.0 Java example.
