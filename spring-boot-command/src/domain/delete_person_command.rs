//! Delete person command.
//!
//! 1:1 translation of `DeletePersonCommand`.

use cqrs4r_spring_example_shared::PersonId;
use cqrs_4_rust_core::Command;
use cqrs_4_rust_jackson::AbstractAggregateCommand;
use chrono::{DateTime, Utc};
use ddd_4_rust_core::{AggregateVersion, DomainEvent, EntityId, EntityIdPath, Event, EventId, EventType};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Command to delete a person.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeletePersonCommand {
    #[serde(flatten)]
    base: AbstractAggregateCommand,
}

impl DeletePersonCommand {
    pub const CMD_TYPE: &str = "DeletePersonCommand";

    pub fn new(person_id: PersonId, aggregate_version: Option<AggregateVersion>) -> Self {
        let ids: Vec<Arc<dyn EntityId>> = vec![Arc::new(person_id.clone())];
        let entity_id_path = EntityIdPath::new(ids);
        Self {
            base: AbstractAggregateCommand::new_now(
                EventType::new(Self::CMD_TYPE),
                entity_id_path,
                aggregate_version,
                person_id.to_string(),
            ),
        }
    }
}

impl Event for DeletePersonCommand {
    fn event_id(&self) -> &EventId { self.base.event_id() }
    fn event_type(&self) -> &EventType { self.base.event_type() }
    fn event_timestamp(&self) -> &DateTime<Utc> { self.base.event_timestamp() }
    fn correlation_id(&self) -> Option<&EventId> { self.base.correlation_id() }
    fn causation_id(&self) -> Option<&EventId> { self.base.causation_id() }
}

impl Command for DeletePersonCommand {}
