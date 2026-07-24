//! Local downcast helpers for domain events (`Event: Any`).

use ddd_4_rust_core::{DomainEvent, EntityId, Event};
use std::any::Any;

/// Downcasts a domain event trait object to a concrete event type.
pub fn downcast_domain_event<T: Event + 'static>(
    event: &dyn DomainEvent<dyn EntityId>,
) -> Option<&T> {
    let as_event: &dyn Event = event;
    (as_event as &dyn Any).downcast_ref::<T>()
}
