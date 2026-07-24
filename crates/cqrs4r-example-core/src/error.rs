//! Unified example-level errors.
//!
//! Maps domain / aggregate failures to HTTP-facing codes (axum/actix mappers).

use crate::domain::person::PersonError;
use crate::DuplicatePersonNameException;
use ddd_4_rust_core::AggregateError;
use thiserror::Error;

/// Application / domain error used across command and query sides.
#[derive(Debug, Error)]
pub enum ExampleError {
    /// Bean validation / precondition failure (HTTP 400).
    #[error("validation failed: {0}")]
    Validation(String),
    /// Aggregate not found (HTTP 404).
    #[error("aggregate not found: {0}")]
    NotFound(String),
    /// Aggregate already deleted (HTTP 410).
    #[error("aggregate deleted: {0}")]
    Gone(String),
    /// Duplicate name or aggregate already exists (HTTP 409).
    #[error("conflict: {0}")]
    Conflict(String),
    /// Unexpected infrastructure / aggregate error (HTTP 500).
    #[error(transparent)]
    Other(AggregateError),
}

impl ExampleError {
    /// Stable machine-readable code aligned with Java `GlobalExceptionHandler`.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Validation(_) => "VALIDATION",
            Self::NotFound(_) => "DDD4J-AGGREGATE_NOT_FOUND",
            Self::Gone(_) => "DDD4J-AGGREGATE_DELETED",
            Self::Conflict(_) => "DUPLICATE_PERSON_NAME",
            Self::Other(_) => "INTERNAL_ERROR",
        }
    }
}

impl From<DuplicatePersonNameException> for ExampleError {
    /// Maps duplicate-name domain exception to conflict.
    fn from(value: DuplicatePersonNameException) -> Self {
        Self::Conflict(value.to_string())
    }
}

impl From<PersonError> for ExampleError {
    /// Maps person aggregate failures to HTTP-oriented errors.
    fn from(value: PersonError) -> Self {
        match value {
            PersonError::DuplicateName(e) => Self::from(e),
            PersonError::Deleted(e) => Self::Gone(e.to_string()),
            PersonError::Event(e) => Self::Validation(e.to_string()),
            PersonError::Aggregate(e) => Self::from(e),
        }
    }
}

impl From<AggregateError> for ExampleError {
    /// Classifies aggregate errors into HTTP-oriented variants when possible.
    fn from(value: AggregateError) -> Self {
        let msg = value.to_string();
        let lower = msg.to_lowercase();
        if lower.contains("not found") {
            Self::NotFound(msg)
        } else if lower.contains("deleted") {
            Self::Gone(msg)
        } else if lower.contains("already exists") || lower.contains("version conflict") {
            Self::Conflict(msg)
        } else {
            Self::Other(value)
        }
    }
}
