//! Framework-agnostic Person domain for the DDD/CQRS example.
//!
//! 1:1 translation of Java `*-shared` + `command.domain` (Spring/Quarkus),
//! aligned with sa-token-rs `crates/sa-token-core` layout.

#![allow(missing_docs)]

mod config;
mod downcast;
mod error;
mod person_created_event;
mod person_deleted_event;
mod person_event_decoder;
mod person_id;
mod person_list_view;
mod person_name;
mod query_store;
mod sqlite_event_store;
mod sqlite_projection_service;

pub mod domain;

pub use config::Config;
pub use error::ExampleError;
pub use person_created_event::PersonCreatedEvent;
pub use person_deleted_event::PersonDeletedEvent;
pub use person_event_decoder::person_event_decoder;
pub use person_id::PersonId;
pub use person_list_view::PersonListView;
pub use person_name::{PersonName, PersonNameError};
pub use query_store::{
    apply_person_created, apply_person_deleted, find_person_id_by_name, get_person, list_persons,
    list_statistics, migrate_query_schema, PersonListEntry, QueryError, Statistic,
};
pub use sqlite_event_store::SqliteEventStore;
pub use sqlite_projection_service::SqliteProjectionService;

pub use domain::create_person_command::CreatePersonCommand;
pub use domain::delete_person_command::DeletePersonCommand;
pub use domain::duplicate_person_name_exception::DuplicatePersonNameException;
pub use domain::event_store_person_repository::EventStorePersonRepository;
pub use domain::person::{CreatePersonService, Person, PersonError};
pub use domain::person_repository::PersonRepository;

pub use cqrs_4_rust_serde::SimpleResult;
