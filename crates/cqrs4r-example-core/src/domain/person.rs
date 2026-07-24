//! Person aggregate root.
//!
//! 1:1 translation of `org.fuin.cqrs4j.example.spring.command.domain.Person`.

use crate::person_created_event::PersonEventError;
use crate::{
    DuplicatePersonNameException, PersonCreatedEvent, PersonDeletedEvent, PersonId, PersonName,
};
use ddd_4_rust_core::{
    AggregateDeletedException, AggregateError, AggregateRoot, DomainEvent, Entity, EntityId,
    EntityType,
};
use std::fmt;

/// Service used by [`Person::create`] to enforce unique names.
pub trait CreatePersonService {
    /// Loads the person id for a given name, if any.
    fn load_person_id_by_name(&self, name: &PersonName) -> Option<PersonId>;
}

impl<F> CreatePersonService for F
where
    F: for<'a> Fn(&'a PersonName) -> Option<PersonId>,
{
    fn load_person_id_by_name(&self, name: &PersonName) -> Option<PersonId> {
        self(name)
    }
}

/// Failures while mutating a Person aggregate.
#[derive(Debug, thiserror::Error)]
pub enum PersonError {
    /// Duplicate name rule violated.
    #[error(transparent)]
    DuplicateName(#[from] DuplicatePersonNameException),
    /// Aggregate already deleted.
    #[error(transparent)]
    Deleted(#[from] AggregateDeletedException),
    /// Event construction failed.
    #[error(transparent)]
    Event(#[from] PersonEventError),
    /// Generic aggregate error.
    #[error(transparent)]
    Aggregate(#[from] AggregateError),
}

/// Static entity type for Person aggregates.
struct PersonAggregateType;

impl fmt::Display for PersonAggregateType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(PersonId::TYPE_STR)
    }
}

impl EntityType for PersonAggregateType {
    fn as_string(&self) -> &'static str {
        // PERSON_TYPE constant lives on person_id module
        crate::person_id::PERSON_TYPE
    }
}

static PERSON_AGGREGATE_TYPE: PersonAggregateType = PersonAggregateType;

impl PersonId {
    /// Type string alias used by aggregate helpers.
    pub const TYPE_STR: &str = crate::person_id::PERSON_TYPE;
}

/// Person aggregate root with event sourcing.
///
/// Java: `Person extends AbstractAggregateRoot<PersonId>`
pub struct Person {
    version: i32,
    uncommitted_changes: Vec<Box<dyn DomainEvent<dyn EntityId>>>,
    id: PersonId,
    name: PersonName,
    deleted: bool,
}

impl Person {
    /// Aggregate type name used in stream ids (`PERSON-<uuid>`).
    pub const ENTITY_TYPE: &str = crate::person_id::PERSON_TYPE;

    /// Empty aggregate required by repository factories.
    pub fn empty() -> Self {
        Self {
            version: -1,
            uncommitted_changes: Vec::new(),
            id: PersonId::from_uuid(uuid::Uuid::nil()),
            name: PersonName::new("."),
            deleted: false,
        }
    }

    /// Creates a new person, publishing [`PersonCreatedEvent`].
    pub fn create(
        id: PersonId,
        name: PersonName,
        service: &dyn CreatePersonService,
    ) -> Result<Self, PersonError> {
        if let Some(other_id) = service.load_person_id_by_name(&name) {
            return Err(DuplicatePersonNameException::new(other_id, name).into());
        }

        let mut person = Self {
            version: -1,
            uncommitted_changes: Vec::new(),
            id,
            name: name.clone(),
            deleted: false,
        };
        let event = PersonCreatedEvent::new(id, name, Some(person.next_apply_version()))?;
        person.apply(Box::new(event))?;
        Ok(person)
    }

