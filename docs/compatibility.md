# ddd-cqrs-4-rust-example 兼容性说明

> Java 示例（fuinorg/ddd-cqrs-4-java-example）↔ Rust 示例的兼容矩阵与已知差异。
> 总计划见 [IMPLEMENTATION_PLAN.md](./IMPLEMENTATION_PLAN.md)。

---

## 一、功能兼容矩阵

| 能力 | 兼容性 | 说明 |
|---|---|---|
| Person 创建（命令 + 事件） | 🎯 目标 100% | Phase B–C |
| Person 删除（软删事件） | 🎯 目标 100% | **禁止**流 purge |
| 乐观并发版本 | 🎯 目标 100% | Delete 带 version |
| PersonList 投影 | 🎯 目标 100% | Phase D |
| Statistics 投影 | 🎯 目标 100% | Phase D |
| HTTP 路径 `/persons*` `/statistics*` | 🎯 目标 100% | |
| demo JSON 字段（kebab-case） | 🟡 需 serde rename | 见计划附录 B |
| EventStoreDB 部署 | 🟡 Phase D/F | Phase C 可用 in-memory |
| Spring DI / Quarkus CDI | ❌ 不移植 | 改为显式组装 |
| Bean Validation 注解 | 🟡 语义对齐 | 构造期 `Result` |
| 姓名唯一性跨端检查 | 🟡 | Java Controller 仍为 TODO；Phase 5 补真查询 |

---

## 二、已知差异

### 2.1 端口

| | Java 典型 | Rust 默认 |
|---|---|---|
| Command | 8080 | 8080 |
| Query | 8080（另一进程） | **8081**（同机双进程） |

### 2.2 时间戳

Java demo 使用 `2019-11-17T10:27:13.183+01:00[Europe/Berlin]`（含 zone id）。
Rust 建议：

1. 优先解析为 `DateTime<FixedOffset>` / `Utc`
2. 或接受 RFC3339 子集并在 GUIDE 中给出等价 JSON

### 2.3 读模型表名

Java Spring：`SPRING_PERSON_LIST`；Quarkus：`QUARKUS_PERSON_LIST`。
Rust 默认：`person_list`（可用配置对齐 Spring 表名以便对照）。

### 2.4 异步模型

Java 命令处理多为同步阻塞；Rust HTTP handler 为 async，领域逻辑可保持同步。

### 2.5 双栈

| Java | Rust |
|---|---|
| Spring Boot（主） | axum（主，行为金样） |
| Quarkus（broken） | actix（以 axum 为准，不跟 broken Java） |

---

## 三、错误码对齐

| 场景 | HTTP |
|---|---:|
| 校验失败 | 400 |
| 聚合/版本不存在 | 404 |
| 已存在 / 版本冲突 / 重名 | 409 |
| 已删除 | 410 |
| 命令执行失败 | 500 |

响应体对齐 `SimpleResult`（OK / ERROR + shortId + message）。
