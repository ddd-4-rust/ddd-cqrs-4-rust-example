//! SQLite-backed [`ProjectionService`] for query-side view positions.
//!
//! Persists into `projector_checkpoint` (same table as the former hand-rolled loop),
//! keyed by projection stream id (`{view}-{adler32}`).

use async_trait::async_trait;
use cqrs_4_rust_esc::{ProjectionError, ProjectionPosition, ProjectionService};
use sqlx::SqlitePool;

/// Durable projection cursor store for example query binaries.
///
/// # Java 对应
///
/// Spring/Quarkus example 中经 JPA 落库的 `ProjectionService` 实现；
/// 此处用 SQLite `projector_checkpoint` 表代替。
pub struct SqliteProjectionService {
    /// Query-side SQLite pool.
    pool: SqlitePool,
}

impl SqliteProjectionService {
    /// Creates a service bound to the query database pool.
    #[must_use]
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl ProjectionService for SqliteProjectionService {
    /// Resets the stored next-read position to `0`.
    async fn reset_projection_position(&self, stream_id: &str) -> Result<(), ProjectionError> {
        sqlx::query(
            r#"
            INSERT INTO projector_checkpoint(name, position) VALUES(?, 0)
            ON CONFLICT(name) DO UPDATE SET position = 0
            "#,
        )
        .bind(stream_id)
        .execute(&self.pool)
        .await
        .map_err(|e| ProjectionError::Database(e.to_string()))?;
        Ok(())
    }

    /// Reads the next event number to consume (`None` → treat as `0` by ViewProjector).
    async fn read_projection_position(
        &self,
        stream_id: &str,
    ) -> Result<Option<ProjectionPosition>, ProjectionError> {
        let position: Option<i64> = sqlx::query_scalar(
            "SELECT position FROM projector_checkpoint WHERE name = ?",
        )
        .bind(stream_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| ProjectionError::Database(e.to_string()))?;

        Ok(position.map(|next_position| ProjectionPosition {
            stream_id: stream_id.to_owned(),
            next_position,
        }))
    }

    /// Persists the next event number to read on the following tick.
    async fn update_projection_position(
        &self,
        stream_id: &str,
        position: &ProjectionPosition,
    ) -> Result<(), ProjectionError> {
        sqlx::query(
            r#"
            INSERT INTO projector_checkpoint(name, position) VALUES(?, ?)
            ON CONFLICT(name) DO UPDATE SET position = excluded.position
            "#,
        )
        .bind(stream_id)
        .bind(position.next_position)
        .execute(&self.pool)
        .await
        .map_err(|e| ProjectionError::Database(e.to_string()))?;
        Ok(())
    }
}
