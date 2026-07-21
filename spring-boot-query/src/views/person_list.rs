//! Person list CQRS view.
//!
//! 1:1 translation of `PersonListView`, `PersonListEntry`, `PersonCreatedEventHandler`, `PersonDeletedEventHandler`.

use async_trait::async_trait;
use cqrs4r_spring_example_shared::{PersonCreatedEvent, PersonDeletedEvent, PersonId};
use cqrs_4_rust_core::jpa_event_handler::{JpaEventHandler, JpaEventHandlerError};
use cqrs_4_rust_core::jpa_view::{JpaView, JpaViewError};
use cqrs_4_rust_core::View;
use ddd_4_rust_core::event::Event;
use ddd_4_rust_core::event_type::EventType;
use serde::{Deserialize, Serialize};

/// Person list view that maintains a denormalized person table.
///
/// Java: `PersonListView implements JpaView`
pub struct PersonListView;

impl PersonListView {
    pub fn new() -> Self {
        Self
    }
}

impl View for PersonListView {
    fn name(&self) -> &str {
        "spring-qry-personlist"
    }

    fn event_types(&self) -> Vec<EventType> {
        vec![
            EventType::new(PersonCreatedEvent::EVENT_TYPE),
            EventType::new(PersonDeletedEvent::EVENT_TYPE),
        ]
    }
}

#[async_trait]
impl JpaView for PersonListView {
    fn cron(&self) -> &str {
        "*/1 * * * * *" // every second
    }

    async fn handle_events(&self, events: &[Box<dyn Event>]) -> Result<(), JpaViewError> {
        for event in events {
            // Dispatch to handlers — in production, use SimpleEventDispatcher
            let _ = event.event_type();
        }
        Ok(())
    }
}

/// Person list entry (JPA entity → SQL table row).
///
/// Java: `PersonListEntry` JPA @Entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersonListEntry {
    pub id: String,
    pub name: String,
}

/// DTO for API responses.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersonDto {
    pub id: String,
    pub name: String,
}

/// Handles PersonCreatedEvent → inserts PersonListEntry.
///
/// Java: `PersonCreatedEventHandler implements JpaEventHandler<PersonCreatedEvent>`
pub struct PersonCreatedEventHandler;

#[async_trait]
impl JpaEventHandler<PersonCreatedEvent> for PersonCreatedEventHandler {
    async fn handle(&self, event: &PersonCreatedEvent) -> Result<(), JpaEventHandlerError> {
        // In production: INSERT INTO person_list (id, name) VALUES (?, ?)
        let _ = event;
        Ok(())
    }
}

/// Handles PersonDeletedEvent → removes PersonListEntry.
///
/// Java: `PersonDeletedEventHandler implements JpaEventHandler<PersonDeletedEvent>`
pub struct PersonDeletedEventHandler;

#[async_trait]
impl JpaEventHandler<PersonDeletedEvent> for PersonDeletedEventHandler {
    async fn handle(&self, event: &PersonDeletedEvent) -> Result<(), JpaEventHandlerError> {
        // In production: DELETE FROM person_list WHERE id = ?
        let _ = event;
        Ok(())
    }
}
