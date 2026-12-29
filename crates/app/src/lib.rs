//! Wires the core with its domain modules and adapters. The only crate that names both.

mod run;
mod serve;

pub use serve::{ServeConfig, ServeError, serve};

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use adapter_memory::MemoryRepository;
use adapter_rest::{Listen, ListenError, Secret, Server, Services, TokenError};
use adapter_secrets_file::{FileSealer, KeyError};
use adapter_sqlite::{Clock, DEFAULT_RETENTION, Retention, SqliteRepository, SystemClock};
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
/// serves a request or starts a run (API-subject-data-ends-after-absence §21).
///
/// It derives every marked scope, also after one that fails.
///
/// # Errors
///
/// Fails where a marked scope does not derive, naming each that did not, by its scope and its
/// error, or where the marked scopes are not read; the start then fails.
pub fn core_on(repository: Arc<dyn Repository>) -> Result<Core, StoreError> {
    let core = Core::new(repository, derivers());
    let failures = core.derive_every_marked()?;
    if failures.is_empty() {
        return Ok(core);
    }
    let named: Vec<String> = failures
        .iter()
        .map(|(scope, error)| format!("{scope}: {}", error.0))
        .collect();
    Err(StoreError(named.join("; ")))
}

/// The repository as it is, for [`Parts::repository`].
fn as_is(repository: Arc<SqliteRepository>) -> Arc<dyn Repository> {
    repository
}

/// How the database ends each subject whose last answer is older than a retention, and prunes the
/// changes older than it, and the latest locations left and the moves past theirs: through the
/// repository's one connection, for [`Parts::prune`] (API-subject-data-ends-after-absence §3, §8,
/// §34; ARC-moves-kept-by-the-topology §2, §6).
pub type Prune = dyn Fn(&SqliteRepository, Retention) -> Result<usize, StoreError> + Send + Sync;

/// The move retention of a configuration that sets none: 90 days
/// (ARC-moves-kept-by-the-topology §7).
const DEFAULT_MOVE_RETENTION: Duration = Duration::from_secs(90 * 24 * 60 * 60);

/// Where the server writes what no request answers, for [`Parts::log`].
pub type Log = dyn Fn(&str) + Send + Sync;

/// What the driver reads the time by, for [`Parts::timer`].
pub type Timer = dyn Fn() -> Instant + Send + Sync;

/// What an application opens with beside its configuration. `scout serve` passes the collector
/// of SNMP and keeps the rest as [`Parts::new`] makes it; a test replaces what it needs.
pub struct Parts {
    /// The collector through which the runs dispatch their jobs. It sits behind a [`Gate`] that
    /// the runs and the keyring share (SEC-credentials-sealed-in-sqlite §13).
    pub collector: Arc<dyn ScanDispatch>,
    /// The clock the database stamps each stored observation by
    /// (API-subject-data-ends-after-absence §7).
    pub clock: Arc<dyn Clock>,
    /// What the core stands on, made of the database: the database as it is. A test of the failing
    /// start hands a repository whose derivation fails (API-subject-data-ends-after-absence §21).
    pub repository: fn(Arc<SqliteRepository>) -> Arc<dyn Repository>,
    /// How the driver prunes the database once each time a run completes, and [`App::prune`] each
    /// time it is called: the database's own prune. A test wraps it to see it run, or replaces it
    /// with one that fails.
    pub prune: Arc<Prune>,
    /// Where a prune that failed is logged, a derivation after a prune that failed, and how long
    /// the prune after a run and the derivation after it took: the standard error. A test counts
    /// what it logs.
    pub log: Arc<Log>,
    /// What the driver times the prune after a run and the derivation after it by: the monotonic
    /// clock of the system. A test passes readings of its own.
    pub timer: Arc<Timer>,
}

impl Parts {
    /// The collector, on the clock of the system and the database as it is.
    #[must_use]
    pub fn new(collector: Arc<dyn ScanDispatch>) -> Self {
        Self {
            collector,
            clock: Arc::new(SystemClock),
            repository: as_is,
            prune: Arc::new(|repository: &SqliteRepository, retention| repository.prune(retention)),
            log: Arc::new(|message| eprintln!("scout: {message}")),
            timer: Arc::new(Instant::now),
        }
    }
}

/// The configuration of the application.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// The SQLite database file, created where it does not exist.
    pub database: PathBuf,
    /// The key file the credentials are sealed under, which only the service may read
    /// (SEC-credentials-sealed-in-sqlite §3, §4). `scout key create` makes one.
    pub key: PathBuf,
    /// How long a change is kept before pruning removes it, and a latest location after its
    /// device left it.
    pub retention: Duration,
    /// How long a move is kept before pruning removes it (ARC-moves-kept-by-the-topology §7).
    pub move_retention: Duration,
}

