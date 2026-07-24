//! HTTP error mapping for axum command side.
//!
//! Aligns with Java `GlobalExceptionHandler` status codes.

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use cqrs4r_example_core::{ExampleError, SimpleResult};

/// Maps [`ExampleError`] to HTTP status + SimpleResult JSON.
pub struct ApiError(pub ExampleError);

impl From<ExampleError> for ApiError {
    fn from(value: ExampleError) -> Self {
        Self(value)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = match &self.0 {
            ExampleError::Validation(_) => StatusCode::BAD_REQUEST,
            ExampleError::NotFound(_) => StatusCode::NOT_FOUND,
            ExampleError::Gone(_) => StatusCode::GONE,
            ExampleError::Conflict(_) => StatusCode::CONFLICT,
            ExampleError::Other(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };
        let body = SimpleResult::error(self.0.code(), self.0.to_string());
        (status, Json(body)).into_response()
    }
}
