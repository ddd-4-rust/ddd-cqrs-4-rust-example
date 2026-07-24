//! Query-side uniqueness lookup for command create (Phase F).

use crate::{find_person_id_by_name, CreatePersonService, PersonId, PersonName};
use sqlx::SqlitePool;
use std::sync::Arc;

/// Resolves duplicate names via the query read model.
pub struct QueryUniqueName {
    pool: SqlitePool,
}

impl QueryUniqueName {
    /// Creates a uniqueness service backed by the query DB.
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    /// Wraps as Arc trait object for AppState.
    pub fn shared(pool: SqlitePool) -> Arc<dyn CreatePersonService + Send + Sync> {
        Arc::new(Self::new(pool))
    }
}

impl CreatePersonService for QueryUniqueName {
    fn load_person_id_by_name(&self, name: &PersonName) -> Option<PersonId> {
        // Blocking lookup on a tiny pool — acceptable for demo uniqueness.
        let handle = tokio::runtime::Handle::try_current().ok()?;
        handle
            .block_on(find_person_id_by_name(&self.pool, name.as_str()))
            .ok()
            .flatten()
    }
}
