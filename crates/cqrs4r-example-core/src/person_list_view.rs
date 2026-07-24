//! Person list [`JpaView`] projected from the event store into SQLite read models.
//!
//! # Java 对应
//!
//! `org.fuin.cqrs4j.example.spring.query.views.personlist.PersonListView`
//! （Quarkus example 同职责；名称经构造参数区分 axum/actix）。

use crate::{
    apply_person_created, apply_person_deleted, PersonCreatedEvent, PersonDeletedEvent,
};
use async_trait::async_trait;
use cqrs_4_rust_core::{JpaView, JpaViewError, View};
use ddd_4_rust_core::event::Event;
use ddd_4_rust_core::EventType;
use sqlx::SqlitePool;
use std::any::Any;

/// Projects `PersonCreated` / `PersonDeleted` into `person_list` (+ statistics).
///
/// # Java 对应
///
/// `PersonListView` + `PersonCreatedEventHandler` / `PersonDeletedEventHandler`
/// （经 `SimpleJpaEventDispatcher` 分发）。
pub struct PersonListView {
    /// Unique view name (Java `getName()`), e.g. `axum-qry-personlist`.
    name: String,
    /// CRON with seconds field for `tokio-cron-scheduler` (Java `* * * * * *`).
    cron: String,
    /// Query-side SQLite pool used inside `handle_events`.
    pool: SqlitePool,
}

impl PersonListView {
    /// Creates a person-list view bound to the query database.
    ///
    /// # Java 对应
    ///
    /// `PersonListView()` + Spring/Quarkus 注入的 `EntityManager`；
    /// Rust 将连接持有在视图自身。
    #[must_use]
    pub fn new(name: impl Into<String>, pool: SqlitePool) -> Self {
        Self {
            name: name.into(),
            // Java PersonListView.getCron(): every second
            cron: "* * * * * *".to_owned(),
            pool,
        }
    }
}

impl View for PersonListView {
    /// Returns the unique name of this view (Java `getName()`).
    fn name(&self) -> &str {
        &self.name
    }

    /// Subscribed event types (Java `getEventTypes()`).
    fn event_types(&self) -> Vec<EventType> {
        vec![
            EventType::new(PersonCreatedEvent::EVENT_TYPE).expect("valid type"),
            EventType::new(PersonDeletedEvent::EVENT_TYPE).expect("valid type"),
        ]
    }
}

#[async_trait]
impl JpaView for PersonListView {
    /// CRON schedule (Java `getCron()`).
    fn cron(&self) -> &str {
        &self.cron
    }

    /// Applies a decoded event batch to the read model (Java `handleEvents`).
    async fn handle_events(&self, events: &[Box<dyn Event>]) -> Result<(), JpaViewError> {
        for event in events {
            let any = event.as_ref() as &dyn Any;
            if let Some(created) = any.downcast_ref::<PersonCreatedEvent>() {
                apply_person_created(&self.pool, created)
                    .await
                    .map_err(|e| JpaViewError::Database(e.to_string()))?;
            } else if let Some(deleted) = any.downcast_ref::<PersonDeletedEvent>() {
                apply_person_deleted(&self.pool, deleted)
                    .await
                    .map_err(|e| JpaViewError::Database(e.to_string()))?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        list_persons, list_statistics, migrate_query_schema, person_event_decoder, PersonId,
        PersonName, SqliteEventStore, SqliteProjectionService,
    };
    use cqrs_4_rust_core::JpaView;
    use cqrs_4_rust_esc::{ManagedView, MemoryProjectionAdmin, ViewProjector};
    use ddd_4_rust_core::AggregateVersion;
    use ddd_4_rust_esc::{CommonEvent, EventStore, StreamId};
    use sqlx::sqlite::SqlitePoolOptions;
    use std::sync::Arc;
    use uuid::Uuid;

    /// Smoke: ViewProjector applies PersonCreated into the SQLite read model.
    #[tokio::test]
    async fn projects_person_created_into_read_model() {
        let event_store = Arc::new(
            SqliteEventStore::open("sqlite::memory:")
                .await
                .expect("event store"),
        );
        let query_pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("query pool");
        migrate_query_schema(&query_pool)
            .await
            .expect("migrate");

        let person_id = PersonId::new();
        let created = PersonCreatedEvent::new(
            person_id,
            PersonName::new("Peter Parker"),
            Some(AggregateVersion::new(0)),
        )
        .expect("event");
        let data = serde_json::to_vec(&created).expect("json");
        event_store
            .append_to_stream(
                &StreamId::new(format!("Person-{}", person_id)),
                -1,
                vec![CommonEvent {
                    event_id: Uuid::new_v4(),
                    event_type: PersonCreatedEvent::EVENT_TYPE.to_owned(),
                    data,
                    metadata: None,
                    created: *created.event_timestamp(),
                    event_number: 0,
                }],
            )
            .await
            .expect("append");

        let view: Arc<dyn JpaView> =
            Arc::new(PersonListView::new("test-qry-personlist", query_pool.clone()));
        let managed = ManagedView::new(view);
        let projector = ViewProjector::new(
            event_store,
            Arc::new(MemoryProjectionAdmin::new()),
            Arc::new(SqliteProjectionService::new(query_pool.clone())),
            Arc::new(person_event_decoder()),
        );

        let applied = projector.tick(&managed).await.expect("tick");
        assert_eq!(applied, 1);

        let persons = list_persons(&query_pool).await.expect("list");
        assert_eq!(persons.len(), 1);
        assert_eq!(persons[0].name, "Peter Parker");

        let stats = list_statistics(&query_pool).await.expect("stats");
        assert_eq!(stats[0].count, 1);

        let applied_again = projector.tick(&managed).await.expect("second tick");
        assert_eq!(applied_again, 0);
        let stats_again = list_statistics(&query_pool).await.expect("stats");
        assert_eq!(stats_again[0].count, 1);
    }
}
