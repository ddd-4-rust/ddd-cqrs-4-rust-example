//! Person aggregate root identifier.
//!
//! 1:1 translation of `org.fuin.cqrs4j.example.spring.shared.PersonId`.

use ddd_4_rust_core::{AggregateRootId, AggregateRootUuid, EntityId, EntityType, StringBasedEntityType};
use serde::{Deserialize, Serialize};
use std::fmt;
use uuid::Uuid;

/// The entity type constant for Person.
pub const PERSON_TYPE: &str = "PERSON";

/// Person aggregate root identifier (UUID-based).
///
/// Java: `PersonId extends AggregateRootUuid`
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PersonId {
    entity_type: StringBasedEntityType,
    uuid: Uuid,
}

impl PersonId {
    /// Creates a new random PersonId.
    pub fn new() -> Self {
        Self {
            entity_type: StringBasedEntityType::new(PERSON_TYPE),
            uuid: Uuid::new_v4(),
        }
    }

    /// Creates a PersonId from a UUID string.
    pub fn value_of(value: &str) -> Option<Self> {
        Uuid::parse_str(value).ok().map(|uuid| Self {
            entity_type: StringBasedEntityType::new(PERSON_TYPE),
            uuid,
        })
    }

    /// Returns the underlying UUID.
    pub fn as_uuid(&self) -> &Uuid {
        &self.uuid
    }
}

impl fmt::Display for PersonId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.uuid)
    }
}

impl EntityId for PersonId {
    fn entity_type(&self) -> &dyn EntityType {
        &self.entity_type
    }

    fn as_string(&self) -> String {
        self.uuid.to_string()
    }

    fn as_typed_string(&self) -> String {
        format!("{} {}", PERSON_TYPE, self.uuid)
    }
}

impl AggregateRootId for PersonId {}
