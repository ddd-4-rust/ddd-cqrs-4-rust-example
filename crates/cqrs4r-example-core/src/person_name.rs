//! Person name value object.
//!
//! 1:1 translation of `org.fuin.cqrs4j.example.spring.shared.PersonName`.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Validation failures for [`PersonName`].
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum PersonNameError {
    /// Name was empty.
    #[error("PersonName must not be empty")]
    Empty,
    /// Name exceeded max length.
    #[error("PersonName must not exceed {max} characters, got {actual}")]
    TooLong {
        /// Maximum allowed length.
        max: usize,
        /// Actual length.
        actual: usize,
    },
}

/// Person name value object (max 100 chars).
///
/// Java: `PersonName extends AbstractStringValueObject`
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PersonName(String);

impl PersonName {
    /// Maximum length of the person name.
    pub const MAX_LENGTH: usize = 100;

    /// Creates a new PersonName after validation.
    pub fn try_new(name: impl Into<String>) -> Result<Self, PersonNameError> {
        let name = name.into();
        if name.is_empty() {
            return Err(PersonNameError::Empty);
        }
        if name.len() > Self::MAX_LENGTH {
            return Err(PersonNameError::TooLong {
                max: Self::MAX_LENGTH,
                actual: name.len(),
            });
        }
        Ok(Self(name))
    }

    /// Creates a new PersonName.
    ///
    /// # Panics
    /// Panics if the name is empty or longer than 100 characters.
    pub fn new(name: impl Into<String>) -> Self {
        Self::try_new(name).expect("invalid PersonName")
    }

    /// Returns the underlying string.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for PersonName {
    /// Displays the name string.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_name() {
        let name = PersonName::try_new("Peter Parker").unwrap();
        assert_eq!(name.as_str(), "Peter Parker");
    }

    #[test]
    fn rejects_empty() {
        assert!(matches!(
            PersonName::try_new(""),
            Err(PersonNameError::Empty)
        ));
    }
}
