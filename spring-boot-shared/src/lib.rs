//! Shared model for the DDD/CQRS example.
//!
//! 1:1 translation of `cqrs4j-spring-example-shared`.

mod person_id;
mod person_name;
mod person_created_event;
mod person_deleted_event;
mod config;

pub use person_id::PersonId;
pub use person_name::PersonName;
pub use person_created_event::PersonCreatedEvent;
pub use person_deleted_event::PersonDeletedEvent;
pub use config::Config;
