//! Person name value object.
//!
//! 1:1 translation of `org.fuin.cqrs4j.example.spring.shared.PersonName`.

use serde::{Deserialize, Serialize};

/// Person name value object (max 100 chars).
///
/// Java: `PersonName extends AbstractStringValueObject`
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PersonName(String);

impl PersonName {
    pub const MAX_LENGTH: usize = 100;

    /// Creates a new PersonName.
    ///
    /// # Panics
    /// Panics if the name is empty or longer than 100 characters.
    pub fn new(name: impl Into<String>) -> Self {
        let name = name.into();
        assert!(!name.is_empty(), "PersonName must not be empty");
        assert!(
            name.len() <= Self::MAX_LENGTH,
            "PersonName must not exceed {} characters",
            Self::MAX_LENGTH
        );
        Self(name)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for PersonName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
