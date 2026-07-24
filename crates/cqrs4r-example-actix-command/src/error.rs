//! Actix command error mapping.

use actix_web::http::StatusCode;
use actix_web::{HttpResponse, ResponseError};
use cqrs4r_example_core::{ExampleError, SimpleResult};
use std::fmt;

/// Actix response error wrapper.
#[derive(Debug)]
pub struct ApiError(pub ExampleError);

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<ExampleError> for ApiError {
    fn from(value: ExampleError) -> Self {
        Self(value)
    }
}

impl ResponseError for ApiError {
    fn status_code(&self) -> StatusCode {
        match &self.0 {
            ExampleError::Validation(_) => StatusCode::BAD_REQUEST,
            ExampleError::NotFound(_) => StatusCode::NOT_FOUND,
            ExampleError::Gone(_) => StatusCode::GONE,
            ExampleError::Conflict(_) => StatusCode::CONFLICT,
            ExampleError::Other(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn error_response(&self) -> HttpResponse {
        HttpResponse::build(self.status_code()).json(SimpleResult::error(
            self.0.code(),
            self.0.to_string(),
        ))
    }
}
