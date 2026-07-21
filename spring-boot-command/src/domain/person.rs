//! Person aggregate root.
//!
//! 1:1 translation of `org.fuin.cqrs4j.example.spring.command.domain.Person`.

use cqrs4r_spring_example_shared::{PersonCreatedEvent, PersonDeletedEvent, PersonId, PersonName};
use ddd_4_rust_core::abstract_aggregate_root::{AbstractAggregateRoot, ApplyEventHandler};
use ddd_4_rust_core::domain_event::DomainEvent;
use ddd_4_rust_core::entity::Entity;
use ddd_4_rust_core::entity_id::EntityId;
use ddd_4_rust_core::entity_type::EntityType;
use ddd_4_rust_core::entity_type::StringBasedEntityType;
use ddd_4_rust_core::AggregateRoot;
use crate::domain::duplicate_person_name_exception::DuplicatePersonNameException;

/// Person aggregate root with event sourcing.
///
/// Java: `Person extends AbstractAggregateRoot<PersonId>`
pub struct Person {
    version: i32,
    uncommitted_changes: Vec<Box<dyn DomainEvent<dyn EntityId>>>,
    id: PersonId,
    name: PersonName,
    deleted: bool,
    entity_type: StringBasedEntityType,
}

impl Person {
    pub const ENTITY_TYPE: &str = "PERSON";

    /// Creates a new person, publishing PersonCreatedEvent.
    pub fn create(
        id: PersonId,
        name: PersonName,
        unique_name_check: impl Fn(&PersonName) -> bool,
    ) -> Result<Self, DuplicatePersonNameException> {
        if !unique_name_check(&name) {
            return Err(DuplicatePersonNameException::new(name.as_str()));
        }
        let mut person = Self {
            version: -1,
            uncommitted_changes: Vec::new(),
            id,
            name,
            deleted: false,
            entity_type: StringBasedEntityType::new(Self::ENTITY_TYPE),
        };
        // Apply creation event internally
        person.uncommitted_changes.push(Box::new(PersonCreatedEvent::new(
            person.id.clone(),
            person.name.clone(),
            None,
        )));
        Ok(person)
    }

    /// Deletes this person.
    pub fn delete(&mut self) {
        if self.deleted {
            return;
        }
        self.uncommitted_changes.push(Box::new(PersonDeletedEvent::new(
            self.id.clone(),
            None,
        )));
        self.deleted = true;
    }

    pub fn person_id(&self) -> &PersonId {
        &self.id
    }

    pub fn person_name(&self) -> &PersonName {
        &self.name
    }

    pub fn is_deleted(&self) -> bool {
        self.deleted
    }
}

impl Entity<PersonId> for Person {
    fn entity_type(&self) -> &dyn EntityType {
        &self.entity_type
    }

    fn id(&self) -> &PersonId {
        &self.id
    }
}

impl ApplyEventHandler for Person {
    fn try_apply_event(&mut self, event: &dyn DomainEvent<dyn EntityId>) -> bool {
        // Manual dispatch by event type name
        match event.event_type().as_str() {
            PersonCreatedEvent::EVENT_TYPE => {
                if let Some(e) = (event as &dyn std::any::Any).downcast_ref::<PersonCreatedEvent>() {
                    self.name = e.name().clone();
                    return true;
                }
                false
            }
            PersonDeletedEvent::EVENT_TYPE => {
                self.deleted = true;
                true
            }
            _ => false,
        }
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

    fn load_from_history(&mut self, history: &[Box<dyn DomainEvent<dyn EntityId>>]) {
        for event in history {
            if self.try_apply_event(event.as_ref()) {
                self.version += 1;
            }
        }
    }

    fn apply(&mut self, event: Box<dyn DomainEvent<dyn EntityId>>) {
        if self.try_apply_event(event.as_ref()) {
            self.uncommitted_changes.push(event);
        }
    }
}
