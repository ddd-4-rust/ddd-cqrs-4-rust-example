//! Person deleted domain event.
//!
//! 1:1 translation of `org.fuin.cqrs4j.example.spring.shared.PersonDeletedEvent`.

use crate::person_created_event::PersonEventError;
use crate::{PersonId, PersonName};
use chrono::{DateTime, Utc};
use ddd_4_rust_core::{
    AggregateVersion, DomainEvent, EntityId, EntityIdPath, Event, EventId, EventType,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Domain event: a person was soft-deleted.
///
/// Java: `PersonDeletedEvent extends AbstractDomainEvent<PersonId>`
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersonDeletedEvent {
    #[serde(rename = "event-id")]
    event_id: EventId,
    #[serde(rename = "event-timestamp")]
    event_timestamp: DateTime<Utc>,
    #[serde(rename = "entity-id-path", serialize_with = "serialize_path", deserialize_with = "deserialize_path")]
    entity_id_path: EntityIdPath,
    #[serde(rename = "aggregate-version", skip_serializing_if = "Option::is_none")]
    aggregate_version: Option<AggregateVersion>,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<PersonName>,
    #[serde(skip)]
    person_id: PersonId,
}

fn serialize_path<S>(path: &EntityIdPath, serializer: S) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    serializer.serialize_str(&path.as_base_type())
}

fn deserialize_path<'de, D>(deserializer: D) -> Result<EntityIdPath, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let s = String::deserialize(deserializer)?;
    let id = PersonId::from_typed_string(&s).ok_or_else(|| {
        serde::de::Error::custom(format!("invalid entity-id-path: {s}"))
    })?;
    EntityIdPath::new(vec![Arc::new(id) as Arc<dyn EntityId>])
        .map_err(|e| serde::de::Error::custom(e.to_string()))
}

impl PersonDeletedEvent {
    /// Event type constant (Java `TYPE`).
    pub const EVENT_TYPE: &str = "PersonDeletedEvent";

    /// Creates a new person-deleted event.
    pub fn new(
        person_id: PersonId,
        name: Option<PersonName>,
        aggregate_version: Option<AggregateVersion>,
    ) -> Result<Self, PersonEventError> {
        let entity_id_path = EntityIdPath::new(vec![Arc::new(person_id) as Arc<dyn EntityId>])
            .map_err(|e| PersonEventError::Other(Box::new(e)))?;
        Ok(Self {
            event_id: EventId::new(),
            event_timestamp: Utc::now(),
            entity_id_path,
            aggregate_version,
            name,
            person_id,
        })
    }

    /// Returns the person identifier.
    pub fn person_id(&self) -> PersonId {
        self.person_id
    }

    /// Returns the optional name snapshot.
    pub fn name(&self) -> Option<&PersonName> {
        self.name.as_ref()
    }

    /// Returns the entity id path.
    pub fn path(&self) -> &EntityIdPath {
        &self.entity_id_path
    }

    /// Returns the aggregate version if set.
    pub fn version(&self) -> Option<AggregateVersion> {
        self.aggregate_version
    }
}

impl Event for PersonDeletedEvent {
    fn event_id(&self) -> &EventId {
        &self.event_id
    }

    fn event_type(&self) -> &EventType {
        static TYPE: std::sync::OnceLock<EventType> = std::sync::OnceLock::new();
        TYPE.get_or_init(|| EventType::new(PersonDeletedEvent::EVENT_TYPE).expect("valid type"))
    }

    fn event_timestamp(&self) -> &DateTime<Utc> {
        &self.event_timestamp
    }

    fn correlation_id(&self) -> Option<&EventId> {
        None
    }

    fn causation_id(&self) -> Option<&EventId> {
        None
    }
}

impl DomainEvent<PersonId> for PersonDeletedEvent {
    fn entity_id_path(&self) -> &EntityIdPath {
        &self.entity_id_path
    }

    fn entity_id(&self) -> &PersonId {
        &self.person_id
    }

    fn aggregate_version(&self) -> Option<&AggregateVersion> {
        self.aggregate_version.as_ref()
    }
}

impl DomainEvent<dyn EntityId> for PersonDeletedEvent {
    fn entity_id_path(&self) -> &EntityIdPath {
        &self.entity_id_path
    }

    fn entity_id(&self) -> &dyn EntityId {
        &self.person_id
    }

    fn aggregate_version(&self) -> Option<&AggregateVersion> {
        self.aggregate_version.as_ref()
    }
}
