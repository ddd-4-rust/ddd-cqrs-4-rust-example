//! Person REST handlers (axum).
//!
//! axum equivalent of actix/command controller.

use axum::{extract::Path, Json, routing::{delete, post}, Router};
use serde_json::{json, Value};
use crate::domain::create_person_command::CreatePersonCommand;
use crate::domain::delete_person_command::DeletePersonCommand;

/// POST /persons/create
async fn create_person(
    Json(cmd): Json<CreatePersonCommand>,
) -> Json<Value> {
    Json(json!({
        "result": "ok",
        "message": format!("Person creation command received: {}", cmd.name())
    }))
}

/// DELETE /persons/{id}
async fn delete_person(
    Path(id): Path<String>,
    Json(_cmd): Json<DeletePersonCommand>,
) -> Json<Value> {
    Json(json!({
        "result": "ok",
        "message": format!("Person deletion command received for: {}", id)
    }))
}

/// Configures person routes.
pub fn router() -> Router {
    Router::new()
        .route("/persons/create", post(create_person))
        .route("/persons/{id}", delete(delete_person))
}
