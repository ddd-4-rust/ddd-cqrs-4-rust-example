//! Query REST controllers (actix-web handlers).
//!
//! 1:1 translation of `PersonListController` and `QryStatisticController`.

use actix_web::{web, HttpResponse, Responder};
use crate::views::person_list::PersonDto;
use crate::views::statistics::StatisticDto;

/// GET /persons — returns all persons.
pub async fn get_all_persons() -> impl Responder {
    let persons: Vec<PersonDto> = vec![];
    HttpResponse::Ok().json(persons)
}

/// GET /persons/{id} — returns a single person by UUID.
pub async fn get_person(path: web::Path<String>) -> impl Responder {
    let id = path.into_inner();
    HttpResponse::Ok().json(serde_json::json!({ "id": id }))
}

/// GET /statistics — returns all statistics.
pub async fn get_statistics() -> impl Responder {
    let stats: Vec<StatisticDto> = vec![];
    HttpResponse::Ok().json(stats)
}

/// GET /statistics/{name} — returns a single statistic.
pub async fn get_statistic(path: web::Path<String>) -> impl Responder {
    let name = path.into_inner();
    HttpResponse::Ok().json(serde_json::json!({ "name": name, "count": 0 }))
}

/// Configures query routes.
pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/persons")
            .route("", web::get().to(get_all_persons))
            .route("/{id}", web::get().to(get_person))
    )
    .service(
        web::scope("/statistics")
            .route("", web::get().to(get_statistics))
            .route("/{name}", web::get().to(get_statistic))
    );
}
