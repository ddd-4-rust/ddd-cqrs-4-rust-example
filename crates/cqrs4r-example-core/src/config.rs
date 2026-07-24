//! Application configuration.
//!
//! 1:1 translation of `org.fuin.cqrs4j.example.spring.shared.Config`.

use serde::{Deserialize, Serialize};

/// Runtime configuration for command / query services.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// EventStoreDB host (compose / Phase F).
    pub eventstore_host: String,
    /// EventStoreDB HTTP port.
    pub eventstore_http_port: u16,
    /// EventStoreDB user.
    pub eventstore_user: String,
    /// EventStoreDB password.
    pub eventstore_password: String,
    /// Shared SQLite URL used as durable event store for local E2E.
    pub sqlite_url: String,
    /// Query database URL (`sqlite:` or `mysql:`).
    pub database_url: String,
    /// Command HTTP listen address.
    pub command_bind: String,
    /// Query HTTP listen address.
    pub query_bind: String,
}

impl Default for Config {
    /// Defaults matching Java example ports and local SQLite.
    fn default() -> Self {
        Self {
            eventstore_host: "localhost".to_string(),
            eventstore_http_port: 2113,
            eventstore_user: "admin".to_string(),
            eventstore_password: "changeit".to_string(),
            sqlite_url: std::env::var("SQLITE_URL")
                .unwrap_or_else(|_| "sqlite:data/cqrs-events.db".to_string()),
            database_url: std::env::var("DATABASE_URL")
                .unwrap_or_else(|_| "sqlite:data/cqrs-query.db".to_string()),
            command_bind: std::env::var("COMMAND_BIND")
                .unwrap_or_else(|_| "0.0.0.0:8080".to_string()),
            query_bind: std::env::var("QUERY_BIND")
                .unwrap_or_else(|_| "0.0.0.0:8081".to_string()),
        }
    }
}

impl Config {
    /// Loads config from environment with defaults.
    pub fn from_env() -> Self {
        Self::default()
    }
}
