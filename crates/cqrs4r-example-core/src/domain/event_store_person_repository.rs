//! Event store-backed Person repository.
//!
//! 1:1 translation of `EventStorePersonRepository`, with JSON payloads in
//! `CommonEvent.data` (upstream `EventStoreRepository::build_common_events` leaves data empty).

use crate::domain::person::Person;
use crate::domain::person_repository::PersonRepository;
use crate::{PersonCreatedEvent, PersonDeletedEvent, PersonId, PersonName};
use async_trait::async_trait;
use ddd_4_rust_core::{
    AggregateAlreadyExistsException, AggregateDeletedException, AggregateError,
    AggregateNotFoundException, AggregateRoot, AggregateVersionConflictException,
    AggregateVersionNotFoundException, DomainEvent, Entity, EntityId, EntityType, Repository,
};
use ddd_4_rust_esc::{CommonEvent, EventStore, EventStoreError, StreamId};
use std::fmt;
use std::sync::Arc;

/// Static aggregate type for repository metadata.
struct PersonType;

impl fmt::Display for PersonType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(Person::ENTITY_TYPE)
    }
}

impl EntityType for PersonType {
    fn as_string(&self) -> &'static str {
        Person::ENTITY_TYPE
    }
}

static PERSON_TYPE: PersonType = PersonType;

/// Event store-backed repository for Person aggregates.
pub struct EventStorePersonRepository {
    event_store: Arc<dyn EventStore>,
}

impl EventStorePersonRepository {
    /// Creates a new event store-backed Person repository.
    pub fn new(event_store: Arc<dyn EventStore>) -> Self {
        Self { event_store }
    }

    /// Builds stream id `PERSON-<uuid>`.
    fn stream_id_for(id: &PersonId) -> StreamId {
        StreamId::new(format!("{}-{}", Person::ENTITY_TYPE, id.as_string()))
    }

    /// Serializes uncommitted changes into CommonEvents with JSON payloads.
    fn build_common_events(aggregate: &Person) -> Result<Vec<CommonEvent>, AggregateError> {
        let mut out = Vec::new();
        for (i, event) in aggregate.uncommitted_changes().iter().enumerate() {
            let data = serialize_domain_event(event.as_ref())?;
            out.push(CommonEvent {
                event_id: event.event_id().as_uuid().to_owned(),
                event_type: event.event_type().to_string(),
                data,
                metadata: None,
                created: *event.event_timestamp(),
                event_number: i64::from(aggregate.version())
                    .saturating_add(i64::try_from(i).unwrap_or(i64::MAX)),
            });
        }
        Ok(out)
    }

    /// Rebuilds a Person from stored common events.
    fn person_from_events(events: &[CommonEvent]) -> Result<Person, AggregateError> {
        let mut history: Vec<Box<dyn DomainEvent<dyn EntityId>>> = Vec::new();
        for ce in events {
            history.push(deserialize_domain_event(ce)?);
        }
        let mut person = Person::empty();
        person.load_from_history(&history)?;
        Ok(person)
    }

    fn map_es_error(e: EventStoreError) -> AggregateError {
        AggregateError::Other(Box::new(e))
    }
}

/// Serializes a domain event into JSON bytes for CommonEvent.data.
fn serialize_domain_event(
    event: &dyn DomainEvent<dyn EntityId>,
) -> Result<Vec<u8>, AggregateError> {
    use crate::downcast::downcast_domain_event;
    if let Some(e) = downcast_domain_event::<PersonCreatedEvent>(event) {
        return serde_json::to_vec(e).map_err(|e| AggregateError::Other(Box::new(e)));
    }
    if let Some(e) = downcast_domain_event::<PersonDeletedEvent>(event) {
        return serde_json::to_vec(e).map_err(|e| AggregateError::Other(Box::new(e)));
    }
    Err(AggregateError::EventHandlerNotFound {
        event_type: event.event_type().to_string(),
    })
}

