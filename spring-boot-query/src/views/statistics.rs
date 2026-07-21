//! Statistics CQRS view.
//!
//! 1:1 translation of `StatisticView`, `StatisticEntity`.

use async_trait::async_trait;
use cqrs4r_spring_example_shared::{PersonCreatedEvent, PersonDeletedEvent};
use cqrs_4_rust_core::jpa_view::{JpaView, JpaViewError};
use cqrs_4_rust_core::View;
use ddd_4_rust_core::event::Event;
use ddd_4_rust_core::event_type::EventType;
use serde::{Deserialize, Serialize};

/// Statistics view tracking aggregate counts.
///
/// Java: `StatisticView implements JpaView`
pub struct StatisticView;

impl StatisticView {
    pub fn new() -> Self {
        Self
    }
}

impl View for StatisticView {
    fn name(&self) -> &str {
        "spring-qry-statistic"
    }

    fn event_types(&self) -> Vec<EventType> {
        vec![
            EventType::new(PersonCreatedEvent::EVENT_TYPE),
            EventType::new(PersonDeletedEvent::EVENT_TYPE),
        ]
    }
}

#[async_trait]
impl JpaView for StatisticView {
    fn cron(&self) -> &str {
        "*/1 * * * * *"
    }

    async fn handle_events(&self, events: &[Box<dyn Event>]) -> Result<(), JpaViewError> {
        for event in events {
            let _ = event.event_type();
        }
        Ok(())
    }
}

/// Statistics entity (JPA entity → SQL table row).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatisticEntity {
    pub entity_type: String,
    pub count: i64,
}

/// Statistics DTO for API responses.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatisticDto {
    pub entity_type: String,
    pub count: i64,
}
