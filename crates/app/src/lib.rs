//! Wires the core with its domain modules and adapters. The only crate that names both.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use adapter_memory::MemoryRepository;
use adapter_rest::{Listen, ListenError, Secret, Server, Services, TokenError};
use adapter_sqlite::{Clock, DEFAULT_RETENTION, SqliteRepository, SystemClock};
use core_app::{Core, Deriver, Role, StoreError};
use mod_inventory::Inventory;
use mod_topology::Links;

/// Every domain module, in the order they derive: the inventory before the topology, which reads
/// the devices the inventory derived (ARC-topology-derives-after-the-inventory §2).
#[must_use]
pub fn derivers() -> Vec<Box<dyn Deriver>> {
    vec![Box::new(Inventory), Box::new(Links)]
}

/// A core on a repository in memory, with every domain module.
#[must_use]
pub fn in_memory() -> Core {
    Core::new(Arc::new(MemoryRepository::new()), derivers())
}

/// The configuration of the application.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// The SQLite database file, created where it does not exist.
    pub database: PathBuf,
    /// How long a change is kept before pruning removes it.
    pub retention: Duration,
}

impl Config {
    /// The configuration of a database file, with the default retention of 90 days.
    #[must_use]
    pub fn new(database: PathBuf) -> Self {
        Self {
            database,
            retention: DEFAULT_RETENTION,
        }
    }
}

/// The application on a SQLite database file.
pub struct App {
    core: Arc<Core>,
    repository: Arc<SqliteRepository>,
    retention: Duration,
}

impl App {
    /// Opens the application on the database of the configuration, on the clock of the system.
    ///
    /// # Errors
    ///
    /// Fails when the database does not open.
    pub fn open(config: &Config) -> Result<Self, StoreError> {
        Self::open_with_clock(config, Arc::new(SystemClock))
    }

    /// Opens the application on the database of the configuration, on the given clock.
    ///
    /// # Errors
    ///
    /// Fails when the database does not open.
    pub fn open_with_clock(config: &Config, clock: Arc<dyn Clock>) -> Result<Self, StoreError> {
        let repository = Arc::new(SqliteRepository::open(&config.database, clock)?);
        Ok(Self {
            core: Arc::new(Core::new(repository.clone(), derivers())),
            repository,
            retention: config.retention,
        })
    }

    /// The core, behind its inbound ports.
    #[must_use]
    pub fn core(&self) -> &Core {
        &self.core
    }

    /// Removes the changes older than the configured retention, and returns how many.
    ///
    /// # Errors
    ///
    /// Fails when the database does.
    pub fn prune(&self) -> Result<usize, StoreError> {
        self.repository.prune(self.retention)
    }
}

impl App {
    /// The ports the REST API serves, on this application's core and its database.
    #[must_use]
    pub fn services(&self) -> Services {
        Services {
            inquiry: self.core.clone(),
            scopes: self.core.clone(),
            intake: self.core.clone(),
            tokens: self.repository.clone(),
        }
    }

    /// Creates a token of the given name and role in the database, and returns its secret, which
    /// the database does not keep (API-rest-on-axum-with-tokens §10).
    ///
    /// # Errors
    ///
    /// Refuses an invalid or a taken name, or fails with the random source or the database.
    pub fn create_token(&self, name: &str, role: Role) -> Result<Secret, TokenError> {
        adapter_rest::create_token(&*self.repository, name, role)
    }

    /// The REST API bound where `listen` says. It refuses an address other than loopback without
    /// a certificate, and says why (API-rest-on-axum-with-tokens §4).
    ///
    /// # Errors
    ///
    /// Refuses the address, or fails to load the certificate or to bind.
    pub fn server(&self, listen: &Listen) -> Result<Server, ListenError> {
        Server::bind(listen, self.services())
    }
}
