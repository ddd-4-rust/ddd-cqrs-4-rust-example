//! Create person command.
//!
//! 1:1 translation of `CreatePersonCommand extends AbstractAggregateCommand<PersonId, PersonId>`.

use cqrs4r_spring_example_shared::{PersonId, PersonName};
use cqrs_4_rust_core::Command;
use cqrs_4_rust_jackson::AbstractAggregateCommand;
use chrono::{DateTime, Utc};
use ddd_4_rust_core::{
    AggregateVersion, DomainEvent, EntityId, EntityIdPath, Event, EventId, EventType,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Command to create a new person.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatePersonCommand {
    #[serde(flatten)]
    base: AbstractAggregateCommand,
    name: PersonName,
}

impl CreatePersonCommand {
    pub const CMD_TYPE: &str = "CreatePersonCommand";

    pub fn new(person_id: PersonId, name: PersonName) -> Self {
        let ids: Vec<Arc<dyn EntityId>> = vec![Arc::new(person_id.clone())];
        let entity_id_path = EntityIdPath::new(ids);
        Self {
            base: AbstractAggregateCommand::new_now(
                EventType::new(Self::CMD_TYPE),
                entity_id_path,
                None,
                person_id.to_string(),
            ),
            name,
        }
    }

    pub fn name(&self) -> &PersonName {
        &self.name
    }

    pub fn person_id(&self) -> PersonId {
        PersonId::value_of(self.base.aggregate_root_id()).unwrap_or_else(PersonId::new)
    }
}

impl Event for CreatePersonCommand {
    fn event_id(&self) -> &EventId { self.base.event_id() }
    fn event_type(&self) -> &EventType { self.base.event_type() }
    fn event_timestamp(&self) -> &DateTime<Utc> { self.base.event_timestamp() }
    fn correlation_id(&self) -> Option<&EventId> { self.base.correlation_id() }
    fn causation_id(&self) -> Option<&EventId> { self.base.causation_id() }
}

impl Command for CreatePersonCommand {}
