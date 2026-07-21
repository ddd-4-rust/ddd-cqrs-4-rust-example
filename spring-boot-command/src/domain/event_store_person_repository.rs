//! Event store-backed Person repository.
//!
//! 1:1 translation of `EventStorePersonRepository extends EventStoreRepository<PersonId, Person>`.

use cqrs4r_spring_example_shared::PersonId;
use ddd_4_rust_core::entity_type::StringBasedEntityType;
use ddd_4_rust_esc::{EventStore, EventStoreRepository};
use crate::domain::person::Person;

/// Event store-backed repository for Person aggregates.
pub struct EventStorePersonRepository {
    inner: EventStoreRepository<PersonId, Person>,
}

impl EventStorePersonRepository {
    /// Creates a new event store-backed Person repository.
    pub fn new(event_store: Box<dyn EventStore>) -> Self {
        Self {
            inner: EventStoreRepository::new(event_store, Person::ENTITY_TYPE),
        }
    }
}
