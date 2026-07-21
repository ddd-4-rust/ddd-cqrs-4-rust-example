//! Application configuration.
//!
//! 1:1 translation of `org.fuin.cqrs4j.example.spring.shared.Config`.

use serde::{Deserialize, Serialize};

/// Event store connection configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub eventstore_host: String,
    pub eventstore_http_port: u16,
    pub eventstore_user: String,
    pub eventstore_password: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            eventstore_host: "localhost".to_string(),
            eventstore_http_port: 2113,
            eventstore_user: "admin".to_string(),
            eventstore_password: "changeit".to_string(),
        }
    }
}
