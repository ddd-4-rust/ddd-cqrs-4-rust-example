# Java ↔ Rust 对象 / 方法矩阵（Person 示例）

> 只覆盖 **Spring Boot → axum** 主路径。actix 同构复用。
> 状态：`planned` | `stub` | `in_progress` | `complete` | `deferred`

---

## PersonId

| Java | Rust | 状态 |
|---|---|---|
| `TYPE = "PERSON"` | `PersonId::TYPE` / `ENTITY_TYPE` | in_progress |
| `PersonId(UUID)` | `PersonId::from_uuid` / `new` | in_progress |
| `isValid(String)` | `is_valid` | in_progress |
| `valueOf(String)` | `value_of` | in_progress |
| `asBaseType()` / `asString()` | `as_uuid` / `as_string` | in_progress |

## PersonName

| Java | Rust | 状态 |
|---|---|---|
| `MAX_LENGTH = 100` | `MAX_LENGTH` | in_progress |
| `PersonName(String)` | `new` → 应返回 `Result`（现为 assert） | in_progress |
| `isValid(String)` | `is_valid` | planned |
| `requireArgValid` | `require_arg_valid` / `new` 内校验 | planned |
| `asBaseType()` | `as_str` | in_progress |

## Person 聚合

| Java | Rust | 状态 |
|---|---|---|
| `Person(id, name, service)` | `Person::create(id, name, check)` | in_progress |
| `delete()` 抛已删除 | `delete()` 现为静默 return | **需对齐** |
| `@ApplyEvent PersonCreated` | `ApplyEventHandler` match | in_progress |
| `@ApplyEvent PersonDeleted` | 同上 | in_progress |
| `getId` / `getType` | `id` / `entity_type` | in_progress |
| `CreatePersonService.loadPersonIdByName` | `Fn(&PersonName) -> Option<PersonId>` | in_progress |

## Commands

| Java | Rust | 状态 |
|---|---|---|
| `CreatePersonCommand` + `name` | `CreatePersonCommand` | in_progress |
| `DeletePersonCommand` + version | `DeletePersonCommand` | in_progress |
| `AbstractAggregateCommand` 字段 | `cqrs_4_rust_serde::AbstractAggregateCommand` | depends-upstream |

## Repository

| Java | Rust | 状态 |
|---|---|---|
| `PersonRepository` extends `Repository` | `PersonRepository` trait | stub |
| `EventStorePersonRepository` | 同名 struct | stub（仅 `new`） |
| `add` / `read` / `update` | async 方法 | planned |
| 业务禁用 `delete` purge | 文档 + API 不暴露 | planned |

## HTTP Command

| Java | Rust | 状态 |
|---|---|---|
| `POST /persons/create` | axum route | stub |
| `DELETE /persons/{personId}` | axum route | stub |
| Bean Validation | 构造校验 | planned |
| `SimpleResult.ok()` | JSON ok | stub（假成功） |

## Query / Projection

| Java | Rust | 状态 |
|---|---|---|
| `PersonListEntry` | struct | stub |
| `PersonCreatedEventHandler` | handler | stub |
| `PersonDeletedEventHandler` | handler | stub |
| `PersonListView` + cron | `PersonListView` + interval | stub |
| `GET /persons` | controller | stub |
| `GET /persons/{id}` | controller | stub |
| `StatisticView` / `GET /statistics` | statistics + controller | stub |

## 异常 → HTTP

| Java | HTTP | Rust | 状态 |
|---|---:|---|---|
| ConstraintViolation | 400 | `ExampleError::Validation` | planned |
| AggregateNotFound | 404 | … | planned |
| AggregateAlreadyExists / VersionConflict | 409 | … | planned |
| AggregateDeleted | 410 | … | planned |
| DuplicatePersonName | 409/400 | 需补 `other_id` | in_progress |
