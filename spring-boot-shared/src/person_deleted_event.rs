//! Person deleted domain event.
//!
//! 1:1 translation of `org.fuin.cqrs4j.example.spring.shared.PersonDeletedEvent`.

use crate::person_id::PersonId;
use chrono::{DateTime, Utc};
use ddd_4_rust_core::{
    AggregateVersion, DomainEvent, EntityId, EntityIdPath, Event, EventId, EventType,
};
use ddd_4_rust_jackson::AbstractDomainEvent;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Domain event: a person was deleted.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersonDeletedEvent {
    #[serde(flatten)]
    base: AbstractDomainEvent,
}

impl PersonDeletedEvent {
    pub const EVENT_TYPE: &str = "PersonDeletedEvent";

    pub fn new(person_id: PersonId, aggregate_version: Option<AggregateVersion>) -> Self {
        let ids: Vec<Arc<dyn EntityId>> = vec![Arc::new(person_id)];
        let entity_id_path = EntityIdPath::new(ids);
        Self {
            base: AbstractDomainEvent::new_now(
                EventType::new(Self::EVENT_TYPE),
                entity_id_path,
                aggregate_version,
            ),
        }
    }
}

impl Event for PersonDeletedEvent {
    fn event_id(&self) -> &EventId { self.base.event_id() }
    fn event_type(&self) -> &EventType { self.base.event_type() }
    fn event_timestamp(&self) -> &DateTime<Utc> { self.base.event_timestamp() }
    fn correlation_id(&self) -> Option<&EventId> { self.base.correlation_id() }
    fn causation_id(&self) -> Option<&EventId> { self.base.causation_id() }
}

impl DomainEvent<PersonId> for PersonDeletedEvent {
    fn entity_id_path(&self) -> &EntityIdPath { self.base.entity_id_path() }
    fn entity_id(&self) -> &PersonId { unimplemented!("Use downcast") }
    fn aggregate_version(&self) -> Option<&AggregateVersion> { self.base.aggregate_version() }
}

impl DomainEvent<dyn EntityId> for PersonDeletedEvent {
    fn entity_id_path(&self) -> &EntityIdPath { self.base.entity_id_path() }
    fn entity_id(&self) -> &dyn EntityId { self.base.entity_id() }
    fn aggregate_version(&self) -> Option<&AggregateVersion> { self.base.aggregate_version() }
}