/// Deserializes CommonEvent.data into a boxed domain event.
fn deserialize_domain_event(
    ce: &CommonEvent,
) -> Result<Box<dyn DomainEvent<dyn EntityId>>, AggregateError> {
    match ce.event_type.as_str() {
        PersonCreatedEvent::EVENT_TYPE => {
            let e: PersonCreatedEvent = serde_json::from_slice(&ce.data)
                .map_err(|e| AggregateError::Other(Box::new(e)))?;
            let id = PersonId::from_typed_string(&e.path().as_base_type())
                .unwrap_or_else(|| e.person_id());
            let rebuilt = PersonCreatedEvent::new(id, e.name().clone(), e.version())
                .map_err(|err| AggregateError::Other(Box::new(err)))?;
            Ok(Box::new(rebuilt))
        }
        PersonDeletedEvent::EVENT_TYPE => {
            let e: PersonDeletedEvent = serde_json::from_slice(&ce.data)
                .map_err(|e| AggregateError::Other(Box::new(e)))?;
            let id = PersonId::from_typed_string(&e.path().as_base_type())
                .unwrap_or_else(|| e.person_id());
            let rebuilt = PersonDeletedEvent::new(id, e.name().cloned(), e.version())
                .map_err(|err| AggregateError::Other(Box::new(err)))?;
            Ok(Box::new(rebuilt))
        }
        other => Err(AggregateError::EventHandlerNotFound {
            event_type: other.to_string(),
        }),
    }
}

#[async_trait]
impl Repository<PersonId, Person> for EventStorePersonRepository {
    fn aggregate_type(&self) -> &dyn EntityType {
        &PERSON_TYPE
    }

    fn create(&self) -> Person {
        Person::empty()
    }

    async fn read(&self, id: &PersonId) -> Result<Person, AggregateError> {
        let stream_id = Self::stream_id_for(id);
        match self
            .event_store
            .read_stream_events_forward(&stream_id, 0, 4096)
            .await
        {
            Ok(slice) => {
                if slice.events.is_empty() {
                    return Err(AggregateNotFoundException::new(
                        Person::ENTITY_TYPE.to_string(),
                        id.as_string(),
                    )
                    .into());
                }
                Self::person_from_events(&slice.events)
            }
            Err(EventStoreError::StreamNotFound(_)) => Err(AggregateNotFoundException::new(
                Person::ENTITY_TYPE.to_string(),
                id.as_string(),
            )
            .into()),
            Err(EventStoreError::StreamDeleted(_)) => Err(AggregateDeletedException::new(
                Person::ENTITY_TYPE.to_string(),
                id.as_string(),
            )
            .into()),
            Err(e) => Err(Self::map_es_error(e)),
        }
    }

    async fn read_at_version(&self, id: &PersonId, version: u32) -> Result<Person, AggregateError> {
        let stream_id = Self::stream_id_for(id);
        match self
            .event_store
            .read_stream_events_forward(&stream_id, 0, version.saturating_add(1))
            .await
        {
            Ok(slice) => {
                if slice.events.is_empty() {
                    return Err(AggregateVersionNotFoundException::new(
                        Person::ENTITY_TYPE.to_string(),
                        id.as_string(),
                        i32::try_from(version).unwrap_or(i32::MAX),
                    )
                    .into());
                }
                Self::person_from_events(&slice.events)
            }
            Err(e) => Err(Self::map_es_error(e)),
        }
    }

    async fn update(&self, aggregate: &Person) -> Result<(), AggregateError> {
        self.update_with_meta(aggregate, None, None).await
    }

