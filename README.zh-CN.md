# ddd-cqrs-4-rust-example

> DDD / CQRS / Event Sourcing 端到端 Rust 示例  
> 自 [`fuinorg/ddd-cqrs-4-java-example`](https://github.com/fuinorg/ddd-cqrs-4-java-example) 一比一迁移。
>
> [English](README.md) | [简体中文](README.zh-CN.md)

Java 基线 commit：`445ae4b6e277fcfc4396f26f1a8d53ede38f312b`。账本见 [docs/migration/file-map.csv](docs/migration/file-map.csv)。

## 快速开始

```bash
mkdir -p data
export SQLITE_URL=sqlite:data/cqrs-events.db
export DATABASE_URL=sqlite:data/cqrs-query.db
export ENABLE_NAME_UNIQUENESS=1

cargo run -p cqrs4r-example-axum-command
cargo run -p cqrs4r-example-axum-query

./demo/create-persons.sh
curl http://localhost:8081/persons
./demo/delete-harry-osborn.sh
curl http://localhost:8081/statistics
```

完整 E2E：`./demo/run-e2e.sh`

## 验收

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-targets --all-features
```

更多细节见英文 [README.md](README.md)。
