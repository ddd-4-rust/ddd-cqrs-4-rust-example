//! Duplicate person name domain exception.
//!
//! 1:1 translation of `DuplicatePersonNameException`.

use crate::{PersonId, PersonName};
use thiserror::Error;

/// Thrown when attempting to create a person with a name that already exists.
#[derive(Debug, Error)]
#[error("Duplicate person name '{name}' already used by {other_id}")]
pub struct DuplicatePersonNameException {
    /// Identifier of the other person that already owns the name.
    other_id: PersonId,
    /// Conflicting name.
    name: PersonName,
}

impl DuplicatePersonNameException {
    /// Creates a new duplicate-name exception.
    pub fn new(other_id: PersonId, name: PersonName) -> Self {
        Self { other_id, name }
    }

    /// Returns the other person's id.
    pub fn other_id(&self) -> PersonId {
        self.other_id
    }

    /// Returns the conflicting name.
    pub fn name(&self) -> &PersonName {
        &self.name
    }
}
