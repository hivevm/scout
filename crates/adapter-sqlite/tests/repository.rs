//! The repository port, held by the SQLite adapter through the shared contract of `core-app`,
//! each case on a database file of its own.

use std::ops::Deref;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime};

use adapter_sqlite::{Clock, SqliteRepository};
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

/// A clock one second later at each reading, so that each batch is older than the next reading.
#[derive(Default)]
struct Ticking(AtomicU64);

impl Clock for Ticking {
    fn now(&self) -> SystemTime {
        SystemTime::UNIX_EPOCH + Duration::from_secs(self.0.fetch_add(1, Ordering::SeqCst))
    }
}

fn fresh() -> Fresh {
    clocked(Arc::new(Ticking::default()))
}

/// An empty repository on the clock given: the clock a case of pruning sets.
fn clocked(clock: Arc<dyn Clock>) -> Fresh {
    let dir = TempDir::new().unwrap();
    let repository = SqliteRepository::open(&dir.path().join("scout.db"), clock).unwrap();
    Fresh {
        repository,
        _dir: dir,
    }
}

// Verifies: API-derive-per-wave API-lists-in-force-by-order
core_app::repository_contract!(
    fresh(),
    clocked: clocked,
    prune: |repository: &SqliteRepository, retention| repository.prune(retention)
);

mod tokens {
    // Verifies: API-rest-on-axum-with-tokens
    core_app::tokens_contract!(super::fresh());
}

mod credentials {
    use core_app::{CredentialStore, SealedCredential, StoreError};

    /// The fresh repository, as the keyring of the contract takes a store.
    impl CredentialStore for super::Fresh {
        fn add_sealed(&self, credential: &SealedCredential) -> Result<bool, StoreError> {
            self.repository.add_sealed(credential)
        }
        fn replace_sealed(&self, credential: &SealedCredential) -> Result<bool, StoreError> {
            self.repository.replace_sealed(credential)
        }
        fn delete_sealed(&self, name: &str) -> Result<bool, StoreError> {
            self.repository.delete_sealed(name)
        }
        fn sealed(&self, scope: Option<&str>) -> Result<Vec<SealedCredential>, StoreError> {
            self.repository.sealed(scope)
        }
        fn check_value(&self, fresh: &[u8]) -> Result<Vec<u8>, StoreError> {
            self.repository.check_value(fresh)
        }
    }

    // Verifies: SEC-credentials-sealed-in-sqlite
    core_app::credentials_contract!(super::fresh());
}

mod clock {
    use adapter_sqlite::SqliteRepository;
    use tempfile::TempDir;

    use super::Fresh;

    // Verifies: ARC-moves-kept-by-the-topology G-7
    core_app::clock_contract!(|clock| {
        let dir = TempDir::new().unwrap();
        let repository = SqliteRepository::open(&dir.path().join("scout.db"), clock).unwrap();
        Fresh {
            repository,
            _dir: dir,
        }
    });
}
