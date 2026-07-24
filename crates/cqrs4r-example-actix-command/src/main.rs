//! Actix command-side binary (port 8080).

use actix_web::{web, App, HttpServer};
use cqrs4r_example_actix_command::{configure, AlwaysUnique, AppState};
use cqrs4r_example_core::{Config, EventStorePersonRepository, SqliteEventStore};
use ddd_4_rust_test::MemoryEventStore;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use std::path::Path;
use std::str::FromStr;
use std::sync::Arc;
use tracing_subscriber::EnvFilter;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse().unwrap()))
        .init();

    let config = Config::from_env();
    let event_store: Arc<dyn ddd_4_rust_esc::EventStore> =
        if std::env::var("USE_MEMORY_EVENT_STORE").as_deref() == Ok("1") {
            Arc::new(MemoryEventStore::new())
        } else {
            ensure_parent_dir(&config.sqlite_url);
            Arc::new(
                SqliteEventStore::open(&config.sqlite_url)
                    .await
                    .expect("open sqlite event store"),
            )
        };

    let query_pool = if std::env::var("ENABLE_NAME_UNIQUENESS").as_deref() == Ok("1") {
        ensure_parent_dir(&config.database_url);
        let options = SqliteConnectOptions::from_str(&config.database_url)
            .expect("db url")
            .create_if_missing(true);
        Some(
            SqlitePoolOptions::new()
                .max_connections(2)
                .connect_with(options)
                .await
                .expect("query pool"),
        )
    } else {
        None
    };

    let state = web::Data::new(AppState {
        repo: Arc::new(EventStorePersonRepository::new(event_store)),
        unique_name: Arc::new(AlwaysUnique),
        query_pool,
    });

    tracing::info!("actix command listening on {}", config.command_bind);
    HttpServer::new(move || App::new().app_data(state.clone()).configure(configure))
        .bind(&config.command_bind)?
        .run()
        .await
}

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
