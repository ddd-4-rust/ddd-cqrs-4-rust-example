//! Duplicate person name domain exception.
//!
//! 1:1 translation of `DuplicatePersonNameException`.

/// Thrown when attempting to create a person with a name that already exists.
#[derive(Debug, thiserror::Error)]
#[error("Duplicate person name: '{0}'")]
pub struct DuplicatePersonNameException(String);

impl DuplicatePersonNameException {
    pub fn new(name: &str) -> Self {
        Self(name.to_string())
    }

    pub fn name(&self) -> &str {
        &self.0
    }
}
