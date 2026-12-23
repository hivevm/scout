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
