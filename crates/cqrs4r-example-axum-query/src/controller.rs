//! Axum query HTTP handlers.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use cqrs4r_example_core::{get_person, list_persons, list_statistics, PersonId, PersonListEntry, Statistic};
use sqlx::SqlitePool;

/// Shared query state.
#[derive(Clone)]
pub struct AppState {
    /// Read-model database pool.
    pub pool: SqlitePool,
}

/// GET /persons
async fn get_all_persons(
    State(state): State<AppState>,
) -> Result<Json<Vec<PersonListEntry>>, StatusCode> {
    list_persons(&state.pool)
        .await
        .map(Json)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

/// GET /persons/{id}
async fn get_one_person(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<PersonListEntry>, StatusCode> {
    let person_id = PersonId::value_of(&id).ok_or(StatusCode::BAD_REQUEST)?;
    match get_person(&state.pool, &person_id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    {
        Some(p) => Ok(Json(p)),
        None => Err(StatusCode::NOT_FOUND),
    }
}

/// GET /statistics
async fn get_statistics(
    State(state): State<AppState>,
) -> Result<Json<Vec<Statistic>>, StatusCode> {
    list_statistics(&state.pool)
        .await
        .map(Json)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

/// Configures query routes.
pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/persons", get(get_all_persons))
        .route("/persons/{id}", get(get_one_person))
        .route("/statistics", get(get_statistics))
        .with_state(state)
}
