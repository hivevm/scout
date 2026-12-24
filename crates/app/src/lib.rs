//! Wires the core with its domain modules and adapters. The only crate that names both.

mod run;
mod serve;

pub use serve::{ServeConfig, ServeError, serve};

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use adapter_memory::MemoryRepository;
use adapter_rest::{Listen, ListenError, Secret, Server, Services, TokenError};
use adapter_secrets_file::{FileSealer, KeyError};
use adapter_sqlite::{Clock, DEFAULT_RETENTION, SqliteRepository, SystemClock};
use core_app::{
    Core, Deriver, Gate, Keyring, KeyringError, Repository, Role, Runner, Runs, ScanDispatch,
    StoreError,
};
use mod_discovery::Discovery;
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

/// The core on the repository, with every domain module, once it derived each scope marked there:
/// a batch stored without its derivation, as before a crash, is derived before the application
/// serves a request or starts a run (API-derive-per-wave §21).
///
/// # Errors
///
/// Fails where a marked scope does not derive; the start then fails.
pub fn core_on(repository: Arc<dyn Repository>) -> Result<Core, StoreError> {
    let core = Core::new(repository, derivers());
    core.derive_every_marked()?;
    Ok(core)
}

/// The repository as it is, for [`App::open_with`].
fn as_is(repository: Arc<SqliteRepository>) -> Arc<dyn Repository> {
    repository
}

/// The configuration of the application.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// The SQLite database file, created where it does not exist.
    pub database: PathBuf,
    /// The key file the credentials are sealed under, which only the service may read
    /// (SEC-credentials-sealed-in-sqlite §3, §4). `scout key create` makes one.
    pub key: PathBuf,
    /// How long a change is kept before pruning removes it.
    pub retention: Duration,
}

impl Config {
    /// The configuration of a database file and a key file, with the default retention of 90 days.
    #[must_use]
    pub fn new(database: PathBuf, key: PathBuf) -> Self {
        Self {
            database,
            key,
            retention: DEFAULT_RETENTION,
        }
    }
}

/// Why the application did not open. Each says why, and none names a secret.
#[derive(Debug)]
pub enum OpenError {
    /// The key file is refused or unreadable (SEC-credentials-sealed-in-sqlite §4).
    Key(KeyError),
    /// The database does not open.
    Store(StoreError),
    /// The key does not open the check value of the database (§9).
    Keyring(KeyringError),
    /// A scope marked in the database did not derive (API-derive-per-wave §21).
    Derive(StoreError),
}

impl fmt::Display for OpenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Key(error) => error.fmt(f),
            Self::Store(error) => error.fmt(f),
            Self::Keyring(error) => error.fmt(f),
            Self::Derive(error) => write!(f, "a marked scope did not derive: {error}"),
        }
    }
}

impl std::error::Error for OpenError {}

/// The application on a SQLite database file.
pub struct App {
    core: Arc<Core>,
    repository: Arc<SqliteRepository>,
    keyring: Arc<Keyring>,
    runs: Arc<dyn Runs>,
    retention: Duration,
}

impl App {
    /// Opens the application on the database of the configuration, on the clock of the system,
    /// with no scan dispatch.
    ///
    /// # Errors
    ///
    /// Refuses a key file the group or others have a right on, or not of 32 bytes, and a key that
    /// does not open the database's check value; fails when the database does not open, and where a
    /// scope marked in it does not derive (API-derive-per-wave §21).
    pub fn open(config: &Config) -> Result<Self, OpenError> {
        Self::open_with(config, Arc::new(SystemClock), None, as_is)
    }

    /// Opens the application on the database of the configuration, on the given clock.
    ///
    /// # Errors
    ///
    /// As [`App::open`].
    pub fn open_with_clock(config: &Config, clock: Arc<dyn Clock>) -> Result<Self, OpenError> {
        Self::open_with(config, clock, None, as_is)
    }

    /// Opens the application with the scan dispatch behind a [`Gate`] of its own, which discards
    /// the credentials and keys the dispatch keeps after each replacement or deletion of a
    /// credential commits (SEC-credentials-sealed-in-sqlite §13). It starts no run.
    ///
    /// # Errors
    ///
    /// As [`App::open`].
    pub fn open_with_dispatch(
        config: &Config,
        dispatch: Arc<dyn ScanDispatch>,
    ) -> Result<Self, OpenError> {
        Self::open_with(
            config,
            Arc::new(SystemClock),
            Some(Arc::new(Gate::new(dispatch))),
            as_is,
        )
    }

