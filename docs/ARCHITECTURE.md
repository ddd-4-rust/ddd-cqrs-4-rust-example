# ddd-cqrs-4-rust-example 架构总览

> 描述 Person CQRS/ES 示例的分层、crate 边界与 Java 对应关系。
> 实施细节见 [IMPLEMENTATION_PLAN.md](./IMPLEMENTATION_PLAN.md)。

---

## 一、分层架构

```text
┌─────────────────────────────────────────────────────────────┐
│  Client / demo scripts（curl + JSON 命令）                    │
└─────────────────────────────┬───────────────────────────────┘
                              │
        ┌─────────────────────┴─────────────────────┐
        ▼                                           ▼
┌───────────────────┐                     ┌───────────────────┐
│ Command 微服务     │                     │ Query 微服务       │
│ axum|actix :8080  │                     │ axum|actix :8081  │
│  controller       │                     │  controller       │
│  domain/Person    │                     │  views/*          │
│  EventStoreRepo   │                     │  sqlx read models │
└─────────┬─────────┘                     └─────────▲─────────┘
          │ append                                  │ project
          ▼                                         │
┌───────────────────┐                     ┌─────────┴─────────┐
│ EventStore        │────────────────────►│ MariaDB           │
│ (memory / ESDB)   │   pull events       │ person_list       │
└───────────────────┘                     │ statistics        │
                                          │ projection_pos    │
                                          └───────────────────┘
```

共享内核（`crates/cqrs4r-example-core`，对齐 sa-token-rs `sa-token-core`）：

- 值对象：`PersonId`、`PersonName`
- 事件：`PersonCreatedEvent`、`PersonDeletedEvent`
- 命令：`CreatePersonCommand`、`DeletePersonCommand`
- 聚合：`Person`
- 端口：`PersonRepository`

Workspace 布局：

```text
crates/
  cqrs4r-example-core/           # 领域真相源
  cqrs4r-example-axum-command/   # Spring 位 HTTP
  cqrs4r-example-axum-query/
  cqrs4r-example-actix-command/  # Quarkus 位 HTTP
  cqrs4r-example-actix-query/
```

---

## 二、与 Java 模块对应

| Java | Rust |
|---|---|
| `spring-boot/shared` + `command.domain` | `crates/cqrs4r-example-core` |
| `spring-boot/command`（HTTP） | `crates/cqrs4r-example-axum-command` |
| `spring-boot/query` | `crates/cqrs4r-example-axum-query` |
| `quarkus/*`（HTTP） | `crates/cqrs4r-example-actix-*`（P1） |
| `ddd-4-java` / `cqrs-4-java` | `ddd-4-rust` / `cqrs-4-rust` |

---

## 三、核心设计原则

| 原则 | 决策 |
|---|---|
| CQRS 边界 | command ↔ query **零编译期依赖** |
| 删除语义 | 只发 `PersonDeletedEvent`，禁止 purge 仓储流 |
| 错误处理 | `Result` + HTTP 映射表（404/409/410/400） |
| 双 Web 栈 | 领域共享，HTTP 适配分离 |
| 完成度 | 账本 + 测试证据，禁止虚报 |

---

## 四、关键数据流

### 4.1 Create

`POST /persons/create` → validate → `Person::create` → `repo.add` → EventStore append

### 4.2 Delete

`DELETE /persons/{id}` → `repo.read(id, version)` → `person.delete` → `repo.update`

### 4.3 Project

interval 1s → read projection stream → handlers → SQL upsert/delete → checkpoint

---

## 五、相关文档

- [IMPLEMENTATION_PLAN.md](./IMPLEMENTATION_PLAN.md)
- [compatibility.md](./compatibility.md)
- [migration/MIGRATION_STATUS.md](./migration/MIGRATION_STATUS.md)
- [GUIDE.md](./GUIDE.md)（Phase 0 后补全）
