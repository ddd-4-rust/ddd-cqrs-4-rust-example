//! Axum command-side library (router + error mapping).

#![allow(missing_docs)]

pub mod controller;
pub mod error;

pub use controller::{router, AlwaysUnique, AppState};
pub use error::ApiError;
