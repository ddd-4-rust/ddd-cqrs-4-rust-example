//! SQLite-backed [`EventStore`] for cross-process command/query sharing.
//!
//! Used as the default durable store for local demos until an EventStoreDB
//! adapter is available in upstream `ddd-4-rust`.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use ddd_4_rust_esc::{CommonEvent, EventStore, EventStoreError, StreamEventsSlice, StreamId};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::{Row, SqlitePool};
use std::str::FromStr;
use uuid::Uuid;

/// SQLite event store sharing one file between command and query processes.
pub struct SqliteEventStore {
    pool: SqlitePool,
}

impl SqliteEventStore {
    /// Opens (or creates) a SQLite database and ensures schema.
    pub async fn open(database_url: &str) -> Result<Self, EventStoreError> {
        let options = SqliteConnectOptions::from_str(database_url)
            .map_err(|e| EventStoreError::Other(e.to_string()))?
            .create_if_missing(true);
        let pool = SqlitePoolOptions::new()
            .max_connections(5)
            .connect_with(options)
            .await
            .map_err(|e| EventStoreError::Other(e.to_string()))?;
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS events (
                global_pos INTEGER PRIMARY KEY AUTOINCREMENT,
                stream_id TEXT NOT NULL,
                event_number INTEGER NOT NULL,
                event_id TEXT NOT NULL,
                event_type TEXT NOT NULL,
                data BLOB NOT NULL,
                metadata BLOB,
                created TEXT NOT NULL,
                UNIQUE(stream_id, event_number)
            )
            "#,
        )
        .execute(&pool)
        .await
        .map_err(|e| EventStoreError::Other(e.to_string()))?;
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS checkpoints (
                projector TEXT PRIMARY KEY,
                position INTEGER NOT NULL
            )
            "#,
        )
        .execute(&pool)
        .await
        .map_err(|e| EventStoreError::Other(e.to_string()))?;
        Ok(Self { pool })
    }

    /// Returns the underlying pool (for query-side projections).
    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }

    /// Reads / updates a projector checkpoint.
    pub async fn get_checkpoint(&self, projector: &str) -> Result<i64, EventStoreError> {
        let row = sqlx::query("SELECT position FROM checkpoints WHERE projector = ?")
            .bind(projector)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| EventStoreError::Other(e.to_string()))?;
        Ok(row.map(|r| r.get::<i64, _>(0)).unwrap_or(0))
    }

    /// Persists a projector checkpoint.
    pub async fn set_checkpoint(
        &self,
        projector: &str,
        position: i64,
    ) -> Result<(), EventStoreError> {
        sqlx::query(
            r#"
            INSERT INTO checkpoints(projector, position) VALUES(?, ?)
            ON CONFLICT(projector) DO UPDATE SET position = excluded.position
            "#,
        )
        .bind(projector)
        .bind(position)
        .execute(&self.pool)
        .await
        .map_err(|e| EventStoreError::Other(e.to_string()))?;
        Ok(())
    }
}

#[async_trait]
impl EventStore for SqliteEventStore {
    async fn read_stream_events_forward(
        &self,
        stream_id: &StreamId,
        start: i64,
        count: u32,
    ) -> Result<StreamEventsSlice, EventStoreError> {
        let rows = sqlx::query(
            r#"
            SELECT event_number, event_id, event_type, data, metadata, created
            FROM events
            WHERE stream_id = ? AND event_number >= ?
            ORDER BY event_number ASC
            LIMIT ?
            "#,
        )
        .bind(stream_id.as_str())
        .bind(start)
        .bind(i64::from(count))
        .fetch_all(&self.pool)
        .await
        .map_err(|e| EventStoreError::Other(e.to_string()))?;

        if rows.is_empty() && start == 0 {
            // Distinguish empty vs missing: treat missing stream as empty slice
            // (repository maps empty → NotFound for aggregate read).
        }

        let events: Vec<CommonEvent> = rows
            .iter()
            .map(|row| {
                let created_str: String = row.get("created");
                let created = DateTime::parse_from_rfc3339(&created_str)
                    .map(|d| d.with_timezone(&Utc))
                    .unwrap_or_else(|_| Utc::now());
                let event_id = Uuid::parse_str(&row.get::<String, _>("event_id"))
                    .unwrap_or_else(|_| Uuid::nil());
                CommonEvent {
                    event_id,
                    event_type: row.get("event_type"),
                    data: row.get("data"),
                    metadata: row.get("metadata"),
                    created,
                    event_number: row.get("event_number"),
                }
            })
            .collect();

        let last = sqlx::query(
            "SELECT MAX(event_number) as m FROM events WHERE stream_id = ?",
        )
        .bind(stream_id.as_str())
        .fetch_one(&self.pool)
        .await
        .ok()
        .and_then(|r| r.try_get::<Option<i64>, _>("m").ok().flatten());

        let next = events.last().map(|e| e.event_number + 1);
        let is_end = match last {
            Some(m) => events.last().map(|e| e.event_number >= m).unwrap_or(true),
            None => true,
        };

        Ok(StreamEventsSlice {
            events,
            next_event_number: if is_end { None } else { next },
            is_end_of_stream: is_end,
            last_event_number: last,
        })
    }

