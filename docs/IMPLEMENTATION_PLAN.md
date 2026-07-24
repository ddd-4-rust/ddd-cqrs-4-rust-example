# ddd-cqrs-4-rust-example 最终实施计划

> **版本**：v1.0（基于 codegraph 全量审计 + sa-token-rs / hitool-rs 文档模板）
> **基线（Java）**：`/Users/wandl/workspaces/workspace-ddd4j/workspace-ddd4j-boot/ddd-cqrs-4-java-example`
> **目标（Rust）**：`/Users/wandl/workspaces/workspace-ddd4j/workspace-ddd4j-boot/ddd-cqrs-4-rust-example`
> **上游库依赖**：`ddd-4-rust` + `cqrs-4-rust`（同 workspace-ddd4j-boot 兄弟目录）
> **参考模板**：
> - `sa-token-rs/docs/IMPLEMENTATION_PLAN.md`（账本驱动、分阶段、验收门禁）
> - `hitool-rs/docs/IMPLEMENTATION_PLAN.md`（命名对齐、文件映射、技术决策）
> - `sa-token-rs/docs/ARCHITECTURE.md` / `compatibility.md` / `migration/*`
> **定位**：将 Java 示例的 **Person CQRS/ES 微服务** 一比一移植为 idiomatic Rust（axum / actix-web），行为与 HTTP/JSON 契约对齐，可端到端演示
> **状态**：待批准实施
> **Codegraph**：两侧均已索引（Java `.codegraph/`；Rust 于 2026-07-23 初始化，419 nodes / 726 edges）

---

## 目录

