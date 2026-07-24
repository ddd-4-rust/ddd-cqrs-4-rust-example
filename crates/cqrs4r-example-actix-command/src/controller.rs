//! Person REST handlers (actix-web) — Quarkus HTTP slot; domain via core.

use crate::error::ApiError;
use actix_web::{delete, post, web, HttpResponse};
use cqrs4r_example_core::{
    find_person_id_by_name, CreatePersonCommand, CreatePersonService, DeletePersonCommand,
    DuplicatePersonNameException, EventStorePersonRepository, ExampleError, Person, PersonId,
    PersonName, SimpleResult,
};
use ddd_4_rust_core::Repository;
use sqlx::SqlitePool;
use std::sync::Arc;

/// Shared application state.
pub struct AppState {
    /// Person repository.
    pub repo: Arc<EventStorePersonRepository>,
    /// Uniqueness service.
    pub unique_name: Arc<dyn CreatePersonService + Send + Sync>,
    /// Optional query DB for name uniqueness.
    pub query_pool: Option<SqlitePool>,
}

/// Always-unique checker.
pub struct AlwaysUnique;

impl CreatePersonService for AlwaysUnique {
    fn load_person_id_by_name(&self, _: &PersonName) -> Option<PersonId> {
        None
    }
}

/// POST /persons/create
#[post("/persons/create")]
pub async fn create_person(
    state: web::Data<AppState>,
    cmd: web::Json<CreatePersonCommand>,
) -> Result<HttpResponse, ApiError> {
    cmd.validate()
        .map_err(ExampleError::Validation)
        .map_err(ApiError::from)?;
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
    Ok(HttpResponse::Ok().json(SimpleResult::ok()))
}

/// DELETE /persons/{id}
#[delete("/persons/{id}")]
pub async fn delete_person(
    state: web::Data<AppState>,
    path: web::Path<String>,
    cmd: web::Json<DeletePersonCommand>,
) -> Result<HttpResponse, ApiError> {
    cmd.validate()
        .map_err(ExampleError::Validation)
        .map_err(ApiError::from)?;
    let id = path.into_inner();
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
    state
        .repo
        .update(&person)
        .await
        .map_err(|e| ApiError(ExampleError::from(e)))?;
    Ok(HttpResponse::Ok().json(SimpleResult::ok()))
}

/// Configures actix person routes.
pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(create_person).service(delete_person);
}
