//! Person created domain event.
//!
//! 1:1 translation of `org.fuin.cqrs4j.example.spring.shared.PersonCreatedEvent`.

use crate::person_id::PersonId;
use crate::person_name::PersonName;
use chrono::{DateTime, Utc};
use ddd_4_rust_core::{
    AggregateVersion, DomainEvent, EntityId, EntityIdPath, Event, EventId, EventType,
};
use ddd_4_rust_jackson::AbstractDomainEvent;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Domain event: a person was created.
///
/// Java: `PersonCreatedEvent extends AbstractDomainEvent<PersonId>`
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersonCreatedEvent {
    #[serde(flatten)]
    base: AbstractDomainEvent,
    name: PersonName,
}

impl PersonCreatedEvent {
    pub const EVENT_TYPE: &str = "PersonCreatedEvent";

    pub fn new(
        person_id: PersonId,
        name: PersonName,
        aggregate_version: Option<AggregateVersion>,
    ) -> Self {
        let ids: Vec<Arc<dyn EntityId>> = vec![Arc::new(person_id)];
        let entity_id_path = EntityIdPath::new(ids);
        Self {
            base: AbstractDomainEvent::new_now(
                EventType::new(Self::EVENT_TYPE),
                entity_id_path,
                aggregate_version,
            ),
            name,
        }
    }

    pub fn name(&self) -> &PersonName {
        &self.name
    }
}

impl Event for PersonCreatedEvent {
    fn event_id(&self) -> &EventId { self.base.event_id() }
    fn event_type(&self) -> &EventType { self.base.event_type() }
    fn event_timestamp(&self) -> &DateTime<Utc> { self.base.event_timestamp() }
    fn correlation_id(&self) -> Option<&EventId> { self.base.correlation_id() }
    fn causation_id(&self) -> Option<&EventId> { self.base.causation_id() }
}

impl DomainEvent<PersonId> for PersonCreatedEvent {
    fn entity_id_path(&self) -> &EntityIdPath { self.base.entity_id_path() }
    fn entity_id(&self) -> &PersonId { unimplemented!("Use downcast") }
    fn aggregate_version(&self) -> Option<&AggregateVersion> { self.base.aggregate_version() }
}

// Also implement for dyn EntityId so it can be stored in AggregateRoot
impl DomainEvent<dyn EntityId> for PersonCreatedEvent {
    fn entity_id_path(&self) -> &EntityIdPath { self.base.entity_id_path() }
    fn entity_id(&self) -> &dyn EntityId { self.base.entity_id() }
    fn aggregate_version(&self) -> Option<&AggregateVersion> { self.base.aggregate_version() }
}
