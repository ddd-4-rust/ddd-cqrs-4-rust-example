//! Axum query-side library.

#![allow(missing_docs)]

pub mod controller;
pub mod views;

pub use controller::{router, AppState};