    async fn append_to_stream(
        &self,
        stream_id: &StreamId,
        expected_version: i64,
        events: Vec<CommonEvent>,
    ) -> Result<(), EventStoreError> {
        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|e| EventStoreError::Other(e.to_string()))?;

        let actual: Option<i64> = sqlx::query_scalar(
            "SELECT MAX(event_number) FROM events WHERE stream_id = ?",
        )
        .bind(stream_id.as_str())
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| EventStoreError::Other(e.to_string()))?;

        let actual_version = actual.unwrap_or(-1);
        if expected_version != -2 && expected_version != actual_version {
            return Err(EventStoreError::WrongExpectedVersion {
                expected: expected_version,
                actual: actual_version,
            });
        }

        for (number, event) in (actual_version + 1..).zip(events) {
            sqlx::query(
                r#"
                INSERT INTO events(stream_id, event_number, event_id, event_type, data, metadata, created)
                VALUES(?, ?, ?, ?, ?, ?, ?)
                "#,
            )
            .bind(stream_id.as_str())
            .bind(number)
            .bind(event.event_id.to_string())
            .bind(&event.event_type)
            .bind(&event.data)
            .bind(&event.metadata)
            .bind(event.created.to_rfc3339())
            .execute(&mut *tx)
            .await
            .map_err(|e| EventStoreError::Other(e.to_string()))?;
        }

        tx.commit()
            .await
            .map_err(|e| EventStoreError::Other(e.to_string()))?;
        Ok(())
    }

    async fn delete_stream(
        &self,
        stream_id: &StreamId,
        expected_version: i64,
    ) -> Result<(), EventStoreError> {
        let actual: Option<i64> = sqlx::query_scalar(
            "SELECT MAX(event_number) FROM events WHERE stream_id = ?",
        )
        .bind(stream_id.as_str())
        .fetch_one(&self.pool)
        .await
        .map_err(|e| EventStoreError::Other(e.to_string()))?;
        let actual_version = actual.unwrap_or(-1);
        if expected_version != actual_version {
            return Err(EventStoreError::WrongExpectedVersion {
                expected: expected_version,
                actual: actual_version,
            });
        }
        sqlx::query("DELETE FROM events WHERE stream_id = ?")
            .bind(stream_id.as_str())
            .execute(&self.pool)
            .await
            .map_err(|e| EventStoreError::Other(e.to_string()))?;
        Ok(())
    }

    async fn read_all_events_forward(
        &self,
        position: i64,
        count: u32,
    ) -> Result<StreamEventsSlice, EventStoreError> {
        // Inclusive cursor aligned with `ViewProjector` / `MemoryEventStore`:
        // `position` is the next `global_pos` to read; after a batch ending at `last`,
        // the projector stores `last + 1` for the following tick.
        let rows = sqlx::query(
            r#"
            SELECT global_pos, event_number, event_id, event_type, data, metadata, created
            FROM events
            WHERE global_pos >= ?
            ORDER BY global_pos ASC
            LIMIT ?
            "#,
        )
        .bind(position.max(0))
        .bind(i64::from(count))
        .fetch_all(&self.pool)
        .await
        .map_err(|e| EventStoreError::Other(e.to_string()))?;

        let events: Vec<CommonEvent> = rows
            .iter()
            .map(|row| {
                let created_str: String = row.get("created");
                let created = DateTime::parse_from_rfc3339(&created_str)
                    .map(|d| d.with_timezone(&Utc))
                    .unwrap_or_else(|_| Utc::now());
                let event_id = Uuid::parse_str(&row.get::<String, _>("event_id"))
                    .unwrap_or_else(|_| Uuid::nil());
                CommonEvent {
                    event_id,
                    event_type: row.get("event_type"),
                    data: row.get("data"),
                    metadata: row.get("metadata"),
                    created,
                    // Use global_pos as event_number for all-stream reads
                    event_number: row.get("global_pos"),
                }
            })
            .collect();

        let last_pos = events.last().map(|e| e.event_number);
        Ok(StreamEventsSlice {
            next_event_number: last_pos.map(|p| p + 1),
            is_end_of_stream: events.len() < count as usize,
            last_event_number: last_pos,
            events,
        })
    }
}