- [一、项目背景与目标](#一项目背景与目标)
- [二、Codegraph 审计结论（当前真实状态）](#二codegraph-审计结论当前真实状态)
- [三、核心设计原则](#三核心设计原则)
- [四、命名与类型映射规则](#四命名与类型映射规则)
- [五、Workspace 总体结构](#五workspace-总体结构)
- [六、运行时架构与数据流](#六运行时架构与数据流)
- [七、核心类型 / Trait 签名](#七核心类型--trait-签名)
- [八、关键技术决策汇总](#八关键技术决策汇总)
- [九、分阶段实施计划](#九分阶段实施计划)
- [十、依赖清单](#十依赖清单)
- [十一、测试与验收体系](#十一测试与验收体系)
- [十二、迁移文档体系](#十二迁移文档体系)
- [十三、风险与缓解](#十三风险与缓解)
- [十四、Java ↔ Rust 完整文件对应关系](#十四java--rust-完整文件对应关系)
- [十五、Phase 0 立即执行清单](#十五phase-0-立即执行清单)
- [附录 A：与 Java 示例的关键差异速查](#附录-a与-java-示例的关键差异速查)
- [附录 B：HTTP / JSON 契约黄金样本](#附录-bhttp--json-契约黄金样本)
- [附录 C：参考项目与上游库](#附录-c参考项目与上游库)

---

## 一、项目背景与目标

### 1.1 背景

[`fuinorg/ddd-cqrs-4-java-example`](https://github.com/fuinorg/ddd-cqrs-4-java-example) 展示如何在**不引入重量级 DDD 框架**的前提下，仅用：

- [`ddd-4-java`](https://github.com/fuinorg/ddd-4-java) — 聚合根、领域事件、仓储
- [`cqrs-4-java`](https://github.com/fuinorg/cqrs-4-java) — Command / View / Projector
- Spring Boot / Quarkus — HTTP 传输
- EventStoreDB（KurrentDB）— 事件存储
- MariaDB — 查询侧读模型

实现完整的 **Command 写端 + Query 读端** 微服务，领域为 **Person**（创建 / 删除 + 事件溯源 + 投影）。

Rust 侧应对齐同一哲学：

- [`ddd-4-rust`](../ddd-4-rust) + [`cqrs-4-rust`](../cqrs-4-rust) 提供原语
- `axum` / `actix-web` 提供 HTTP（对应 Spring Boot / Quarkus）
- EventStoreDB（或进程内 EventStore）+ SQL 读库完成端到端演示

### 1.2 目标

| 维度 | 目标 |
|---|---|
| **行为对齐** | Create / Delete Person → EventStore → Projection → Query API，与 Java demo 脚本结果一致 |
| **结构对齐** | `shared` / `command` / `query` 三件套；双 Web 栈（axum ↔ Spring，actix ↔ Quarkus 位） |
| **命名对齐** | 类型/方法业务词保留（`Person` / `CreatePersonCommand` / `kickout` 风格）；仅做 snake_case |
| **可运行** | `docker compose up` + `cargo run --bin …` + `demo/*.sh` 可复现 README 场景 |
| **可度量** | 迁移账本 `docs/migration/file-map.csv`；状态见 `MIGRATION_STATUS.md` |
| **文档** | rustdoc 标注「原 Java 对应文件/方法」；本目录文档齐全 |

### 1.3 非目标

- ❌ 不移植 Quarkus JAX-RS / CDI 注解本身（改为 actix 路由 + 显式组装）
- ❌ 不追求与 Java EventStore gRPC 客户端字节级兼容（协议语义对齐即可）
- ❌ 不把 `ddd4j` / `ddd4r` 框架示例混入本仓（本仓只演示 **fuin 风格** 轻量库用法）
- ❌ 不在本阶段做多聚合复杂域（仅 Person）
- ❌ 不把 README 中错误的 `/orders` curl 示例当作契约（契约以 Java Person API 为准）

### 1.4 主基线选择

| 栈 | Java 状态 | Rust 对应 | 优先级 |
|---|---|---|---|
| **Spring Boot** | ✅ 可运行（主路径） | **axum** | **P0** |
| **Quarkus** | ⚠️ README 标注 *Currently BROKEN* | **actix-web** | P1（结构对齐后复用 axum 领域逻辑） |

> **决策**：以 **Spring Boot → axum** 为行为黄金基线；actix 侧通过共享领域 crate 或同步拷贝保证同构，避免两套领域分叉。

---

## 二、Codegraph 审计结论（当前真实状态）

> 审计日期：2026-07-23。以下数字来自文件系统 + codegraph explore，**不以 README「Migration 76%」徽章为准**。

### 2.1 规模对比

| 指标 | Java | Rust | 说明 |
|---|---:|---:|---|
| 源文件（`.java` / `.rs`） | 103 | 40 | Rust 含 axum+actix 对称骨架 |
| `src/main` 业务文件（排除 `package-info`） | 74 | 40 | Rust 尚无独立 test 文件 |
| `src/test` | 19 | **0** | 严重缺口 |
| 可执行 `[[bin]]` / `main.rs` | Spring/Quarkus 应用入口齐全 | **0** | 无法 `cargo run` |
| `docker-compose` | EventStore + MariaDB | **无** | 无法本地联调 |
| `demo/` 脚本与 JSON | 6 个文件（curl 可跑） | 空 `demo/src/` | 无演示闭环 |
| `docs/` | 架构图等 | **本目录新建中** | — |

### 2.2 Java 侧能力（codegraph 已确认）

```text
Command 端
  POST /persons/create  → PersonController.create
    → validate CreatePersonCommand
    → new Person(id, name, CreatePersonService)  // 唯一性规则
    → PersonCreatedEvent (apply)
    → EventStorePersonRepository.add(person)

  DELETE /persons/{personId} → PersonController.delete
    → repo.read(id, version)
    → person.delete()  // PersonDeletedEvent；禁止 repo.delete（那是 purge）
    → repo.update(person)

Query 端
  定时 / 异步 QryCheckForViewUpdatesEvent
    → PersonListProjector / PersonListView
    → PersonCreatedEventHandler / PersonDeletedEventHandler
    → PersonListEntry (JPA → MariaDB)

  GET /persons、GET /persons/{id}
  GET /statistics、（按类型计数）
```

关键领域规则（必须在 Rust 保留）：

1. **姓名唯一**：`CreatePersonService.loadPersonIdByName`；冲突抛 `DuplicatePersonNameException`
2. **删除是软删事件**：`person.delete()` + `repo.update`；**禁止**调用仓储真正的 `delete`/`purge`
3. **乐观并发**：`DeletePersonCommand` 携带聚合版本；冲突映射 HTTP 409
4. **异常 → HTTP**：AlreadyExists/Conflict→409，NotFound→404，Deleted→410，校验失败→400

### 2.3 Rust 侧真实完成度（诚实审计）

| 模块 | 状态 | 证据 |
|---|---|---|
| Shared VO（`PersonId` / `PersonName` / Events） | 🟡 骨架有，语义基本对齐 | codegraph：结构体存在；缺 golden JSON 测试 |
| `Person` 聚合 | 🟡 部分实现 | `create` / `delete` / `ApplyEventHandler` 有；与 Java `@ApplyEvent` 细节、异常路径未对齐 |
| `CreatePersonCommand` / `DeletePersonCommand` | 🟡 结构有 | 依赖 `cqrs_4_rust_serde::AbstractAggregateCommand` |
| `EventStorePersonRepository` | 🔴 仅包装构造 | 未实现 `PersonRepository` 的 `add`/`read`/`update` 完整委托 |
| Command HTTP | 🔴 **Stub** | `controller.rs` 只回 `"ok"` JSON，**未调用聚合/仓储** |
| Query HTTP | 🔴 **Stub** | 固定返回 `[]` / 假对象 |
| Projection / Handler | 🔴 **Stub** | `handle` 内 `let _ = event; Ok(())` |
| Statistics View | 🔴 **Stub** | 同人列表 |
| App 启动 / DI / 配置 | 🔴 缺失 | 无 `main`、无 EventStore 连接、无 DB pool |
| 测试 | 🔴 缺失 | 0 个 `#[test]` / IT |
| Demo / Compose / CI | 🔴 缺失 | — |

**加权完成度估计（行为可用）≈ 15%~25%**（类型骨架），**端到端可用 ≈ 0%**。README「76%」应改为账本驱动后再更新徽章。

### 2.4 上游库前提

本示例 **强依赖** 兄弟仓能力是否就绪：

| 能力 | 期望来自 | 阻塞级别 |
|---|---|---|
| `AbstractAggregateRoot` / `AggregateRoot` / `DomainEvent` | `ddd-4-rust` | P0 |
| `EventStore` / `EventStoreRepository` | `ddd-4-rust-esc` | P0 |
| `Command` / `AbstractAggregateCommand` | `cqrs-4-rust` | P0 |
| `JpaView` / `JpaEventHandler` / Projector 调度 | `cqrs-4-rust` | P0（Query） |
| EventStoreDB 客户端适配 | `ddd-4-rust-esc` 或示例内适配层 | P0/P1 |

> Phase 0 必须先对 `ddd-4-rust` / `cqrs-4-rust` 做 **capability checklist**；缺口记入上游 issue，示例仓用 in-memory EventStore 降级，但账本要标注 `depends-upstream`。

---

## 三、核心设计原则

### 原则 1：行为 1:1，框架 API 不 1:1

保留 Java 的 **领域行为、HTTP 路径、JSON 字段语义、异常 HTTP 映射**；不保留 Spring `@RestController` / Quarkus `@Path` 本身。

### 原则 2：命名严格对齐（业务词不翻译）

```text
PersonId          → PersonId
PersonName        → PersonName
CreatePersonCommand → CreatePersonCommand
isValid           → is_valid
valueOf           → value_of
loadPersonIdByName → load_person_id_by_name
DuplicatePersonNameException → DuplicatePersonNameException（或 thiserror 包装同名）
```

### 原则 3：已有实现不删减（领域合并除外）

HTTP stub / 领域逻辑 **保留并迁入** `crates/`；删除的是重复的根目录 `axum/`、`actix/` 平行树与双份 shared，不是推倒业务语义。

### 原则 4：`crates/` monorepo + 单一领域真相源（对齐 sa-token-rs）

Workspace **强制**采用 sa-token-rs 风格的顶层 `crates/`（已落地）：

```text
crates/cqrs4r-example-core          ← Person / Commands / Events / Repository ports（≈ sa-token-core）
crates/cqrs4r-example-axum-command  ← axum HTTP command（≈ sa-token-axum 位）
crates/cqrs4r-example-axum-query
crates/cqrs4r-example-actix-command ← actix HTTP command（≈ sa-token-actix-web 位）
crates/cqrs4r-example-actix-query
```

禁止再在仓库根目录放置 `axum/`、`actix/` 平行树；领域逻辑只存在于 `cqrs4r-example-core`。

### 原则 5：错误用 `Result` + `thiserror`，HTTP 层统一映射

折叠 Java 多异常类到示例级 `ExampleError` enum（或直接用上游 `ddd_4_rust` 错误类型），在 axum `IntoResponse` / actix `ResponseError` 中映射状态码。

### 原则 6：账本驱动完成度

「有 `.rs` 文件」≠ `complete`。必须具备：真实实现 + 可重复测试证据，才可在 `file-map.csv` 标 `complete`（对齐 sa-token-rs 口径）。

---

## 四、命名与类型映射规则

### 4.1 基础类型

| Java | Rust | 备注 |
|---|---|---|
| `String` | `String` / `&str` | 入参倾向 `&str`，存值 `String` |
| `UUID` | `uuid::Uuid` | |
| `boolean` | `bool` | |
| `int`（version） | `i32` | 与 ddd-4-rust 对齐 |
| `Optional<T>` | `Option<T>` | |
| `List<T>` | `Vec<T>` | |
| `Instant` / `ZonedDateTime` | `chrono::DateTime<Utc>` | JSON 兼容需测 |
| JPA `@Entity` | `sqlx` row / 结构体 | 不用 Hibernate |
| `Exception` | `thiserror` enum | |

### 4.2 框架映射

| Java | Rust |
|---|---|
| Spring Boot Web | axum 0.8 |
| Quarkus RESTEasy / JAX-RS | actix-web 4 |
| Spring `@Component` / `@Bean` | `main` 里显式构造 + `Arc` / `State` |
| CDI `@Produces` | 工厂函数 |
| Bean Validation | 构造期校验 / `validator` crate（可选） |
| JPA / Hibernate | `sqlx`（MariaDB/MySQL） |
| EventStore gRPC（esc-esgrpc） | `ddd-4-rust-esc` + EventStoreDB 客户端（或 in-memory） |
| `@Scheduled` / CDI 异步观察者 | `tokio` interval / `tokio-cron-scheduler` |
| Jackson | `serde` + `serde_json` |
| SLF4J | `tracing` |

### 4.3 包路径 → 模块路径

```text
org.fuin.cqrs4j.example.spring.shared.PersonId
  → crates/cqrs4r-example-core/src/person_id.rs

org.fuin.cqrs4j.example.spring.command.domain.Person
  → crates/cqrs4r-example-core/src/domain/person.rs

org.fuin.cqrs4j.example.spring.command.controller.PersonController
  → crates/cqrs4r-example-axum-command/src/controller.rs

org.fuin.cqrs4j.example.spring.query.views.personlist.PersonListView
  → crates/cqrs4r-example-axum-query/src/views/person_list.rs
```

---

## 五、Workspace 总体结构

### 5.1 目标结构（`crates/` monorepo，对齐 sa-token-rs）

> **已落地（2026-07-23）**：根目录不再有 `axum/`、`actix/`；全部成员在 `crates/`。

```text
ddd-cqrs-4-rust-example/
├── Cargo.toml                      # workspace + [workspace.dependencies]
├── docker-compose.yml              # EventStoreDB + MariaDB（待补）
├── demo/                           # curl 脚本（待补）
├── docs/
│   ├── IMPLEMENTATION_PLAN.md
│   ├── ARCHITECTURE.md
│   ├── compatibility.md
│   ├── GUIDE.md
│   └── migration/
├── crates/
│   ├── cqrs4r-example-core/            # 领域真相源（VO/事件/聚合/命令/仓储端口）
│   ├── cqrs4r-example-axum-command/    # [[bin]] 待加 :8080
│   ├── cqrs4r-example-axum-query/      # [[bin]] 待加 :8081
│   ├── cqrs4r-example-actix-command/
│   └── cqrs4r-example-actix-query/
└── .github/workflows/ci.yml            # 待补
```

与 sa-token-rs 对照：

| sa-token-rs | 本示例 |
|---|---|
| `crates/sa-token-core` | `crates/cqrs4r-example-core` |
| `crates/sa-token-axum` | `crates/cqrs4r-example-axum-*` |
| `crates/sa-token-actix-web` | `crates/cqrs4r-example-actix-*` |
| `crates/sa-token-demo/*` | 根目录 `demo/`（脚本）+ 后续可选 demo crate |
| `[workspace.dependencies]` path 内联 | **已对齐** |

### 5.2 Crate 依赖方向（禁止环）

```mermaid
flowchart TB
  Demo["demo scripts"]
  AxumCmd["cqrs4r-example-axum-command"]
  AxumQry["cqrs4r-example-axum-query"]
  ActixCmd["cqrs4r-example-actix-command"]
  ActixQry["cqrs4r-example-actix-query"]
  Core["cqrs4r-example-core"]
  Ddd["ddd-4-rust-*"]
  Cqrs["cqrs-4-rust-*"]

  Demo --> AxumCmd
  Demo --> AxumQry
  AxumCmd --> Core
  AxumQry --> Core
  ActixCmd --> Core
  ActixQry --> Core
  Core --> Ddd
  Core --> Cqrs
```

约束：

- `cqrs4r-example-core` **不得**依赖 axum / actix-web
- HTTP 适配 crate 只依赖 core + 各自 Web 框架
- axum-command ↔ axum-query、actix-command ↔ actix-query **不得**相互依赖（CQRS 边界）
- 根 `Cargo.toml` 用 `[workspace.dependencies]` 统一 path/version（同 sa-token-rs）

### 5.3 端口约定（对齐 Java）

| 服务 | 端口 | 说明 |
|---|---:|---|
| Command | 8080 | 与 Java command 一致（Java query 也常 8080 分进程） |
| Query | 8081 | Rust 分端口便于同机双进程；文档写清 |
| EventStoreDB | 2113 | docker-compose |
| MariaDB | 3306 | querydb / mary / abc（对齐 Java compose） |

> 若坚持与 Java「query 也是 8080」完全一致，则必须分容器/分主机；本计划默认 **8080+8081**，在 compatibility 中注明差异。

---

## 六、运行时架构与数据流

### 6.1 总览（对齐 Java 心智图）

```text
┌────────────┐   POST /persons/create    ┌─────────────────┐
│   Client   │ ─────────────────────────►│  Command (axum) │
│  demo/*.sh │   DELETE /persons/{id}    │  Person aggre.  │
└────────────┘                           │  EventStoreRepo │
                                         └────────┬────────┘
                                                  │ append events
                                                  ▼
                                         ┌─────────────────┐
                                         │  EventStoreDB   │
                                         │  PERSON-{uuid}  │
                                         └────────┬────────┘
                                                  │ projection pull
                                                  ▼
┌────────────┐   GET /persons            ┌─────────────────┐
│   Client   │ ◄─────────────────────────│  Query (axum)   │
└────────────┘   GET /statistics         │  PersonListView │
                                         │  StatisticView  │
                                         │  MariaDB        │
                                         └─────────────────┘
```

### 6.2 Create Person 时序

```text
HTTP JSON CreatePersonCommand
  → validate (PersonName max 100, non-empty, UUID path)
  → unique_name_check (query DB or dedicated port；初期可 Option::None 对齐 Java TODO)
  → Person::create(id, name, check)?
  → repo.add(person)  // 持久化未提交事件
  → SimpleResult::ok  // {"type":"OK", ...} 对齐 cqrs4j SimpleResult
```

### 6.3 Delete Person 时序

```text
HTTP JSON DeletePersonCommand (+ path personId)
  → validate version
  → repo.read(id, expected_version)?
  → person.delete()?   // 已删除 → AggregateDeletedException → 410
  → repo.update(person)
  → SimpleResult::ok
```

### 6.4 Projection 循环

```text
tokio::interval(1s)  // 对齐 Java PersonListView cron */1 * * * * *
  → 确保 projection 存在
  → 从 checkpoint 读下一批事件
  → dispatch PersonCreated / PersonDeleted
  → UPSERT/DELETE person_list；更新 statistic 计数
  → 持久化 checkpoint
```

---

## 七、核心类型 / Trait 签名

### 7.1 Shared

```rust
/// Java: PersonId extends AggregateRootUuid, TYPE = "PERSON"
pub struct PersonId(/* Uuid */);
impl PersonId {
    pub const TYPE: &'static str = "PERSON";
    pub fn new() -> Self;
    pub fn value_of(value: &str) -> Option<Self>;
    pub fn is_valid(value: Option<&str>) -> bool;
    pub fn as_string(&self) -> String;
}

/// Java: PersonName extends AbstractStringValueObject, MAX_LENGTH = 100
pub struct PersonName(String);
impl PersonName {
    pub const MAX_LENGTH: usize = 100;
    pub fn new(value: impl Into<String>) -> Result<Self, ConstraintViolation>;
    pub fn is_valid(value: Option<&str>) -> bool;
    pub fn as_str(&self) -> &str;
}

pub struct PersonCreatedEvent { /* id, name, version, event meta */ }
pub struct PersonDeletedEvent { /* id, name?, version, event meta */ }

pub struct Config {
    pub event_store_protocol: String,
    pub event_store_host: String,
    pub event_store_http_port: u16,
    pub event_store_user: String,
    pub event_store_password: String,
}
```

### 7.2 Command Domain

```rust
pub trait PersonRepository: Send + Sync {
    async fn add(&self, person: &mut Person) -> Result<(), RepoError>;
    async fn read(&self, id: &PersonId, version: i32) -> Result<Person, RepoError>;
    async fn update(&self, person: &mut Person) -> Result<(), RepoError>;
    // 注意：业务删除不暴露 purge；若上游有 delete，仅内部维护用
}

pub struct Person { /* version, id, name, deleted, uncommitted */ }
impl Person {
    pub fn create(
        id: PersonId,
        name: PersonName,
        unique_name_check: impl Fn(&PersonName) -> Option<PersonId>,
    ) -> Result<Self, DuplicatePersonNameException>;

    pub fn delete(&mut self) -> Result<(), AggregateDeletedException>;
}

pub struct CreatePersonCommand { /* AbstractAggregateCommand + name */ }
pub struct DeletePersonCommand { /* AbstractAggregateCommand + version */ }
```

### 7.3 Query Views

```rust
pub struct PersonListEntry { pub id: String, pub name: String }
pub struct PersonDto { pub id: String, pub name: String }

pub struct PersonCreatedEventHandler { /* sqlx pool */ }
pub struct PersonDeletedEventHandler { /* sqlx pool */ }
pub struct PersonListView { /* handlers + projector position */ }
pub struct StatisticView { /* type → count */ }
```

### 7.4 HTTP 错误映射

| Java 异常 | HTTP | Rust |
|---|---:|---|
| `ConstraintViolationException` | 400 | `ExampleError::Validation` |
| `AggregateNotFoundException` | 404 | `ExampleError::AggregateNotFound` |
| `AggregateVersionNotFoundException` | 404 | `ExampleError::AggregateVersionNotFound` |
| `AggregateAlreadyExistsException` | 409 | `ExampleError::AggregateAlreadyExists` |
| `AggregateVersionConflictException` | 409 | `ExampleError::VersionConflict` |
| `AggregateDeletedException` | 410 | `ExampleError::AggregateDeleted` |
| `DuplicatePersonNameException` | 409/400（与 Java 实际一致） | `ExampleError::DuplicatePersonName` |
| `CommandExecutionFailedException` | 500 | `ExampleError::CommandFailed` |

响应体对齐 `SimpleResult.error(shortId, message)`。

---

## 八、关键技术决策汇总

| # | 决策 | 选择 | 理由 |
|---|---|---|---|
| D1 | 主 Web 栈 | **axum 0.8** | 对齐 Spring 主路径；生态与 tokio 一致 |
| D2 | 次 Web 栈 | actix-web 4 | 对齐 Quarkus 位；领域共享 |
| D3 | 事件存储 Phase 1 | **In-memory EventStore**（可切换） | 降低联调门槛；契约测试不依赖 Docker |
| D4 | 事件存储 Phase 2 | EventStoreDB 24.x via compose | 对齐 Java demo |
| D5 | 读模型 DB | **sqlx + MariaDB**；IT 可用 SQLite | 对齐 Java JPA 表语义 |
| D6 | 异步边界 | command/query handler 全 async | idiomatic Rust；领域纯逻辑可 sync |
| D7 | 序列化 | serde；JSON 字段名与 Java demo 对齐（`event-id` kebab 等） | 见附录 B |
| D8 | 日志 | tracing + tracing-subscriber | 替代 SLF4J |
| D9 | 配置 | 环境变量 + `Config` 默认值（对齐 Java） | `EVENT_STORE_*` |
| D10 | 双栈代码 | **`crates/` + `cqrs4r-example-core`（已落地）** | 对齐 sa-token-rs；消灭双份领域 |
| D11 | Quarkus 移植优先级 | P1，不阻塞 axum E2E | Java Quarkus 本身 broken |
| D12 | 唯一性检查 | Phase 1 接 query DB；可先 `None` 但保留 port | Java Controller 内仍是 TODO |
| D13 | Edition / MSRV | Edition 2021 → 择机升 2024；MSRV 跟 ddd-4-rust | 与上游一致 |
| D14 | 完成度口径 | 账本 + 测试证据 | 禁止再用估计百分比徽章糊弄 |

---

## 九、分阶段实施计划

### 阶段 A：账本与工程基线（Phase 0）

**目标**：可度量、可编译、文档就位。

- [ ] 锁定 Java 基线 commit（写入 `file-map.csv` 的 `source_commit`）
- [ ] 生成完整 `java-tree-full.md` / `rust-tree-full.md`
- [ ] 生成 `file-map.csv`（Spring 全量 + Quarkus 标记 `optional`）
- [ ] 修正 README：去掉错误 `/orders` 示例；徽章改为账本百分比
- [ ] 上游 `ddd-4-rust` / `cqrs-4-rust` capability checklist
- [ ] `cargo check --workspace` 全绿（允许 feature 门控未接线部分）
- [ ] 增加 `docs/*`（本文 + ARCHITECTURE + compatibility + MIGRATION_STATUS）

**退出标准**：账本双向唯一；workspace 可 check；文档描述与 codegraph 一致。

### 阶段 B：Shared + Domain 行为对齐（Phase 1）

**目标**：不依赖 HTTP，领域与事件可单测。

- [ ] `PersonId` / `PersonName`：`is_valid` / `value_of` / `MAX_LENGTH` 对齐 + golden 测试
- [ ] `PersonCreatedEvent` / `PersonDeletedEvent`：serde 与 Java JSON 样本互操作（附录 B）
- [ ] `Person::create` / `delete` / `load_from_history` / 版本号语义对齐 Java `PersonTest`
- [ ] `DuplicatePersonNameException` 携带 `other_id` + `name`（当前 Rust 仅 String，需补齐）
- [ ] `CreatePersonCommand` / `DeletePersonCommand` 字段与 Java 一致
- [ ] 提取或固化 `PersonRepository` trait；`EventStorePersonRepository` 完整委托
- [ ] In-memory EventStore 集成测试：create → append → rehydrate → delete → events

**退出标准**：领域单测覆盖 Java `PersonTest` / `*CommandTest` / `*EventTest` / `PersonIdTest` / `PersonNameTest` 等价场景。

### 阶段 C：Axum Command 可运行（Phase 2）

**目标**：Command 服务真实写事件。

- [ ] `[[bin]] axum-example-command` + 组装 `Config` / EventStore / Repository
- [ ] `PersonController` 去掉 stub：校验 → 聚合 → `repo.add` / `repo.update`
- [ ] `IntoResponse` 异常映射表落地
- [ ] `SimpleResult` OK/ERROR JSON 对齐
- [ ] 集成测试（testcontainers 或 in-memory）：POST create / DELETE

**退出标准**：对 in-memory ES，`curl` create 后流中可见 `PersonCreatedEvent`。

### 阶段 D：Axum Query + Projection（Phase 3）

**目标**：读模型追上写模型。

- [ ] MariaDB schema：`SPRING_PERSON_LIST`（或 `person_list`）+ statistic + projection_position
- [ ] `PersonCreatedEventHandler` / `PersonDeletedEventHandler` 真实 SQL
- [ ] Projector 循环 + 并发锁（对齐 Java `Semaphore`）
- [ ] `PersonListController` / `QryStatisticController` 真实查询
- [ ] `docker-compose.yml`（EventStore + MariaDB）
- [ ] E2E：create-persons.sh → GET /persons 三人；delete → 列表减少 + statistics

**退出标准**：Java demo 脚本（字段对齐后）在 Rust axum 上复现 README 验证步骤。

### 阶段 E：Actix 同构 + Demo/CI（Phase 4）

**目标**：双栈可演示；质量门禁。

- [x] actix command/query 依赖 `cqrs4r-example-core`，仅换 HTTP（结构已落地；行为仍 stub）
- [ ] `demo/` 脚本与 JSON 迁入并文档化
- [ ] GitHub Actions：fmt / clippy `-D warnings` / test /（可选）compose E2E
- [ ] 更新 `MIGRATION_STATUS.md`；Spring 映射项达 `complete`
- [ ] Quarkus 对应项：能跑则标 complete，否则 `deferred` 并说明 Java 源 broken

**退出标准**：`cargo test --workspace` 双轮通过；axum E2E 文档步骤可复制执行。

### 阶段 F：收口与可选增强（Phase 5）

- [ ] EventStoreDB 真实适配（替换 in-memory 为默认 docker 路径）
- [ ] 姓名唯一性真正查询读侧（补完 Java TODO）
- [ ] Architecture 测试（对齐 Java `ArchitectureTest` 包依赖规则）
- [ ] OpenAPI / 可观测性（tracing spans）
- [ ] 严格迁移审计：`file-map` 无 `in_progress`（Quarkus deferred 除外）

---

## 十、依赖清单

### 10.1 Workspace 依赖（建议 `[workspace.dependencies]`）

| Crate | 用途 |
|---|---|
| `ddd-4-rust-core` / `serde` / `esc` | 领域与事件存储 |
| `cqrs-4-rust-core` / `serde` | Command / View |
| `axum` `0.8` | HTTP |
| `actix-web` `4` | HTTP（次） |
| `tokio` | 运行时 |
| `serde` / `serde_json` | JSON |
| `chrono` / `uuid` | 时间与 ID |
| `thiserror` / `anyhow` | 错误 |
| `tracing` / `tracing-subscriber` | 日志 |
| `sqlx`（mysql / runtime-tokio / macros） | 读模型 |
| `async-trait` | 对象安全 async trait（若尚需） |
| `tower` / `tower-http` | 中间件（trace、cors） |
| `tokio-cron-scheduler` 或自研 interval | 投影调度 |

### 10.2 开发 / 测试

| Crate | 用途 |
|---|---|
| `tokio::test` | async 单测 |
| `wiremock` / 自建 | HTTP 契约（可选） |
| `testcontainers` | EventStore / MariaDB IT（可选） |
| `pretty_assertions` | 断言可读性 |
| `insta` | JSON golden snapshots |

---

## 十一、测试与验收体系

### 11.1 测试金字塔

| 层 | 内容 | 对齐 Java |
|---|---|---|
| Unit | VO / Aggregate / Command serde | `Person*Test` |
| Component | In-memory ES repository | —（Rust 增强） |
| API IT | axum Router + in-memory | `PersonControllerIT` |
| E2E | compose + demo scripts | README 手工步骤自动化 |

### 11.2 验收命令（对齐 sa-token-rs 风格）

```bash
cargo fmt --all --check
cargo check --workspace --all-targets --all-features --locked
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test  --workspace --all-targets --all-features --locked
cargo test  --workspace --all-targets --all-features --locked   # 双轮
cargo doc   --workspace --all-features --no-deps

# E2E（Phase 3+）
docker compose up -d
cargo run -p cqrs4r-axum-example-query &
cargo run -p cqrs4r-axum-example-command &
./demo/create-persons.sh
curl -s http://localhost:8081/persons | jq .
```

### 11.3 完成状态机（账本）

| status | 含义 |
|---|---|
| `planned` | 仅有映射，无可靠实现 |
| `stub` | 有文件但行为为空/固定返回 |
| `in_progress` | 部分行为，缺测试证据 |
| `complete` | 行为对齐 + 测试证据 |
| `deferred` | 明确推迟（如 Quarkus/Java broken） |
| `depends-upstream` | 阻塞于 ddd-4-rust / cqrs-4-rust |

---

## 十二、迁移文档体系

| 文档 | 职责 |
|---|---|
| `docs/IMPLEMENTATION_PLAN.md` | 总计划（本文） |
| `docs/ARCHITECTURE.md` | 分层、数据流、crate 图 |
| `docs/compatibility.md` | Java↔Rust 差异与兼容矩阵 |
| `docs/GUIDE.md` | 使用者快速开始 |
| `docs/migration/MIGRATION_STATUS.md` | Phase 进度看板 |
| `docs/migration/file-map.csv` | 文件级账本 |
| `docs/migration/object-method-matrix.md` | 对象/方法对齐 |
| `docs/migration/java-tree-full.md` | Java 树快照 |
| `docs/migration/rust-tree-full.md` | Rust 树快照 |

维护规则（学 sa-token-rs）：

1. 每完成一个映射行，更新 `status` + `test_evidence`
2. 禁止在无账本依据时更新 README 百分比徽章
3. codegraph sync 后若结构变化，先改树文档再改代码预期

---

## 十三、风险与缓解

| 风险 | 影响 | 缓解 |
|---|---|---|
| 上游 `ddd-4-rust-esc` API 未稳 | 仓储无法接线 | Phase 1 用 in-memory；账本标 `depends-upstream` |
| JSON 时间/字段 kebab-case 与 serde 默认不一致 | demo 脚本失败 | 附录 B golden + `#[serde(rename)]` |
| axum/actix 双份领域漂移 | 双倍缺陷 | **已用 `cqrs4r-example-core` 消除** |
| EventStoreDB 镜像/ARM 兼容 | Mac 联调失败 | 提供 in-memory 默认；compose 作可选 profile |
| 高估完成度 | 计划失真 | 本审计已纠偏；徽章改账本驱动 |
| Java Quarkus broken | actix 无对照 | actix 以 axum 行为为准，不以 broken Java 为金样 |
| 唯一性检查 Java 也是 TODO | 行为歧义 | 文档标明；Phase 5 补真查询 |

---

## 十四、Java ↔ Rust 完整文件对应关系

### 14.1 Spring Boot → crates（P0 必迁）

| Java（spring-boot/…） | Rust（crates/…） | 当前 | 目标 Phase |
|---|---|---|---|
| `shared/.../PersonId.java` | `cqrs4r-example-core/src/person_id.rs` | in_progress | B |
| `shared/.../PersonName.java` | `cqrs4r-example-core/src/person_name.rs` | in_progress | B |
| `shared/.../PersonCreatedEvent.java` | `cqrs4r-example-core/src/person_created_event.rs` | in_progress | B |
| `shared/.../PersonDeletedEvent.java` | `cqrs4r-example-core/src/person_deleted_event.rs` | in_progress | B |
| `shared/.../Config.java` | `cqrs4r-example-core/src/config.rs` | stub | C |
| `shared/.../SharedConfig.java` | axum-*/`main` 组装 | planned | C |
| `shared/.../SharedJacksonModule.java` | core serde renames | planned | B |
| `shared/.../GlobalExceptionHandler.java` | axum-command `IntoResponse` | planned | C |
| `command/.../Person.java` | `core/src/domain/person.rs` | in_progress | B |
| `command/.../PersonRepository.java` | `core/src/domain/person_repository.rs` | stub | B |
| `command/.../EventStorePersonRepository.java` | `core/src/domain/event_store_person_repository.rs` | stub | B |
| `command/.../CreatePersonCommand.java` | `core/src/domain/create_person_command.rs` | in_progress | B |
| `command/.../DeletePersonCommand.java` | `core/src/domain/delete_person_command.rs` | in_progress | B |
| `command/.../DuplicatePersonNameException.java` | `core/src/domain/duplicate_person_name_exception.rs` | in_progress | B |
| `command/.../PersonController.java` | `cqrs4r-example-axum-command/src/controller.rs` | **stub** | C |
| `command/.../CmdApplication.java` | `cqrs4r-example-axum-command/src/main.rs` | planned | C |
| `query/.../PersonList*` / handlers | `cqrs4r-example-axum-query/src/views/person_list.rs` | stub | D |
| `query/.../PersonListController.java` | `cqrs4r-example-axum-query/src/controller.rs` | **stub** | D |
| `query/.../Statistic*` | `cqrs4r-example-axum-query/src/views/statistics.rs` | stub | D |
| `query/.../QryApplication.java` | `cqrs4r-example-axum-query/src/main.rs` | planned | D |
| `demo/*` | `demo/*` | planned | D |
| `docker-compose.yml` | `docker-compose.yml` | planned | D |
| `*Test.java` / `*IT.java` | `core` / `*-command` / `*-query` tests | planned | B–D |

### 14.2 Quarkus → Actix crates（P1）

HTTP 落在 `crates/cqrs4r-example-actix-*`，**领域一律依赖 core**（不再镜像 shared）。Java Quarkus 若仍 broken，账本标 `deferred`，行为以 axum 金样回归。

### 14.3 统计口径（建议写入 file-map）

```text
Spring 必迁业务文件（main，排除 package-info）：29
Spring 测试文件：10
Quarkus 对应：约 40+（可选/deferred）
Rust crates（2026-07-23）：5 members / ~30 .rs
Rust 需新增：main.rs ×4、error 映射、schema SQL、demo、compose、tests…
```
---

## 十五、Phase 0 立即执行清单

按优先级顺序执行（批准后）：

1. **冻结基线**：记录 Java git commit SHA 到 `docs/migration/file-map.csv` 头注释
2. ~~**`crates/` monorepo**~~：✅ 已对齐 sa-token-rs（core + axum/actix adapters）
3. **生成/刷新账本**：`file-map.csv` 路径改为 `crates/...`
4. **修正 README**：Person API curl；进度徽章改为「见 MIGRATION_STATUS」
5. **上游 checklist**：确认 `EventStoreRepository::{add,read,update}`、`AbstractAggregateCommand` serde、View 调度 API
6. **workspace 可运行骨架**：为 axum command/query 增加最小 `main.rs`
7. **CI 雏形**：fmt + check + clippy
8. **领域测试先行**：移植 `PersonNameTest` / `PersonIdTest` 等价用例（落在 core）

---

## 附录 A：与 Java 示例的关键差异速查

| 点 | Java | Rust |
|---|---|---|
| 主框架 | Spring Boot | axum |
| 次框架 | Quarkus（broken） | actix-web |
| DI | 容器注入 | 显式 `Arc` + `State` |
| 读模型 | JPA | sqlx |
| 校验 | Bean Validation | 构造函数 / `Result` |
| 删除语义 | 事件软删 | **必须相同** |
| Query 端口 | 常与 command 同 8080（分进程） | 默认 8081（同机） |
| 事件存储客户端 | esc-esgrpc + KurrentDB | in-memory → ESDB |
| AOP/反射 | `@ApplyEvent` 方法 | `ApplyEventHandler` match / downcast |

---

## 附录 B：HTTP / JSON 契约黄金样本

### B.1 Create（来自 Java `demo/create-peter-parker-command.json`）

```json
{
  "event-id": "109a77b2-1de2-46fc-aee1-97fa7740a552",
  "event-timestamp": "2019-11-17T10:27:13.183+01:00[Europe/Berlin]",
  "entity-id-path": "PERSON 84565d62-115e-4502-b7c9-38ad69c64b05",
  "name": "Peter Parker"
}
```

- `POST /persons/create`
- Content-Type: `application/json`
- 成功：`SimpleResult` OK

### B.2 Query 列表（README 期望）

```json
[
  { "id": "568df38c-fdc3-4f60-81aa-d3cce9ebfd7b", "name": "Mary Jane Watson" },
  { "id": "84565d62-115e-4502-b7c9-38ad69c64b05", "name": "Peter Parker" },
  { "id": "954177c4-aeb7-4d1e-b6d7-3e02fe9432cb", "name": "Harry Osborn" }
]
```

### B.3 Statistics

```json
[ { "type": "person", "count": 3 } ]
```

> Rust serde 必须对 `event-id`、`entity-id-path`、`event-timestamp` 做 rename；时间戳带 zone 的字符串需专用解析或放宽兼容策略（在 compatibility.md 记录）。

---

## 附录 C：参考项目与上游库

| 资源 | 路径 / URL | 用途 |
|---|---|---|
| Java 源示例 | `ddd-cqrs-4-java-example` | 行为金样 |
| Rust 目标示例 | `ddd-cqrs-4-rust-example` | 本仓 |
| ddd-4-rust | `../ddd-4-rust` | 领域原语 |
| cqrs-4-rust | `../cqrs-4-rust` | CQRS 原语 |
| sa-token-rs docs | `workspace-github/sa-token-rs/docs` | 账本/阶段/验收模板 |
| hitool-rs IMPLEMENTATION_PLAN | `workspace-github/hitool-rs/docs/IMPLEMENTATION_PLAN.md` | 命名对齐/决策表模板 |
| 原作者仓库 | https://github.com/fuinorg/ddd-cqrs-4-java-example | 上游说明与图 |

---

**下一步**：批准本计划后，从 [十五、Phase 0 立即执行清单](#十五phase-0-立即执行清单) 第 1 项开始执行，并同步更新 `docs/migration/MIGRATION_STATUS.md`。
