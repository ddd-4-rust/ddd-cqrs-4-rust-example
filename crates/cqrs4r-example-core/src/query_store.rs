//! Query-side read models and projector helpers (shared by axum/actix).

use crate::{PersonCreatedEvent, PersonDeletedEvent, PersonId};
use sqlx::{Row, SqlitePool};
use thiserror::Error;

/// Query projection errors.
#[derive(Debug, Error)]
pub enum QueryError {
    /// Database failure.
    #[error(transparent)]
    Db(#[from] sqlx::Error),
    /// JSON decode failure.
    #[error(transparent)]
    Json(#[from] serde_json::Error),
}

/// Person list entry DTO (Java `PersonListEntry` / query `Person`).
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PersonListEntry {
    /// Person UUID string.
    pub id: String,
    /// Display name.
    pub name: String,
}

/// Aggregate type statistics row (Java `Statistic`).
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Statistic {
    /// Aggregate type name.
    #[serde(rename = "type")]
    pub type_name: String,
    /// Count of live instances.
    pub count: i64,
}

/// Ensures query schema exists.
pub async fn migrate_query_schema(pool: &SqlitePool) -> Result<(), QueryError> {
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS person_list (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL
        )
        "#,
    )
    .execute(pool)
    .await?;
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS statistics (
            type_name TEXT PRIMARY KEY,
            count INTEGER NOT NULL
        )
        "#,
    )
    .execute(pool)
    .await?;
    sqlx::query("INSERT OR IGNORE INTO statistics(type_name, count) VALUES('PERSON', 0)")
        .execute(pool)
        .await?;
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS projector_checkpoint (
            name TEXT PRIMARY KEY,
            position INTEGER NOT NULL
        )
        "#,
    )
    .execute(pool)
    .await?;
    Ok(())
}

/// Applies a created event to the read model.
///
/// Idempotent under replay: statistics increment only when a new row is inserted.
pub async fn apply_person_created(
    pool: &SqlitePool,
    event: &PersonCreatedEvent,
) -> Result<(), QueryError> {
    let id = event.person_id().to_string();
    let name = event.name().as_str();
    // Insert-first so replay / second projection ticks do not inflate statistics.
    let inserted = sqlx::query(
        r#"
        INSERT INTO person_list(id, name) VALUES(?, ?)
        ON CONFLICT(id) DO NOTHING
        "#,
    )
    .bind(&id)
    .bind(name)
    .execute(pool)
    .await?
    .rows_affected();
    if inserted > 0 {
        sqlx::query("UPDATE statistics SET count = count + 1 WHERE type_name = 'PERSON'")
            .execute(pool)
            .await?;
    } else {
        sqlx::query("UPDATE person_list SET name = ? WHERE id = ?")
            .bind(name)
            .bind(&id)
            .execute(pool)
            .await?;
    }
    Ok(())
}

/// Applies a deleted event to the read model.
pub async fn apply_person_deleted(
    pool: &SqlitePool,
    event: &PersonDeletedEvent,
) -> Result<(), QueryError> {
    let id = event.person_id().to_string();
    let removed = sqlx::query("DELETE FROM person_list WHERE id = ?")
        .bind(&id)
        .execute(pool)
        .await?
        .rows_affected();
    if removed > 0 {
        sqlx::query(
            "UPDATE statistics SET count = CASE WHEN count > 0 THEN count - 1 ELSE 0 END WHERE type_name = 'PERSON'",
        )
        .execute(pool)
        .await?;
    }
    Ok(())
}

/// Lists all persons.
pub async fn list_persons(pool: &SqlitePool) -> Result<Vec<PersonListEntry>, QueryError> {
    let rows = sqlx::query("SELECT id, name FROM person_list ORDER BY name")
        .fetch_all(pool)
        .await?;
    Ok(rows
        .into_iter()
        .map(|r| PersonListEntry {
            id: r.get("id"),
            name: r.get("name"),
        })
        .collect())
}

/// Finds one person by id.
pub async fn get_person(
    pool: &SqlitePool,
    id: &PersonId,
) -> Result<Option<PersonListEntry>, QueryError> {
    let row = sqlx::query("SELECT id, name FROM person_list WHERE id = ?")
        .bind(id.to_string())
        .fetch_optional(pool)
        .await?;
    Ok(row.map(|r| PersonListEntry {
        id: r.get("id"),
        name: r.get("name"),
    }))
}

/// Returns statistics rows.
pub async fn list_statistics(pool: &SqlitePool) -> Result<Vec<Statistic>, QueryError> {
    let rows = sqlx::query("SELECT type_name, count FROM statistics ORDER BY type_name")
        .fetch_all(pool)
        .await?;
    Ok(rows
        .into_iter()
        .map(|r| Statistic {
            type_name: r.get("type_name"),
            count: r.get("count"),
        })
        .collect())
}

/// Looks up person id by unique name (Phase F uniqueness).
pub async fn find_person_id_by_name(
    pool: &SqlitePool,
    name: &str,
) -> Result<Option<PersonId>, QueryError> {
    let row = sqlx::query("SELECT id FROM person_list WHERE name = ?")
        .bind(name)
        .fetch_optional(pool)
        .await?;
    Ok(row.and_then(|r| PersonId::value_of(&r.get::<String, _>("id"))))
}
