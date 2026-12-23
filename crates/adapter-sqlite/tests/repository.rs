//! The repository port, held by the SQLite adapter through the shared contract of `core-app`,
//! each case on a database file of its own.

use std::ops::Deref;
use std::sync::Arc;

use adapter_sqlite::{SqliteRepository, SystemClock};
use tempfile::TempDir;

/// An empty repository in a temporary directory, which goes with it.
struct Fresh {
    repository: SqliteRepository,
    _dir: TempDir,
}

impl Deref for Fresh {
    type Target = SqliteRepository;

    fn deref(&self) -> &SqliteRepository {
        &self.repository
    }
}

fn fresh() -> Fresh {
    let dir = TempDir::new().unwrap();
    let repository =
        SqliteRepository::open(&dir.path().join("scout.db"), Arc::new(SystemClock)).unwrap();
    Fresh {
        repository,
        _dir: dir,
    }
}

// Verifies: API-sqlite-transaction-per-batch
core_app::repository_contract!(fresh());

mod tokens {
    // Verifies: API-rest-on-axum-with-tokens
    core_app::tokens_contract!(super::fresh());
}