    /// Soft-deletes this person (emits deleted event; does not purge the stream).
    pub fn delete(&mut self) -> Result<(), PersonError> {
        if self.deleted {
            return Err(AggregateDeletedException::new(
                Self::ENTITY_TYPE.to_string(),
                self.id.to_string(),
            )
            .into());
        }
        let event = PersonDeletedEvent::new(
            self.id,
            Some(self.name.clone()),
            Some(self.next_apply_version()),
        )?;
        self.apply(Box::new(event))?;
        Ok(())
    }

    /// Returns the person id.
    pub fn person_id(&self) -> PersonId {
        self.id
    }

    /// Returns the person name.
    pub fn person_name(&self) -> &PersonName {
        &self.name
    }

    /// Returns whether the person is soft-deleted.
    pub fn is_deleted(&self) -> bool {
        self.deleted
    }

    /// Applies a historic or new event to state (without version bump for uncommitted).
    fn apply_state(&mut self, event: &dyn DomainEvent<dyn EntityId>) -> Result<bool, AggregateError> {
        use crate::downcast::downcast_domain_event;
        match event.event_type().as_str() {
            PersonCreatedEvent::EVENT_TYPE => {
                if let Some(e) = downcast_domain_event::<PersonCreatedEvent>(event) {
                    self.id = e.person_id();
                    self.name = e.name().clone();
                    return Ok(true);
                }
                Ok(false)
            }
            PersonDeletedEvent::EVENT_TYPE => {
                self.deleted = true;
                Ok(true)
            }
            _ => Ok(false),
        }
    }
}

impl Entity<PersonId> for Person {
    fn entity_type(&self) -> &dyn EntityType {
        &PERSON_AGGREGATE_TYPE
    }

    fn id(&self) -> &PersonId {
        &self.id
    }
}

impl AggregateRoot<PersonId> for Person {
    fn uncommitted_changes(&self) -> &[Box<dyn DomainEvent<dyn EntityId>>] {
        &self.uncommitted_changes
    }

    fn mark_changes_as_committed(&mut self) {
        self.version = self.next_version();
        self.uncommitted_changes.clear();
    }

    fn version(&self) -> i32 {
        self.version
    }

    fn load_from_history(
        &mut self,
        history: &[Box<dyn DomainEvent<dyn EntityId>>],
    ) -> Result<(), AggregateError> {
        for event in history {
            if self.apply_state(event.as_ref())? {
                self.version += 1;
            } else {
                return Err(AggregateError::EventHandlerNotFound {
                    event_type: event.event_type().to_string(),
                });
            }
        }
        Ok(())
    }

    fn apply(&mut self, event: Box<dyn DomainEvent<dyn EntityId>>) -> Result<(), AggregateError> {
        if self.apply_state(event.as_ref())? {
            self.uncommitted_changes.push(event);
            Ok(())
        } else {
            Err(AggregateError::EventHandlerNotFound {
                event_type: event.event_type().to_string(),
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_and_delete() {
        struct AlwaysUnique;
        impl CreatePersonService for AlwaysUnique {
            fn load_person_id_by_name(&self, _: &PersonName) -> Option<PersonId> {
                None
            }
        }
        let id = PersonId::new();
        let name = PersonName::new("Peter Parker");
        let mut person = Person::create(id, name, &AlwaysUnique).unwrap();
        assert!(!person.is_deleted());
        assert_eq!(person.uncommitted_changes().len(), 1);
        person.delete().unwrap();
        assert!(person.is_deleted());
        assert_eq!(person.uncommitted_changes().len(), 2);
        assert!(person.delete().is_err());
    }

    #[test]
    fn duplicate_name() {
        struct Dup;
        impl CreatePersonService for Dup {
            fn load_person_id_by_name(&self, _: &PersonName) -> Option<PersonId> {
                Some(PersonId::new())
            }
        }
        let err = Person::create(PersonId::new(), PersonName::new("X"), &Dup);
        assert!(matches!(err, Err(PersonError::DuplicateName(_))));
    }
}
