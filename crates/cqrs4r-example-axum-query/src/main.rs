//! Axum query-side binary (port 8081).
//!
//! Wires [`cqrs_4_rust_axum::AxumJpaViewManager`] (Java `SpringJpaViewManager`)
//! to project events into the SQLite read model.

use cqrs4r_example_core::{
    migrate_query_schema, person_event_decoder, Config, PersonListView, SqliteEventStore,
    SqliteProjectionService,
};
use cqrs4r_example_axum_query::{router, AppState};
use cqrs_4_rust_axum::AxumJpaViewManager;
use cqrs_4_rust_core::JpaView;
use cqrs_4_rust_esc::MemoryProjectionAdmin;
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
    ensure_parent_dir(&config.database_url);
    ensure_parent_dir(&config.sqlite_url);

    let options = SqliteConnectOptions::from_str(&config.database_url)?.create_if_missing(true);
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await?;
    migrate_query_schema(&pool).await?;

    // Java SpringJpaViewManager: EventStore + ProjectionAdmin + ProjectionService + views
    let event_store = Arc::new(SqliteEventStore::open(&config.sqlite_url).await?);
    let view: Arc<dyn JpaView> = Arc::new(PersonListView::new("axum-qry-personlist", pool.clone()));
    let view_manager = AxumJpaViewManager::new(
        vec![view],
        event_store,
        Arc::new(MemoryProjectionAdmin::new()),
        Arc::new(SqliteProjectionService::new(pool.clone())),
        Arc::new(person_event_decoder()),
    );
    view_manager.start().await?;
    tracing::info!("axum JpaViewManager started (person list CRON)");

    let state = AppState { pool };
    let app = router(state).layer(TraceLayer::new_for_http());
    let listener = tokio::net::TcpListener::bind(&config.query_bind).await?;
    tracing::info!("axum query listening on {}", config.query_bind);
    axum::serve(listener, app).await?;
    Ok(())
}

/// Ensures parent directory for sqlite file URLs.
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
