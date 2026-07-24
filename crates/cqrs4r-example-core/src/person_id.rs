//! Person aggregate root identifier.
//!
//! 1:1 translation of `org.fuin.cqrs4j.example.spring.shared.PersonId`.

use ddd_4_rust_core::{AggregateRootId, EntityId, EntityType};
use serde::{Deserialize, Serialize};
use std::fmt;
use uuid::Uuid;

/// Entity type string for Person (Java `PersonId.TYPE`).
pub const PERSON_TYPE: &str = "PERSON";

/// Static entity type for [`PersonId`].
struct PersonEntityType;

impl fmt::Display for PersonEntityType {
    /// Formats the entity type name.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(PERSON_TYPE)
    }
}

impl EntityType for PersonEntityType {
    /// Returns the stable type name.
    fn as_string(&self) -> &'static str {
        PERSON_TYPE
    }
}

static PERSON_ENTITY_TYPE: PersonEntityType = PersonEntityType;

/// Person aggregate root identifier (UUID-based).
///
/// Java: `PersonId extends AggregateRootUuid`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PersonId(Uuid);

impl PersonId {
    /// Creates a new random PersonId.
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    /// Creates a PersonId from a UUID.
    pub const fn from_uuid(uuid: Uuid) -> Self {
        Self(uuid)
    }

    /// Creates a PersonId from a UUID string.
    pub fn value_of(value: &str) -> Option<Self> {
        Uuid::parse_str(value).ok().map(Self)
    }

    /// Parses `PERSON <uuid>` typed string (entity-id-path entry).
    pub fn from_typed_string(value: &str) -> Option<Self> {
        let value = value.trim();
        if let Some(rest) = value.strip_prefix(PERSON_TYPE) {
            let id = rest.trim();
            return Self::value_of(id);
        }
        Self::value_of(value)
    }

    /// Returns the underlying UUID.
    pub const fn as_uuid(&self) -> &Uuid {
        &self.0
    }
}

impl Default for PersonId {
    /// Creates a random PersonId.
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for PersonId {
    /// Displays the UUID only (Java `toString()`).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl EntityId for PersonId {
    /// Returns the Person entity type.
    fn entity_type(&self) -> &dyn EntityType {
        &PERSON_ENTITY_TYPE
    }

    /// Returns the UUID string.
    fn as_string(&self) -> String {
        self.0.to_string()
    }
}

impl AggregateRootId for PersonId {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn value_of_roundtrip() {
        let id = PersonId::new();
        let parsed = PersonId::value_of(&id.to_string()).expect("parse");
        assert_eq!(id, parsed);
        assert_eq!(parsed.as_typed_string(), format!("PERSON {id}"));
    }

    #[test]
    fn from_typed_string() {
        let id = PersonId::from_uuid(Uuid::parse_str("84565d62-115e-4502-b7c9-38ad69c64b05").unwrap());
        let typed = format!("PERSON {id}");
        assert_eq!(PersonId::from_typed_string(&typed), Some(id));
    }
}
