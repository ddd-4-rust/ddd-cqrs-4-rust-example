//! Person REST controller (actix-web handlers).
//!
//! 1:1 translation of `PersonController`.

use actix_web::{web, HttpResponse, Responder};
use cqrs4r_spring_example_shared::PersonId;
use crate::domain::create_person_command::CreatePersonCommand;
use crate::domain::delete_person_command::DeletePersonCommand;

/// POST /persons/create
pub async fn create_person(
    cmd: web::Json<CreatePersonCommand>,
) -> impl Responder {
    HttpResponse::Ok().json(serde_json::json!({
        "result": "ok",
        "message": format!("Person creation command received: {}", cmd.name())
    }))
}

/// DELETE /persons/{id}
pub async fn delete_person(
    path: web::Path<String>,
    _cmd: web::Json<DeletePersonCommand>,
) -> impl Responder {
    let person_id = path.into_inner();
    HttpResponse::Ok().json(serde_json::json!({
        "result": "ok",
        "message": format!("Person deletion command received for: {}", person_id)
    }))
}

/// Configures person routes on the given service config.
pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/persons")
            .route("/create", web::post().to(create_person))
            .route("/{id}", web::delete().to(delete_person))
    );
}
