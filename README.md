# ddd-cqrs-4-rust-example

> **End-to-end Rust example of DDD / CQRS / Event Sourcing**
> Idiomatic Rust translation of [`fuinorg/ddd-cqrs-4-java-example`](https://github.com/fuinorg/ddd-cqrs-4-java-example).
>
> [English](README.md) | [简体中文](README.zh-CN.md)

[![License](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-2021-orange?logo=rust)](https://www.rust-lang.org)
[![Edition](https://img.shields.io/badge/Edition-2021-orange)](https://doc.rust-lang.org/edition-guide/)
[![Workspace Resolver](https://img.shields.io/badge/Resolver-v2-blueviolet)](https://doc.rust-lang.org/cargo/reference/resolver.html)
[![Workspace Version](https://img.shields.io/badge/version-0.5.0-blue)](https://github.com/ddd-4-rust/ddd-cqrs-4-rust-example)
[![Org](https://img.shields.io/badge/Org-ddd--4--rust-6366f1)](https://github.com/ddd-4-rust)
[![Java Source](https://img.shields.io/badge/Port%20of-fuinorg/ddd--cqrs--4--java--example-green?logo=github)](https://github.com/fuinorg/ddd-cqrs-4-java-example)
[![Progress](https://img.shields.io/badge/Migration-76%25-yellow)](https://github.com/ddd-4-rust/ddd-cqrs-4-rust-example)

---

## 🙏 Acknowledgement — Java Source / 致谢

This project is a **one-to-one Rust translation** of:

> **[`fuinorg/ddd-cqrs-4-java-example`](https://github.com/fuinorg/ddd-cqrs-4-java-example)**
> by [Michael Schnell / fuinorg](https://github.com/fuinorg)
> *"Example Java DDD/CQRS/Event Sourcing microservices with Quarkus, Spring Boot and EventStore"*
>
> 📜 Original Java source license: **Apache 2.0**

The original example demonstrates how to implement DDD, CQRS, and Event Sourcing **without a framework** — just small libraries plus standard web application stacks. This Rust port brings the same architecture into the Rust ecosystem with idiomatic async, axum/actix-web, and the [`ddd-4-rust`](../ddd-4-rust) + [`cqrs-4-rust`](../cqrs-4-rust) primitives.

| | Java (source) | Rust (this port) |
|---|---|---|
| **Repository** | [fuinorg/ddd-cqrs-4-java-example](https://github.com/fuinorg/ddd-cqrs-4-java-example) | [ddd-4-rust/ddd-cqrs-4-rust-example](https://github.com/ddd-4-rust/ddd-cqrs-4-rust-example) |
| **Owner** | [fuinorg](https://github.com/fuinorg) | [ddd-4-rust org](https://github.com/ddd-4-rust) |
| **Maintainer** | Michael Schnell | hiwepy |
| **Stack** | Quarkus / Spring Boot + EventStore | axum / actix-web + in-process EventStore |
| **License** | Apache 2.0 | Apache 2.0 |
| **License alignment** | ✅ Identical (both Apache 2.0) | |

---

## 🎯 What is this?

A **runnable demonstration** of building a small DDD/CQRS/ES application using **only**:

- [`ddd-4-rust`](../ddd-4-rust) — aggregate roots, domain events, repositories
- [`cqrs-4-rust`](../cqrs-4-rust) — command/query dispatching, projections
- `axum` / `actix-web` — HTTP transport (your choice)
- An in-process event store — no external broker required

**No framework.** Just small libraries plus standard web application crates — exactly mirroring the original Java example's philosophy.

---

## 🧱 Workspace Architecture / Workspace 结构

```text
ddd-cqrs-4-rust-example/        ← Cargo Workspace (resolver = 2)
├── actix/
│   ├── shared/                 ← Actix shared types / errors
│   ├── command/                ← Command-side microservice (port 8080)
│   └── query/                  ← Query-side microservice (port 8081)
├── axum/
│   ├── shared/                 ← Axum shared types / errors
│   ├── command/                ← Command-side microservice
│   └── query/                  ← Query-side microservice
└── demo/                       ← Standalone demo (combined command+query)
```

### Crate Map / Crate 一览

| Crate | Version | Responsibility |
|---|---|---|
| `cqrs4r-actix-example-shared` | 0.5.0 | Actix shared types |
| `cqrs4r-actix-example-command` | 0.5.0 | Actix command-side service |
| `cqrs4r-actix-example-query` | 0.5.0 | Actix query-side service |
| `cqrs4r-axum-example-shared` | 0.5.0 | Axum shared types |
| `cqrs4r-axum-example-command` | 0.5.0 | Axum command-side service |
| `cqrs4r-axum-example-query` | 0.5.0 | Axum query-side service |

---

## 🚀 Quick Start

### Run with axum (recommended)

```bash
# 1. Clone the workspace
git clone https://github.com/ddd-4-rust/ddd-cqrs-4-rust-example.git
cd ddd-cqrs-4-rust-example

# 2. Start the command-side service
cargo run --bin axum-example-command

# 3. In another terminal, start the query-side service
cargo run --bin axum-example-query

# 4. Place an order
curl -X POST http://localhost:8080/orders \
  -H 'Content-Type: application/json' \
  -d '{"id": "order-1", "total": "42.50"}'

# 5. Query the order
curl http://localhost:8081/orders/order-1
```

### Run with actix-web

```bash
cargo run --bin actix-example-command
cargo run --bin actix-example-query
```

### Build & Test

```bash
cargo build --workspace
cargo test  --workspace
cargo doc   --workspace --no-deps --open
```

---

## 🏗️ Architecture Overview / 架构概览

```text
┌─────────────────────┐         ┌─────────────────────┐
│  Command Microservice│         │  Query Microservice  │
│      (axum/actix)   │         │     (axum/actix)     │
│                     │         │                     │
│  HTTP POST /orders  │         │  HTTP GET /orders/…  │
│        ↓            │         │        ↑            │
│  PlaceOrder (Cmd)   │  events │  OrderView (Proj)   │
│        ↓            │ ──────► │        ↑            │
│  OrderAggregate     │         │  EventHandler       │
│        ↓            │         │                     │
│  OrderEvent::Created│         │  In-process         │
└─────────────────────┘         │  Event Store        │
                                └─────────────────────┘
```

The two services share **only the event schema** — they do not share a database or runtime, mirroring the original Java microservices example.

---

## 🆚 Differences from the Java version / 与 Java 版本的差异

| Aspect | Java (fuinorg/ddd-cqrs-4-java-example) | Rust (this port) |
|---|---|---|
| Build | Maven | Cargo workspace |
| Framework | Quarkus / Spring Boot | axum / actix-web |
| Event store | External EventStore | In-process `Vec<EventEnvelope>` (extensible) |
| ID generation | UUID | UUID v4 via `uuid` crate |
| JSON | Jackson | Serde + `serde_json` |
| Async | `CompletableFuture` | `async-trait` + tokio |
| Database | PostgreSQL via Hibernate | In-memory for example; pluggable Repository |

---

## 📚 Related Projects / 相关项目

- 🏛️ **[ddd-4-rust](https://github.com/ddd-4-rust/ddd-4-rust)** — DDD primitives
- ⚡ **[cqrs-4-rust](https://github.com/ddd-4-rust/cqrs-4-rust)** — CQRS primitives
- 🏛️ **[ddd-4-rust org](https://github.com/ddd-4-rust)** — Parent organization
- ☕ **[fuinorg/ddd-cqrs-4-java-example](https://github.com/fuinorg/ddd-cqrs-4-java-example)** — Java source (Apache 2.0)
- 🧠 [DDD Mindmap](https://www.mindmeister.com/de/177813182/ddd) — DDD learning resource
- 🧠 [CQRS Mindmap](https://www.mindmeister.com/de/177815383/cqrs) — CQRS learning resource

---

## 📄 License

This Rust port is licensed under **Apache 2.0** — see [LICENSE](LICENSE).

The original Java example is also **Apache 2.0**, so the licensing terms align naturally. Credit goes to the original `fuinorg` work.

---

## 🤝 Contributing / 贡献

Contributions are welcome! This example is intended to be readable and educational.

- [ ] Keep examples self-contained and runnable
- [ ] Add comments explaining architectural decisions
- [ ] Mirror the original Java example's structure where possible

---

<div align="center">

**Made with ❤️ by [ddd-4-rust](https://github.com/ddd-4-rust)**
**Ported from [fuinorg/ddd-cqrs-4-java-example](https://github.com/fuinorg/ddd-cqrs-4-java-example) by Michael Schnell**

</div>