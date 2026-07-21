# ddd-cqrs-4-rust-example

> **DDD / CQRS / 事件溯源的端到端 Rust 示例**
> [`fuinorg/ddd-cqrs-4-java-example`](https://github.com/fuinorg/ddd-cqrs-4-java-example) 的 idiomatic Rust 翻译版。
>
> [English](README.md) | [简体中文](README.zh-CN.md)

[![License](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-2021-orange?logo=rust)](https://www.rust-lang.org)
[![Edition](https://img.shields.io/badge/Edition-2021-orange)](https://doc.rust-lang.org/edition-guide/)
[![Workspace Resolver](https://img.shields.io/badge/Resolver-v2-blueviolet)](https://doc.rust-lang.org/cargo/reference/resolver.html)
[![Workspace Version](https://img.shields.io/badge/version-0.5.0-blue)](https://github.com/ddd-4-rust/ddd-cqrs-4-rust-example)
[![Org](https://img.shields.io/badge/Org-ddd--4--rust-6366f1)](https://github.com/ddd-4-rust)
[![Java Source](https://img.shields.io/badge/移植自-fuinorg/ddd--cqrs--4--java--example-green?logo=github)](https://github.com/fuinorg/ddd-cqrs-4-java-example)
[![Progress](https://img.shields.io/badge/迁移进度-76%25-yellow)](https://github.com/ddd-4-rust/ddd-cqrs-4-rust-example)

---

## 🙏 致谢 — Java 源项目

本项目是以下项目的**一比一 Rust 翻译**：

> **[`fuinorg/ddd-cqrs-4-java-example`](https://github.com/fuinorg/ddd-cqrs-4-java-example)**
> 原作者：[Michael Schnell / fuinorg](https://github.com/fuinorg)
> *"Example Java DDD/CQRS/Event Sourcing microservices with Quarkus, Spring Boot and EventStore"*
>
> 📜 原 Java 源码许可证：**Apache 2.0**

原示例展示了如何**不使用框架**来实现 DDD、CQRS 和事件溯源 —— 仅用小型库加上标准 Web 应用栈。本 Rust 移植版用 idiomatic async、axum/actix-web 和 [`ddd-4-rust`](../ddd-4-rust) + [`cqrs-4-rust`](../cqrs-4-rust) 原语把同一套架构带入 Rust 生态。

| | Java（源） | Rust（本移植版） |
|---|---|---|
| **仓库** | [fuinorg/ddd-cqrs-4-java-example](https://github.com/fuinorg/ddd-cqrs-4-java-example) | [ddd-4-rust/ddd-cqrs-4-rust-example](https://github.com/ddd-4-rust/ddd-cqrs-4-rust-example) |
| **所有者** | [fuinorg](https://github.com/fuinorg) | [ddd-4-rust 组织](https://github.com/ddd-4-rust) |
| **维护者** | Michael Schnell | hiwepy |
| **技术栈** | Quarkus / Spring Boot + EventStore | axum / actix-web + 进程内 EventStore |
| **许可证** | Apache 2.0 | Apache 2.0 |
| **许可证一致性** | ✅ 完全一致（均为 Apache 2.0） | |

---

## 🎯 项目定位

这是一个**可运行的演示项目**，展示如何仅用以下工具构建小型 DDD/CQRS/ES 应用：

- [`ddd-4-rust`](../ddd-4-rust) — 聚合根、领域事件、Repository
- [`cqrs-4-rust`](../cqrs-4-rust) — command/query 分发、投影
- `axum` / `actix-web` — HTTP 传输（任选其一）
- 进程内事件存储 —— 无需外部 broker

**无框架。** 仅用小型库加上标准 Web 应用 crate —— 精确镜像原 Java 示例的哲学。

---

## 🧱 Workspace 结构

```text
ddd-cqrs-4-rust-example/        ← Cargo Workspace (resolver = 2)
├── actix/
│   ├── shared/                 ← Actix 共享类型 / 错误
│   ├── command/                ← Command 端微服务（端口 8080）
│   └── query/                  ← Query 端微服务（端口 8081）
├── axum/
│   ├── shared/                 ← Axum 共享类型 / 错误
│   ├── command/                ← Command 端微服务
│   └── query/                  ← Query 端微服务
└── demo/                       ← 单体 demo（command+query 合在一起）
```

### Crate 一览

| Crate | 版本 | 职责 |
|---|---|---|
| `cqrs4r-actix-example-shared` | 0.5.0 | Actix 共享类型 |
| `cqrs4r-actix-example-command` | 0.5.0 | Actix command 端服务 |
| `cqrs4r-actix-example-query` | 0.5.0 | Actix query 端服务 |
| `cqrs4r-axum-example-shared` | 0.5.0 | Axum 共享类型 |
| `cqrs4r-axum-example-command` | 0.5.0 | Axum command 端服务 |
| `cqrs4r-axum-example-query` | 0.5.0 | Axum query 端服务 |

---

## 🚀 快速开始

### 用 axum 运行（推荐）

```bash
# 1. 克隆 workspace
git clone https://github.com/ddd-4-rust/ddd-cqrs-4-rust-example.git
cd ddd-cqrs-4-rust-example

# 2. 启动 command 端服务
cargo run --bin axum-example-command

# 3. 在另一个终端启动 query 端服务
cargo run --bin axum-example-query

# 4. 下单
curl -X POST http://localhost:8080/orders \
  -H 'Content-Type: application/json' \
  -d '{"id": "order-1", "total": "42.50"}'

# 5. 查询订单
curl http://localhost:8081/orders/order-1
```

### 用 actix-web 运行

```bash
cargo run --bin actix-example-command
cargo run --bin actix-example-query
```

### 构建与测试

```bash
cargo build --workspace
cargo test  --workspace
cargo doc   --workspace --no-deps --open
```

---

## 🏗️ 架构概览

```text
┌─────────────────────┐         ┌─────────────────────┐
│  Command 端微服务     │         │  Query 端微服务       │
│      (axum/actix)   │         │     (axum/actix)     │
│                     │         │                     │
│  HTTP POST /orders  │         │  HTTP GET /orders/…  │
│        ↓            │         │        ↑            │
│  PlaceOrder (Cmd)   │  events │  OrderView (Proj)   │
│        ↓            │ ──────► │        ↑            │
│  OrderAggregate     │         │  EventHandler       │
│        ↓            │         │                     │
│  OrderEvent::Created│         │  进程内              │
└─────────────────────┘         │  Event Store        │
                                └─────────────────────┘
```

两个服务**仅共享事件 schema** —— 不共享数据库或运行时，精确镜像原 Java 微服务示例。

---

## 🆚 与 Java 版本的差异

| 维度 | Java (fuinorg/ddd-cqrs-4-java-example) | Rust (本移植版) |
|---|---|---|
| 构建 | Maven | Cargo workspace |
| 框架 | Quarkus / Spring Boot | axum / actix-web |
| 事件存储 | 外部 EventStore | 进程内 `Vec<EventEnvelope>`（可扩展） |
| ID 生成 | UUID | UUID v4 via `uuid` crate |
| JSON | Jackson | Serde + `serde_json` |
| 异步 | `CompletableFuture` | `async-trait` + tokio |
| 数据库 | PostgreSQL via Hibernate | 示例中为内存版；Repository 可插拔 |

---

## 📚 相关项目

- 🏛️ **[ddd-4-rust](https://github.com/ddd-4-rust/ddd-4-rust)** — DDD 原语
- ⚡ **[cqrs-4-rust](https://github.com/ddd-4-rust/cqrs-4-rust)** — CQRS 原语
- 🏛️ **[ddd-4-rust 组织](https://github.com/ddd-4-rust)** — 父组织
- ☕ **[fuinorg/ddd-cqrs-4-java-example](https://github.com/fuinorg/ddd-cqrs-4-java-example)** — Java 源项目（Apache 2.0）
- 🧠 [DDD 概念地图](https://www.mindmeister.com/de/177813182/ddd)
- 🧠 [CQRS 概念地图](https://www.mindmeister.com/de/177815383/cqrs)

---

## 📄 许可证

本 Rust 移植版采用 **Apache 2.0** 许可证 —— 见 [LICENSE](LICENSE)。

原 Java 示例也是 **Apache 2.0**，所以许可证条款天然一致。致谢归功于原 `fuinorg` 项目的工作。

---

## 🤝 贡献

欢迎贡献！本示例的目的是清晰可读且具有教育意义。

- [ ] 保持示例自包含且可运行
- [ ] 添加注释解释架构决策
- [ ] 尽可能镜像原 Java 示例的结构

---

<div align="center">

**由 [ddd-4-rust](https://github.com/ddd-4-rust) 用 ❤️ 制作**
**移植自 Michael Schnell 的 [fuinorg/ddd-cqrs-4-java-example](https://github.com/fuinorg/ddd-cqrs-4-java-example)**

</div>