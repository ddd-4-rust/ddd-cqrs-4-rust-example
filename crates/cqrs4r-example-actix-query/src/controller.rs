//! Actix query HTTP handlers.

use actix_web::{get, web, HttpResponse, Responder};
use cqrs4r_example_core::{get_person, list_persons, list_statistics, PersonId};
use sqlx::SqlitePool;

/// Shared query state.
pub struct AppState {
    /// Read-model pool.
    pub pool: SqlitePool,
}

/// GET /persons
#[get("/persons")]
pub async fn get_all_persons(state: web::Data<AppState>) -> impl Responder {
    match list_persons(&state.pool).await {
        Ok(list) => HttpResponse::Ok().json(list),
        Err(_) => HttpResponse::InternalServerError().finish(),
    }
}

/// GET /persons/{id}
#[get("/persons/{id}")]
pub async fn get_one_person(
    state: web::Data<AppState>,
    path: web::Path<String>,
) -> impl Responder {
    let Some(id) = PersonId::value_of(&path) else {
        return HttpResponse::BadRequest().finish();
    };
    match get_person(&state.pool, &id).await {
        Ok(Some(p)) => HttpResponse::Ok().json(p),
        Ok(None) => HttpResponse::NotFound().finish(),
        Err(_) => HttpResponse::InternalServerError().finish(),
    }
}

/// GET /statistics
#[get("/statistics")]
pub async fn get_statistics(state: web::Data<AppState>) -> impl Responder {
    match list_statistics(&state.pool).await {
        Ok(list) => HttpResponse::Ok().json(list),
        Err(_) => HttpResponse::InternalServerError().finish(),
    }
}

/// Configures query routes.
pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(get_all_persons)
        .service(get_one_person)
        .service(get_statistics);
}
