# ddd-cqrs-4-rust-example 使用指南

> 面向使用者的快速开始。架构见 [ARCHITECTURE.md](./ARCHITECTURE.md)；迁移计划见 [IMPLEMENTATION_PLAN.md](./IMPLEMENTATION_PLAN.md)。

---

## 当前状态（2026-07-23）

Command / Query HTTP 与 SQLite EventStore 本地演示可用。Query 侧通过
`cqrs-4-rust` 的 `AxumJpaViewManager` / `ActixJpaViewManager`（对齐 Java
`SpringJpaViewManager` / `QuarkusJpaViewManager`）按 CRON 投影读模型。

Docker（EventStoreDB + MariaDB）端到端仍属后续阶段。

---

## 本地快速开始（SQLite）

### 1. 启动服务（axum）

```bash
cargo run -p cqrs4r-example-axum-query    # :8081
cargo run -p cqrs4r-example-axum-command  # :8080
```

### 2. 执行 demo

```bash
cd demo
./create-persons.sh
curl -s http://localhost:8081/persons | jq .
./delete-harry-osborn.sh
curl -s http://localhost:8081/persons | jq .
curl -s http://localhost:8081/statistics | jq .
```

Actix 对应包：`cqrs4r-example-actix-command` / `cqrs4r-example-actix-query`。

---

## 目标用法（基础设施齐全后）

### 1. 依赖

- Rust toolchain（与 `ddd-4-rust` MSRV 一致）
- Docker（EventStoreDB + MariaDB）

### 2. 启动基础设施

```bash
cd ddd-cqrs-4-rust-example
docker compose up -d
```

### 3. 启动服务（axum）

```bash
cargo run -p cqrs4r-example-axum-query    # :8081
cargo run -p cqrs4r-example-axum-command  # :8080
```

### 4. 执行 demo

同「本地快速开始」第 2 步。

### 5. 契约提示

- Create：`POST http://localhost:8080/persons/create`
- Delete：`DELETE http://localhost:8080/persons/{uuid}`
- JSON 字段使用 kebab-case（`event-id`、`entity-id-path`），见计划附录 B

---

## 与 Java 示例对照

| 步骤 | Java | Rust |
|---|---|---|
| Compose | EventStore + MariaDB | 同左（完成后） |
| Command | Spring Boot | axum |
| Query | Spring Boot | axum（默认 8081） |
| Demo | `demo/*.sh` | 同名脚本 |

差异详见 [compatibility.md](./compatibility.md)。
