//! Registry decoder for Person domain events stored as JSON in SQLite EventStore.
//!
//! Rebuilds `person_id` from `entity-id-path` because that field is `#[serde(skip)]`.

use crate::{PersonCreatedEvent, PersonDeletedEvent, PersonId};
use cqrs_4_rust_esc::RegistryEventDecoder;
use ddd_4_rust_core::event::Event;
use ddd_4_rust_esc::CommonEvent;

/// Builds a [`RegistryEventDecoder`] for `PersonCreatedEvent` / `PersonDeletedEvent`.
///
/// # Java 对应
///
/// Event Store / JSONB 反序列化后再 `(Event) commonEvent.getData()`；
/// Rust 侧显式注册类型名 → 反序列化闭包。
#[must_use]
pub fn person_event_decoder() -> RegistryEventDecoder {
    let mut decoder = RegistryEventDecoder::new();
    decoder.register_str(PersonCreatedEvent::EVENT_TYPE, decode_person_created);
    decoder.register_str(PersonDeletedEvent::EVENT_TYPE, decode_person_deleted);
    decoder
}

/// Decodes a stored person-created payload into a domain event.
fn decode_person_created(common: &CommonEvent) -> Result<Box<dyn Event>, String> {
    let e: PersonCreatedEvent =
        serde_json::from_slice(&common.data).map_err(|err| err.to_string())?;
    let id = PersonId::from_typed_string(&e.path().as_base_type()).unwrap_or_else(|| e.person_id());
    let rebuilt = PersonCreatedEvent::new(id, e.name().clone(), e.version())
        .map_err(|err| err.to_string())?;
    Ok(Box::new(rebuilt))
}

/// Decodes a stored person-deleted payload into a domain event.
fn decode_person_deleted(common: &CommonEvent) -> Result<Box<dyn Event>, String> {
    let e: PersonDeletedEvent =
        serde_json::from_slice(&common.data).map_err(|err| err.to_string())?;
    let id = PersonId::from_typed_string(&e.path().as_base_type()).unwrap_or_else(|| e.person_id());
    let rebuilt = PersonDeletedEvent::new(id, e.name().cloned(), e.version())
        .map_err(|err| err.to_string())?;
    Ok(Box::new(rebuilt))
}