    async fn update_with_meta(
        &self,
        aggregate: &Person,
        _meta_type: Option<&str>,
        _meta_data: Option<&[u8]>,
    ) -> Result<(), AggregateError> {
        let id = aggregate.id();
        let stream_id = Self::stream_id_for(id);
        let expected_version = i64::from(aggregate.version());
        let events = Self::build_common_events(aggregate)?;
        match self
            .event_store
            .append_to_stream(&stream_id, expected_version, events)
            .await
        {
            Ok(()) => Ok(()),
            Err(EventStoreError::WrongExpectedVersion { expected, actual }) => {
                Err(AggregateVersionConflictException::new(
                    Person::ENTITY_TYPE.to_string(),
                    id.as_string(),
                    i32::try_from(expected).unwrap_or(i32::MAX),
                    i32::try_from(actual).unwrap_or(i32::MAX),
                )
                .into())
            }
            Err(EventStoreError::StreamNotFound(_)) => Err(AggregateNotFoundException::new(
                Person::ENTITY_TYPE.to_string(),
                id.as_string(),
            )
            .into()),
            Err(EventStoreError::StreamDeleted(_)) => Err(AggregateDeletedException::new(
                Person::ENTITY_TYPE.to_string(),
                id.as_string(),
            )
            .into()),
            Err(e) => Err(Self::map_es_error(e)),
        }
    }

    async fn add(&self, aggregate: &Person) -> Result<(), AggregateError> {
        self.add_with_meta(aggregate, None, None).await
    }

    async fn add_with_meta(
        &self,
        aggregate: &Person,
        _meta_type: Option<&str>,
        _meta_data: Option<&[u8]>,
    ) -> Result<(), AggregateError> {
        let id = aggregate.id();
        let stream_id = Self::stream_id_for(id);
        let events = Self::build_common_events(aggregate)?;
        match self
            .event_store
            .append_to_stream(&stream_id, -1, events)
            .await
        {
            Ok(()) => Ok(()),
            Err(EventStoreError::WrongExpectedVersion { .. }) => {
                Err(AggregateAlreadyExistsException::new(
                    Person::ENTITY_TYPE.to_string(),
                    id.as_string(),
                    aggregate.version(),
                )
                .into())
            }
            Err(e) => Err(Self::map_es_error(e)),
        }
    }

    async fn delete(&self, id: &PersonId, expected_version: u32) -> Result<(), AggregateError> {
        let stream_id = Self::stream_id_for(id);
        match self
            .event_store
            .delete_stream(&stream_id, i64::from(expected_version))
            .await
        {
            Ok(()) => Ok(()),
            Err(EventStoreError::WrongExpectedVersion { expected, actual }) => {
                Err(AggregateVersionConflictException::new(
                    Person::ENTITY_TYPE.to_string(),
                    id.as_string(),
                    i32::try_from(expected).unwrap_or(i32::MAX),
                    i32::try_from(actual).unwrap_or(i32::MAX),
                )
                .into())
            }
            Err(e) => Err(Self::map_es_error(e)),
        }
    }
}

impl PersonRepository for EventStorePersonRepository {}

/// Helper used by query projections to decode a stored person name from created events.
pub fn person_name_from_created_data(data: &[u8]) -> Option<PersonName> {
    serde_json::from_slice::<PersonCreatedEvent>(data)
        .ok()
        .map(|e| e.name().clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::person::Person;
    use crate::PersonName;
    use ddd_4_rust_test::MemoryEventStore;

    #[tokio::test]
    async fn add_and_read_roundtrip() {
        struct AlwaysUnique;
        impl crate::CreatePersonService for AlwaysUnique {
            fn load_person_id_by_name(&self, _: &PersonName) -> Option<PersonId> {
                None
            }
        }
        let store = Arc::new(MemoryEventStore::new());
        let repo = EventStorePersonRepository::new(store);
        let id = PersonId::new();
        let person = Person::create(id, PersonName::new("Mary Jane Watson"), &AlwaysUnique).unwrap();
        repo.add(&person).await.unwrap();
        let loaded = repo.read(&id).await.unwrap();
        assert_eq!(loaded.person_name().as_str(), "Mary Jane Watson");
        assert!(!loaded.is_deleted());
    }
}
