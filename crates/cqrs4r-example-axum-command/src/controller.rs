//! Person REST handlers (axum).
//!
//! 1:1 translation of Spring `PersonController`.

use crate::error::ApiError;
use axum::extract::{Path, State};
use axum::routing::{delete, post};
use axum::{Json, Router};
use cqrs4r_example_core::{
    find_person_id_by_name, CreatePersonCommand, CreatePersonService, DeletePersonCommand,
    DuplicatePersonNameException, EventStorePersonRepository, ExampleError, Person, PersonId,
    PersonName, SimpleResult,
};
use ddd_4_rust_core::Repository;
use sqlx::SqlitePool;
use std::sync::Arc;

/// Shared application state for command handlers.
#[derive(Clone)]
pub struct AppState {
    /// Person aggregate repository.
    pub repo: Arc<EventStorePersonRepository>,
    /// Fallback uniqueness service (always unique when query DB absent).
    pub unique_name: Arc<dyn CreatePersonService + Send + Sync>,
    /// Optional query DB for Phase F name uniqueness.
    pub query_pool: Option<SqlitePool>,
}

/// Always-unique name checker used when query-side is unavailable.
pub struct AlwaysUnique;

impl CreatePersonService for AlwaysUnique {
    fn load_person_id_by_name(&self, _: &PersonName) -> Option<PersonId> {
        None
    }
}

/// POST /persons/create
async fn create_person(
    State(state): State<AppState>,
    Json(cmd): Json<CreatePersonCommand>,
) -> Result<Json<SimpleResult>, ApiError> {
    cmd.validate()
        .map_err(ExampleError::Validation)
        .map_err(ApiError::from)?;

    // Phase F: uniqueness via query read model when available
    if let Some(pool) = &state.query_pool
        && let Ok(Some(other_id)) = find_person_id_by_name(pool, cmd.name().as_str()).await
    {
        return Err(ApiError(ExampleError::from(
            DuplicatePersonNameException::new(other_id, cmd.name().clone()),
        )));
    }

    let person = Person::create(cmd.person_id(), cmd.name().clone(), state.unique_name.as_ref())
        .map_err(|e| ApiError(ExampleError::from(e)))?;

    state
        .repo
        .add(&person)
        .await
        .map_err(|e| ApiError(ExampleError::from(e)))?;

    Ok(Json(SimpleResult::ok()))
}

/// DELETE /persons/{id}
async fn delete_person(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(cmd): Json<DeletePersonCommand>,
) -> Result<Json<SimpleResult>, ApiError> {
    cmd.validate()
        .map_err(ExampleError::Validation)
        .map_err(ApiError::from)?;

    let path_id = PersonId::value_of(&id).ok_or_else(|| {
        ApiError(ExampleError::Validation(format!("invalid person id: {id}")))
    })?;
    if path_id != cmd.person_id() {
        return Err(ApiError(ExampleError::Validation(
            "path id does not match command entity-id-path".into(),
        )));
    }

    let version = cmd.aggregate_version_integer().unwrap_or(0);
    let mut person = state
        .repo
        .read_at_version(&cmd.person_id(), version)
        .await
        .map_err(|e| ApiError(ExampleError::from(e)))?;

    person
        .delete()
        .map_err(|e| ApiError(ExampleError::from(e)))?;

    // Soft-delete: update stream; do NOT purge via repo.delete
    state
        .repo
        .update(&person)
        .await
        .map_err(|e| ApiError(ExampleError::from(e)))?;

    Ok(Json(SimpleResult::ok()))
}

/// Configures person command routes.
pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/persons/create", post(create_person))
        .route("/persons/{id}", delete(delete_person))
        .with_state(state)
}
