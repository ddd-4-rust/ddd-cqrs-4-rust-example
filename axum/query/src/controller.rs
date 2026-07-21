//! Query REST handlers (axum).

use axum::{extract::Path, Json, routing::get, Router};
use serde_json::{json, Value};

/// GET /persons — returns all persons.
async fn get_all_persons() -> Json<Value> {
    Json(json!([]))
}

/// GET /persons/{id} — returns a single person by UUID.
async fn get_person(Path(id): Path<String>) -> Json<Value> {
    Json(json!({ "id": id }))
}

/// GET /statistics — returns all statistics.
async fn get_statistics() -> Json<Value> {
    Json(json!([]))
}

/// GET /statistics/{name} — returns a single statistic.
async fn get_statistic(Path(name): Path<String>) -> Json<Value> {
    Json(json!({ "name": name, "count": 0 }))
}

/// Configures query routes.
pub fn router() -> Router {
    Router::new()
        .route("/persons", get(get_all_persons))
        .route("/persons/{id}", get(get_person))
        .route("/statistics", get(get_statistics))
        .route("/statistics/{name}", get(get_statistic))
}
