//! Actix command-side library.

#![allow(missing_docs)]

pub mod controller;
pub mod error;

pub use controller::{configure, AlwaysUnique, AppState};
pub use error::ApiError;