    /// Opens the application with the collector, through which its runs dispatch their jobs.
    ///
    /// The collector sits behind a [`Gate`] that the runs and the keyring share: the keyring closes
    /// it while it writes a replacement or a deletion of a credential, and discards before it opens
    /// it again (SEC-credentials-sealed-in-sqlite §13).
    ///
    /// # Errors
    ///
    /// As [`App::open`].
    pub fn open_with_collector(
        config: &Config,
        collector: Arc<dyn ScanDispatch>,
    ) -> Result<Self, OpenError> {
        let gate = Arc::new(Gate::new(collector));
        let mut app = Self::open_with(config, Arc::new(SystemClock), Some(gate.clone()), as_is)?;
        app.runs = runs(&app.repository, &app.core, &app.keyring, Some(gate));
        Ok(app)
    }

    /// Reads the key file before anything else, then opens the database and the keyring on it
    /// (§4, §9), and derives each marked scope of the database through the repository `core`
    /// makes of it, on which the core then stands. Each `open` hands the database as it is; a test
    /// of the failing start hands a repository whose derivation fails.
    ///
    /// # Errors
    ///
    /// As [`App::open`].
    #[doc(hidden)]
    pub fn open_with(
        config: &Config,
        clock: Arc<dyn Clock>,
        gate: Option<Arc<Gate>>,
        core: impl FnOnce(Arc<SqliteRepository>) -> Arc<dyn Repository>,
    ) -> Result<Self, OpenError> {
        let sealer = Arc::new(FileSealer::open(&config.key).map_err(OpenError::Key)?);
        let repository =
            Arc::new(SqliteRepository::open(&config.database, clock).map_err(OpenError::Store)?);
        let keyring =
            Keyring::open(repository.clone(), sealer, gate).map_err(OpenError::Keyring)?;
        let core = Arc::new(core_on(core(repository.clone())).map_err(OpenError::Derive)?);
        let keyring = Arc::new(keyring);
        let runs = runs(&repository, &core, &keyring, None);
        Ok(Self {
            core,
            repository,
            keyring,
            runs,
            retention: config.retention,
        })
    }

    /// The core, behind its inbound ports.
    #[must_use]
    pub fn core(&self) -> &Core {
        &self.core
    }

    /// The keyring, which hands a job the credentials of its scope (§8).
    #[must_use]
    pub fn keyring(&self) -> &Keyring {
        &self.keyring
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

/// The runs of an application: the core's runner, planned by `mod-discovery`, driven in threads of
/// their own. Without a gate, it starts no run.
fn runs(
    repository: &Arc<SqliteRepository>,
    core: &Arc<Core>,
    keyring: &Arc<Keyring>,
    gate: Option<Arc<Gate>>,
) -> Arc<dyn Runs> {
    let Some(gate) = gate else {
        return Arc::new(run::NoCollector);
    };
    let runner = Runner::new(
        repository.clone(),
        core.clone(),
        keyring.clone(),
        gate,
        Box::new(Discovery),
    );
    Arc::new(run::Driver::new(runner))
}

/// A collector of SNMP on the settings and the rates, for [`App::open_with_collector`].
///
/// # Errors
///
/// Fails when the client of SNMP does not open: a socket does not bind, or the state directory
/// is not written.
pub fn snmp_collector(
    name: &str,
    settings: adapter_snmp::Settings,
    rates: collector::Rates,
) -> std::io::Result<Arc<dyn ScanDispatch>> {
    let reader = adapter_snmp::Snmp::open(settings)?;
    Ok(Arc::new(collector::Collector::new(name, reader, rates)))
}

/// Creates the key file of the credentials at `path`: 32 bytes from the random source of the
/// operating system, mode 0600 (SEC-credentials-sealed-in-sqlite §3).
///
/// # Errors
///
/// Refuses a path that exists, or fails with the random source or the file system.
pub fn create_key(path: &Path) -> Result<(), KeyError> {
    adapter_secrets_file::create_key(path)
}

/// Creates a token of the given name and role in the database at `path`, and returns its secret,
/// which the database does not keep (API-rest-on-axum-with-tokens §10). It opens the database
/// alone, without the key file.
///
/// # Errors
///
/// Refuses an invalid or a taken name, or fails with the random source or the database.
pub fn create_token(database: &Path, name: &str, role: Role) -> Result<Secret, TokenError> {
    let repository =
        SqliteRepository::open(database, Arc::new(SystemClock)).map_err(TokenError::Store)?;
    adapter_rest::create_token(&repository, name, role)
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
            credentials: self.keyring.clone(),
            runs: self.runs.clone(),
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
