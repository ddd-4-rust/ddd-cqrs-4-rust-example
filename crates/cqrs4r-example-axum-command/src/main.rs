//! Axum command-side binary (port 8080).
//!
//! Assembles Config / EventStore / Repository / Router — Spring `CmdApplication` equivalent.

use cqrs4r_example_axum_command::{router, AlwaysUnique, AppState};
use cqrs4r_example_core::{Config, EventStorePersonRepository, SqliteEventStore};
use ddd_4_rust_test::MemoryEventStore;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use std::path::Path;
use std::str::FromStr;
use std::sync::Arc;
use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse()?))
        .init();

    let config = Config::from_env();
    let event_store: Arc<dyn ddd_4_rust_esc::EventStore> =
        if std::env::var("USE_MEMORY_EVENT_STORE").as_deref() == Ok("1") {
            Arc::new(MemoryEventStore::new())
        } else {
            ensure_parent_dir(&config.sqlite_url);
            Arc::new(SqliteEventStore::open(&config.sqlite_url).await?)
        };

    let query_pool = if std::env::var("ENABLE_NAME_UNIQUENESS").as_deref() == Ok("1") {
        ensure_parent_dir(&config.database_url);
        let options = SqliteConnectOptions::from_str(&config.database_url)?.create_if_missing(true);
        Some(
            SqlitePoolOptions::new()
                .max_connections(2)
                .connect_with(options)
                .await?,
        )
    } else {
        None
    };

    let repo = Arc::new(EventStorePersonRepository::new(event_store));
    let state = AppState {
        repo,
        unique_name: Arc::new(AlwaysUnique),
        query_pool,
    };

    let app = router(state).layer(TraceLayer::new_for_http());
    let listener = tokio::net::TcpListener::bind(&config.command_bind).await?;
    tracing::info!("axum command listening on {}", config.command_bind);
    axum::serve(listener, app).await?;
    Ok(())
}

/// Ensures parent directory for `sqlite:` URLs (relative or absolute).
fn ensure_parent_dir(sqlite_url: &str) {
    let path = sqlite_url
        .strip_prefix("sqlite://")
        .or_else(|| sqlite_url.strip_prefix("sqlite:"))
        .unwrap_or(sqlite_url);
    let path = path.split('?').next().unwrap_or(path);
    if let Some(parent) = Path::new(path).parent()
        && !parent.as_os_str().is_empty()
    {
        let _ = std::fs::create_dir_all(parent);
    }
}