impl Config {
    /// The configuration of a database file and a key file, with the default retention and the
    /// default move retention, of 90 days each.
    #[must_use]
    pub fn new(database: PathBuf, key: PathBuf) -> Self {
        Self {
            database,
            key,
            retention: DEFAULT_RETENTION,
            move_retention: DEFAULT_MOVE_RETENTION,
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
    /// A scope marked in the database did not derive (API-subject-data-ends-after-absence §21). It
    /// names each that did not, by its scope and its error.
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
    prune: Arc<Prune>,
    retention: Retention,
    log: Arc<Log>,
}

impl App {
    /// Opens the application on the database of the configuration, with the parts: the one way an
    /// application opens, `scout serve`'s and every test's.
    ///
    /// It reads the key file before anything else, then opens the database on the clock of the
    /// parts, and the keyring on it (SEC-credentials-sealed-in-sqlite §4, §9). It derives each
    /// marked scope of the database through the repository the parts make of it, on which the core
    /// then stands. The collector sits behind a [`Gate`] that the runs and the keyring share: the
    /// keyring closes it while it writes a replacement or a deletion of a credential, and discards
    /// before it opens it again (§13). The runs are the core's runner, planned by `mod-discovery`,
    /// driven in threads of their own; once each time a run completes, its driver prunes by the
    /// prune of the parts: it ends each subject whose last answer is older than the configured
    /// retention, and removes the changes older than it, the latest locations left longer than
    /// it, and the moves older than the configured move retention. Once that prune committed, the
    /// driver derives each marked scope (API-subject-data-ends-after-absence §35). It logs a prune
    /// that failed, and a derivation after it that failed, by the log of the parts, and once both
    /// completed, how long each took by the timer of the parts.
    ///
    /// # Errors
    ///
    /// Refuses a key file the group or others have a right on, or not of 32 bytes, and a key that
    /// does not open the database's check value; fails when the database does not open, and where a
    /// scope marked in it does not derive (API-subject-data-ends-after-absence §21).
    pub fn open(config: &Config, parts: Parts) -> Result<Self, OpenError> {
        let sealer = Arc::new(FileSealer::open(&config.key).map_err(OpenError::Key)?);
        let repository = Arc::new(
            SqliteRepository::open(&config.database, parts.clock).map_err(OpenError::Store)?,
        );
        let gate = Arc::new(Gate::new(parts.collector));
        let keyring = Keyring::open(repository.clone(), sealer, Some(gate.clone()))
            .map_err(OpenError::Keyring)?;
        let core =
            Arc::new(core_on((parts.repository)(repository.clone())).map_err(OpenError::Derive)?);
        let keyring = Arc::new(keyring);
        let pruned = repository.clone();
        let retention = Retention {
            observations: config.retention,
            moves: config.move_retention,
        };
        let of_the_parts = parts.prune.clone();
        let prune = Box::new(move || of_the_parts(&pruned, retention));
        let runner = Runner::new(
            repository.clone(),
            core.clone(),
            keyring.clone(),
            gate,
            Box::new(Discovery),
        );
        let runs = Arc::new(run::Driver::new(
            runner,
            prune,
            core.clone(),
            parts.log.clone(),
            parts.timer,
        ));
        Ok(Self {
            core,
            repository,
            keyring,
            runs,
            prune: parts.prune,
            retention,
            log: parts.log,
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

    /// Ends each subject whose last answer is older than the configured retention, and removes
    /// the changes older than it, the latest locations left longer than it, and the moves older
    /// than the move retention, and returns how many observations, latest locations, and moves it
    /// removed. Once that prune committed, it derives each marked scope, the scopes the prune
    /// marked among them, also after one that fails (API-subject-data-ends-after-absence §35). It
    /// prunes by the prune of the parts and derives as the driver does after a run, and logs the
    /// same by the log of the parts: a prune that failed, after which it derives nothing and
    /// returns its error, and each derivation that failed, which leaves its scope marked and fails
    /// nothing of the prune.
    ///
    /// # Errors
    ///
    /// Fails when the prune of the parts does: when the database does in the prune.
    pub fn prune(&self) -> Result<usize, StoreError> {
        let prune = || (self.prune)(&self.repository, self.retention);
        run::prune_then_derive(&prune, &self.core, &*self.log, "", &Instant::now)
            .map(|(pruned, _)| pruned)
    }
}

/// A collector of SNMP on the settings and the rates, for [`Parts::new`].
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
