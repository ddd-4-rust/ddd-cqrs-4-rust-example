//! Actix query-side binary (port 8081).
//!
//! Wires [`cqrs_4_rust_actix::ActixJpaViewManager`] (Java `QuarkusJpaViewManager`)
//! to project events into the SQLite read model.

use actix_web::{web, App, HttpServer};
use cqrs4r_example_actix_query::{configure, AppState};
use cqrs4r_example_core::{
    migrate_query_schema, person_event_decoder, Config, PersonListView, SqliteEventStore,
    SqliteProjectionService,
};
use cqrs_4_rust_actix::ActixJpaViewManager;
use cqrs_4_rust_core::JpaView;
use cqrs_4_rust_esc::MemoryProjectionAdmin;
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
    ensure_parent_dir(&config.database_url);
    ensure_parent_dir(&config.sqlite_url);

    let options = SqliteConnectOptions::from_str(&config.database_url)
        .expect("db url")
        .create_if_missing(true);
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await
        .expect("connect query db");
    migrate_query_schema(&pool)
        .await
        .expect("migrate query schema");

    // Java QuarkusJpaViewManager: EventStore + ProjectionAdmin + ProjectionService + views
    let event_store = Arc::new(
        SqliteEventStore::open(&config.sqlite_url)
            .await
            .expect("open event store"),
    );
    let view: Arc<dyn JpaView> =
        Arc::new(PersonListView::new("actix-qry-personlist", pool.clone()));
    let view_manager = ActixJpaViewManager::new(
        vec![view],
        event_store,
        Arc::new(MemoryProjectionAdmin::new()),
        Arc::new(SqliteProjectionService::new(pool.clone())),
        Arc::new(person_event_decoder()),
    );
    view_manager
        .start()
        .await
        .expect("start ActixJpaViewManager");
    tracing::info!("actix JpaViewManager started (person list CRON)");

    let state = web::Data::new(AppState { pool });
    tracing::info!("actix query listening on {}", config.query_bind);
    HttpServer::new(move || App::new().app_data(state.clone()).configure(configure))
        .bind(&config.query_bind)?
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
