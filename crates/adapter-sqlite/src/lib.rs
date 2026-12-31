//! The repository in one SQLite database file, through rusqlite with SQLite bundled and called
//! synchronously (API-subject-data-ends-after-absence).
//!
//! One connection, behind a lock, carries every read and every write (§3). A batch and the marks
//! of its scopes commit in one transaction (§4), and the derivation of a marked scope and the
//! removal of its mark in another (§5). Each stored observation carries the time of its
//! transaction from the clock the caller supplies (§7), and each subject the time of the last
//! batch that showed it answer (§33). By them [`prune`] ends each subject whose last answer is
//! older than the retention, and marks its scope (§34), then removes old changes (§8), and by the
//! same clock the latest locations left and the moves past their retention
//! (ARC-moves-kept-by-the-topology §2, §6).
//!
//! [`prune`]: SqliteRepository::prune

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Display;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, SystemTime};

pub use core_app::Clock;
use core_app::{
    Changes, CredentialStore, Derivation, DeriveScope, Derived, DeviceFilter, InForce, LinkFilter,
    LocationFilter, ObservationQuery, Page, Paged, Repository, ScopedLink, ScopedLocation,
    ScopedMove, SealedCredential, Store, StoreError, Stored, Token, TokenChange, TokenHash, Tokens,
    to_store,
};
use core_model::kinds::FAILURE;
use core_model::schema::inventory::aggregate_port::v1::AggregatePort;
use core_model::schema::inventory::bridge_port::v1::BridgePort;
use core_model::schema::inventory::component::v1::Component;
use core_model::schema::inventory::interface::v1::Interface;
use core_model::schema::inventory::spanning_tree::v1::SpanningTree;
use core_model::schema::inventory::vlan::v1::Vlan;
use core_model::{
    AddressSeen, Aggregate, Alias, Batch, Conflict, Device, DeviceId, Identifier, Kind, Merge,
    Name, Observation, Resolved, Scope,
};
use prost::Message;
use rusqlite::types::Value;
use rusqlite::{Connection, Transaction, params, params_from_iter};

mod credentials;
mod listing;
mod settings;
mod topology;

/// How long a change is kept unless the caller says otherwise: 90 days.
pub const DEFAULT_RETENTION: Duration = Duration::from_secs(90 * 24 * 60 * 60);

/// How long a prune keeps what it may delete (ARC-moves-kept-by-the-topology §2, §6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Retention {
    /// The retention of the observations, by which a latest location left goes too.
    pub observations: Duration,
    /// The move retention.
    pub moves: Duration,
}

/// One retention for the observations and the moves alike.
impl From<Duration> for Retention {
    fn from(retention: Duration) -> Self {
        Self {
            observations: retention,
            moves: retention,
        }
    }
}

/// The version of the schema, kept in `PRAGMA user_version` (§9): one more than the steps of
/// [`MIGRATIONS`].
const SCHEMA_VERSION: u32 = 10;

/// The tables of schema version 1.
///
/// - `observations` holds each stored change: the envelope without its payload, the payload
///   apart, and the key of its scope, subject, and kind, by which an unchanged state is found.
/// - `devices` holds the derived devices of each derive scope: the identifier and the scope, by
///   which they are listed, and every other field encoded as one [`StoredDevice`].
const SCHEMA: &str = "
CREATE TABLE observations (
    seq INTEGER PRIMARY KEY,
    scope TEXT NOT NULL,
    key BLOB NOT NULL,
    payload BLOB NOT NULL,
    complete INTEGER NOT NULL,
    stored_at_ms INTEGER NOT NULL,
    envelope BLOB NOT NULL
);
CREATE INDEX observations_by_key ON observations (key, seq);
CREATE INDEX observations_by_scope ON observations (scope, seq);
CREATE INDEX observations_by_age ON observations (stored_at_ms);
CREATE TABLE devices (
    module TEXT NOT NULL,
    derive_scope TEXT NOT NULL,
    position INTEGER NOT NULL,
    id TEXT NOT NULL,
    scope TEXT NOT NULL,
    body BLOB NOT NULL,
    PRIMARY KEY (module, derive_scope, position)
);
CREATE INDEX devices_by_id ON devices (id);
";

/// The steps from each schema version to the next, the first from version 1 to version 2. Each
/// step carries the results and the marks over (API-subject-data-ends-after-absence §9).
///
/// - Version 2 adds `device_aliases`, the one place the aliases of a derived device are kept: each
///   alias by the device that holds it and its position among that device's aliases, and its
///   time first seen and evidence encoded as one [`StoredAlias`]. A device filter finds a device by
///   it. Version 1 knew no aliases, so the step adds no row.
/// - Version 3 adds `list` to `observations`: of a complete observation, the `seq` of the first
///   entry of its complete list, by which the last complete list of a key is found; of an
///   incomplete one, `NULL`. Version 2 stored the entries of a list one by one, so the step takes
///   the complete observations of one key stored in one transaction as one list.
/// - Version 4 adds the tables of the topology (ARC-topology-derives-after-the-inventory §5):
///   `topology_links`, `topology_placeholders`, `topology_ports`, and `topology_loops`, each row
///   one item of a derive scope by its position, encoded as one body. A link row also holds the
///   device or placeholder of each end as a column, by which a filter finds it, and its scope is
///   the derive scope of its row. Version 3 stored no topology, so the step adds no row and leaves
///   the results it holds as they are.
/// - Version 5 adds `scopes`, each scope by its name with its ranges as one body, and `tokens`,
///   each token of the API by the SHA-256 hash of its secret, with its name and its role, never
///   its secret (API-rest-on-axum-with-tokens §6). Version 4 stored neither, so the step adds no
///   row.
/// - Version 6 adds `devices_by_scope`, by which a device filter finds the devices of a scope. The
///   step adds no row.
/// - Version 7 adds `credentials`, each credential by its unique name with its scope, its kind, its
///   user name, and the credential sealed whole, never a secret in clear; and `credential_check`,
///   the one check value of the key the credentials are sealed with
///   (SEC-credentials-sealed-in-sqlite §7, §9). Version 6 stored neither, so the step adds no row.
/// - Version 8 adds `marks`, each scope stored in since its last derivation by its name
///   (API-subject-data-ends-after-absence §4, §5). Version 7 derived each batch as it stored it, so
///   no scope of it
///   waits for a derivation, and the step adds no row. It leaves every other table as it is.
/// - Version 9 adds `locations` and `moves` (ARC-moves-kept-by-the-topology §8): each latest
///   location and each move one row of a derive scope by its position, encoded as one body, with
///   its device as a column, by which a filter finds it. A location row holds its stamp as a
///   column, a move row its time, by which a prune finds them. Version 8 kept neither, so the
///   step adds no row and leaves every other table as it is.
/// - Version 10 adds to `observations` the `subject` of each, encoded as [`subject_key`] encodes
///   it, and `by_hand`, whether it is a correction by hand, by which a prune ends a subject; and
///   `answers`, the last answer of each subject by that encoding
///   (API-subject-data-ends-after-absence §33, §36). Only the decoded envelope holds the subject,
///   so [`answers_step`] fills both columns after this SQL, and stamps each subject with a stored
///   observation other than a correction by hand with the time of the step. It leaves every other
///   table as it is.
const MIGRATIONS: [&str; 9] = [
    "
CREATE TABLE device_aliases (
    module TEXT NOT NULL,
    derive_scope TEXT NOT NULL,
    id TEXT NOT NULL,
    position INTEGER NOT NULL,
    alias TEXT NOT NULL,
    body BLOB NOT NULL,
    PRIMARY KEY (module, derive_scope, id, position)
);
CREATE INDEX device_aliases_by_alias ON device_aliases (alias);
",
    "
ALTER TABLE observations ADD COLUMN list INTEGER;
UPDATE observations SET list = (
    SELECT MIN(o.seq) FROM observations o
    WHERE o.key = observations.key AND o.stored_at_ms = observations.stored_at_ms AND o.complete
) WHERE complete;
CREATE INDEX observations_by_list ON observations (list);
",
    "
CREATE TABLE topology_links (
    module TEXT NOT NULL,
    derive_scope TEXT NOT NULL,
    position INTEGER NOT NULL,
    first_end TEXT NOT NULL,
    second_end TEXT NOT NULL,
    body BLOB NOT NULL,
    PRIMARY KEY (module, derive_scope, position)
);
CREATE INDEX topology_links_by_scope ON topology_links (derive_scope, module, position);
CREATE INDEX topology_links_by_first_end ON topology_links (first_end);
CREATE INDEX topology_links_by_second_end ON topology_links (second_end);
CREATE TABLE topology_placeholders (
    module TEXT NOT NULL,
    derive_scope TEXT NOT NULL,
    position INTEGER NOT NULL,
    body BLOB NOT NULL,
    PRIMARY KEY (module, derive_scope, position)
);
CREATE TABLE topology_ports (
    module TEXT NOT NULL,
    derive_scope TEXT NOT NULL,
    position INTEGER NOT NULL,
    body BLOB NOT NULL,
    PRIMARY KEY (module, derive_scope, position)
);
CREATE TABLE topology_loops (
    module TEXT NOT NULL,
    derive_scope TEXT NOT NULL,
    position INTEGER NOT NULL,
    body BLOB NOT NULL,
    PRIMARY KEY (module, derive_scope, position)
);
",
    "
CREATE TABLE scopes (
    name TEXT PRIMARY KEY,
    body BLOB NOT NULL
);
CREATE TABLE tokens (
    hash BLOB PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    role TEXT NOT NULL,
    revoked INTEGER NOT NULL
);
",
    "
CREATE INDEX devices_by_scope ON devices (scope);
",
    "
CREATE TABLE credentials (
    name TEXT PRIMARY KEY,
    scope TEXT NOT NULL,
    kind TEXT NOT NULL,
    user TEXT,
    sealed BLOB NOT NULL
);
CREATE INDEX credentials_by_scope ON credentials (scope, name);
CREATE TABLE credential_check (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    sealed BLOB NOT NULL
);
",
    "
CREATE TABLE marks (
    scope TEXT PRIMARY KEY
);
",
    "
CREATE TABLE locations (
    module TEXT NOT NULL,
    derive_scope TEXT NOT NULL,
    position INTEGER NOT NULL,
    device TEXT NOT NULL,
    left_ms INTEGER,
    body BLOB NOT NULL,
    PRIMARY KEY (module, derive_scope, position)
);
CREATE INDEX locations_by_scope ON locations (derive_scope, module, position);
CREATE INDEX locations_by_device ON locations (device);
CREATE INDEX locations_by_stamp ON locations (left_ms);
CREATE TABLE moves (
    module TEXT NOT NULL,
    derive_scope TEXT NOT NULL,
    position INTEGER NOT NULL,
    device TEXT NOT NULL,
    at_ms INTEGER NOT NULL,
    body BLOB NOT NULL,
    PRIMARY KEY (module, derive_scope, position)
);
CREATE INDEX moves_by_scope ON moves (derive_scope, module, position);
CREATE INDEX moves_by_device ON moves (device);
CREATE INDEX moves_by_time ON moves (at_ms);
",
    "
ALTER TABLE observations ADD COLUMN subject BLOB NOT NULL DEFAULT x'';
ALTER TABLE observations ADD COLUMN by_hand INTEGER NOT NULL DEFAULT 0;
CREATE INDEX observations_by_subject ON observations (subject, by_hand);
CREATE TABLE answers (
    subject BLOB PRIMARY KEY,
    answered_ms INTEGER NOT NULL
);
",
];

/// The clock of the system.
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> SystemTime {
        SystemTime::now()
    }
}

/// The repository in one SQLite database file.
pub struct SqliteRepository {
    connection: Mutex<Connection>,
    clock: Arc<dyn Clock>,
}

fn failed(error: impl Display) -> StoreError {
    StoreError(error.to_string())
}

impl SqliteRepository {
    /// Opens the database at `path`, and creates it and its tables where they do not exist. It
    /// migrates a database of an earlier schema version to this one.
    ///
    /// # Errors
    ///
    /// Fails when SQLite does, and on a database whose schema version this adapter does not know.
    pub fn open(path: &Path, clock: Arc<dyn Clock>) -> Result<Self, StoreError> {
        let mut connection = Connection::open(path).map_err(failed)?;
        let version: u32 = connection
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .map_err(failed)?;
        if version > SCHEMA_VERSION {
            return Err(StoreError(format!("unknown schema version {version}")));
        }
        if version < SCHEMA_VERSION {
            let tx = connection.transaction().map_err(failed)?;
            if version == 0 {
                tx.execute_batch(SCHEMA).map_err(failed)?;
            }
            let first_step = usize::try_from(version.max(1) - 1).map_err(failed)?;
            for step in &MIGRATIONS[first_step..] {
                tx.execute_batch(step).map_err(failed)?;
            }
            if version < 10 {
                answers_step(&tx, millis(clock.now()))?;
            }
            tx.pragma_update(None, "user_version", SCHEMA_VERSION)
                .map_err(failed)?;
            tx.commit().map_err(failed)?;
        }
        Ok(Self {
            connection: Mutex::new(connection),
            clock,
        })
    }

    /// Ends each subject whose last answer is older than the retention of the observations, and,
    /// of a subject without a last answer, whose oldest observation other than a correction by
    /// hand is: it deletes every observation of the subject but a correction by hand, and its last
    /// answer, and marks each scope it deleted an observation in. A subject of corrections by hand
    /// alone has no end (API-subject-data-ends-after-absence §33, §34).
    /// It then deletes each stored observation older than that retention that is not in force: it
    /// keeps the lists in force of each subject and kind in each scope, however old (§8, §32).
    /// They are the last complete list of a key, whole, and each incomplete observation stored
    /// after its first entry; of a key without a complete list, each of its observations.
    /// After them it deletes each latest location whose stamp is older than that retention, and
    /// none without a stamp, and each move whose time lies more than the move retention before
    /// now (ARC-moves-kept-by-the-topology §2, §6). It deletes no other result. Every deletion
    /// reads the time from the clock the observations are stamped by, and all commit together
    /// with the marks. It returns how many observations, latest locations, and moves it deleted.
    ///
    /// # Errors
    ///
    /// Fails when SQLite does.
    pub fn prune(&self, retention: impl Into<Retention>) -> Result<usize, StoreError> {
        let retention = retention.into();
        let now = self.clock.now();
        let oldest_kept = |kept: Duration| now.checked_sub(kept).map_or(i64::MIN, millis);
        let mut connection = self.lock()?;
        let tx = connection.transaction().map_err(failed)?;
        let ended = end(&tx, oldest_kept(retention.observations))?;
        let observations = tx
            .execute(
                // Per key, the `list` of its last complete list, which `in_force` reads too.
                "WITH last AS (SELECT key, MAX(list) AS list FROM observations GROUP BY key)
                 DELETE FROM observations WHERE stored_at_ms < ?1 AND NOT EXISTS (
                     SELECT 1 FROM last WHERE last.key = observations.key
                     AND (observations.list IS last.list
                          OR (observations.list IS NULL
                              AND observations.seq > COALESCE(last.list, 0))))",
                params![oldest_kept(retention.observations)],
            )
            .map_err(failed)?;
        let locations = tx
            .execute(
                "DELETE FROM locations WHERE left_ms < ?1",
                params![oldest_kept(retention.observations)],
            )
            .map_err(failed)?;
        let moves = tx
            .execute(
                "DELETE FROM moves WHERE at_ms < ?1",
                params![oldest_kept(retention.moves)],
            )
            .map_err(failed)?;
        tx.commit().map_err(failed)?;
        Ok(ended + observations + locations + moves)
    }

    /// How many observations are stored, by their kind, as `name/version`. The load test reports
    /// it, and the growth of it between two runs.
    ///
    /// # Errors
    ///
    /// Fails when SQLite does, or on an envelope that does not decode.
    pub fn census(&self) -> Result<BTreeMap<String, u64>, StoreError> {
        let connection = self.lock()?;
        let mut statement = connection
            .prepare("SELECT envelope FROM observations")
            .map_err(failed)?;
        let rows = statement
            .query_map([], |row| row.get::<_, Vec<u8>>(0))
            .map_err(failed)?;
        let mut census = BTreeMap::new();
        for row in rows {
            let envelope = row.map_err(failed)?;
            let observation = Observation::decode(envelope.as_slice()).map_err(failed)?;
            let kind = observation
                .kind
                .map_or_else(|| "(no kind)".to_owned(), |kind| kind.to_string());
            *census.entry(kind).or_insert(0) += 1;
        }
        Ok(census)
    }

    /// Every stored observation, of every scope, in the order stored, as [`Stored::observations`]
    /// reads them. The simulator's `record` writes the recording of a device from it, as a crate
    /// that names this adapter must not name `core-app` (ARC-ports-and-adapters).
    ///
    /// # Errors
    ///
    /// Fails when SQLite does, or on an envelope that does not decode.
    pub fn every_observation(&self) -> Result<Vec<Observation>, StoreError> {
        observations(&*self.lock()?, &ObservationQuery::default())
    }

    /// The connection, also after a derivation panicked under the lock: its transaction rolled
    /// back as it dropped, so a unit of work that unwinds leaves the database as it was. Should
    /// that rollback have failed, it is done here, before the connection serves again.
    fn lock(&self) -> Result<MutexGuard<'_, Connection>, StoreError> {
        let poisoned = match self.connection.lock() {
            Ok(connection) => return Ok(connection),
            Err(poisoned) => poisoned,
        };
        let connection = poisoned.into_inner();
        if !connection.is_autocommit() {
            connection.execute_batch("ROLLBACK").map_err(failed)?;
        }
        self.connection.clear_poison();
        Ok(connection)
    }
}

/// Milliseconds since the Unix epoch, before it negative.
fn millis(time: SystemTime) -> i64 {
    match time.duration_since(SystemTime::UNIX_EPOCH) {
        Ok(after) => i64::try_from(after.as_millis()).unwrap_or(i64::MAX),
        Err(before) => i64::try_from(before.duration().as_millis()).map_or(i64::MIN, |ms| -ms),
    }
}

/// What makes two observations about the same thing, encoded: an envelope of only the scope,
/// the subject in a fixed order, and the kind. Protobuf writes its fields in the order of their
/// numbers, so equal envelopes encode to equal bytes.
fn key(observation: &Observation) -> Vec<u8> {
    encoded(observation, observation.kind.clone())
}

/// What makes two observations about the same subject in the same scope, encoded as [`key`]
/// without the kind: a subject ends by it (API-subject-data-ends-after-absence §33, §34).
fn subject_key(observation: &Observation) -> Vec<u8> {
    encoded(observation, None)
}

/// An envelope of only the scope, the subject in a fixed order, and the kind given, encoded.
fn encoded(observation: &Observation, kind: Option<Kind>) -> Vec<u8> {
    let mut subject = observation.subject.clone();
    subject.sort_by(|a, b| (&a.kind, &a.value).cmp(&(&b.kind, &b.value)));
    Observation {
        scope: observation.scope.clone(),
        subject,
        kind,
        ..Observation::default()
    }
    .encode_to_vec()
}

/// The subjects of the batch that answered, by [`subject_key`]
/// (API-subject-data-ends-after-absence §33): the subject of each observation that shows an
/// answer, of another kind than `collect.failure/1` and not a correction by hand, and the subject
/// of each failure beside such an observation of the same scope whose subject holds every
/// identifier of the failure's. It reads the kind and the subject alone, no payload
/// (ARC-protobuf-schemas §5).
fn answered(batch: &Batch) -> BTreeSet<Vec<u8>> {
    let shows = |o: &Observation| !o.is(FAILURE) && !o.is_by_hand();
    let answers: Vec<&Observation> = batch.observations.iter().filter(|o| shows(o)).collect();
    let beside_an_answer = |failure: &Observation| {
        answers.iter().any(|answer| {
            answer.scope == failure.scope
                && failure.subject.iter().all(|i| answer.subject.contains(i))
        })
    };
    batch
        .observations
        .iter()
        .filter(|o| shows(o) || (o.is(FAILURE) && beside_an_answer(o)))
        .map(subject_key)
        .collect()
}

/// Sets the last answer of each subject of the batch that answered to `now_ms`, the stamp of the
/// batch's transaction, also where the batch stores none of its observations
/// (API-subject-data-ends-after-absence §33).
fn answer(tx: &Transaction<'_>, batch: &Batch, now_ms: i64) -> Result<(), StoreError> {
    let mut upsert = tx
        .prepare_cached(
            "INSERT INTO answers (subject, answered_ms) VALUES (?1, ?2)
             ON CONFLICT (subject) DO UPDATE SET answered_ms = excluded.answered_ms",
        )
        .map_err(failed)?;
    for subject in answered(batch) {
        upsert.execute(params![subject, now_ms]).map_err(failed)?;
    }
    Ok(())
}

/// Ends each subject whose last answer is older than `oldest_kept`, and each subject without a
/// last answer whose oldest observation other than a correction by hand is: it deletes the
/// subject's observations but its corrections by hand, and its last answer, and marks each scope
/// it deleted an observation in. It returns how many observations it deleted
/// (API-subject-data-ends-after-absence §33, §34).
fn end(tx: &Transaction<'_>, oldest_kept: i64) -> Result<usize, StoreError> {
    let ended: Vec<Vec<u8>> = {
        let mut statement = tx
            .prepare_cached(
                "SELECT subject FROM answers WHERE answered_ms < ?1
                 UNION
                 SELECT subject FROM observations
                 WHERE by_hand = 0 AND subject NOT IN (SELECT subject FROM answers)
                 GROUP BY subject HAVING MIN(stored_at_ms) < ?1",
            )
            .map_err(failed)?;
        let rows = statement
            .query_map(params![oldest_kept], |row| row.get(0))
            .map_err(failed)?;
        rows.collect::<Result<_, _>>().map_err(failed)?
    };
    let mut mark = tx
        .prepare_cached(
            "INSERT OR IGNORE INTO marks (scope)
             SELECT DISTINCT scope FROM observations WHERE subject = ?1 AND by_hand = 0",
        )
        .map_err(failed)?;
    let mut delete = tx
        .prepare_cached("DELETE FROM observations WHERE subject = ?1 AND by_hand = 0")
        .map_err(failed)?;
    let mut forget = tx
        .prepare_cached("DELETE FROM answers WHERE subject = ?1")
        .map_err(failed)?;
    let mut deleted = 0;
    for subject in &ended {
        mark.execute(params![subject]).map_err(failed)?;
        deleted += delete.execute(params![subject]).map_err(failed)?;
        forget.execute(params![subject]).map_err(failed)?;
    }
    Ok(deleted)
}

/// The step to schema version 10 after its SQL (API-subject-data-ends-after-absence §36): it sets
/// the subject and `by_hand` of each stored observation from its decoded envelope, and stamps each
/// subject with a stored observation other than a correction by hand with `now_ms`, the time of
/// the step by the clock the observations are stamped by. The step so errs towards ending nothing
/// for one retention after it.
fn answers_step(tx: &Transaction<'_>, now_ms: i64) -> Result<(), StoreError> {
    let rows: Vec<(i64, Vec<u8>)> = {
        let mut statement = tx
            .prepare("SELECT seq, envelope FROM observations")
            .map_err(failed)?;
        let rows = statement
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .map_err(failed)?;
        rows.collect::<Result<_, _>>().map_err(failed)?
    };
    let mut set = tx
        .prepare("UPDATE observations SET subject = ?1, by_hand = ?2 WHERE seq = ?3")
        .map_err(failed)?;
    for (seq, envelope) in rows {
        let observation = Observation::decode(envelope.as_slice()).map_err(failed)?;
        set.execute(params![
            subject_key(&observation),
            observation.is_by_hand(),
            seq
        ])
        .map_err(failed)?;
    }
    tx.execute(
        "INSERT INTO answers (subject, answered_ms)
         SELECT DISTINCT subject, ?1 FROM observations WHERE by_hand = 0",
        params![now_ms],
    )
    .map_err(failed)?;
    Ok(())
}

/// The statement of [`observations`] and its parameters: the observations of the scope, if set, in
/// the order they were stored.
fn observation_statement(query: &ObservationQuery) -> (String, Vec<Value>) {
    let (condition, values) = listing::matches(&[(query.scope.as_deref(), "scope = ?n")]);
    (
        format!("SELECT envelope, payload FROM observations WHERE {condition} ORDER BY seq"),
        values,
    )
}

/// The stored observations of one connection that match the query.
fn observations(
    connection: &Connection,
    query: &ObservationQuery,
) -> Result<Vec<Observation>, StoreError> {
    let (select, values) = observation_statement(query);
    let mut statement = connection.prepare_cached(&select).map_err(failed)?;
    let rows = statement
        .query_map(params_from_iter(&values), |row| {
            Ok((row.get::<_, Vec<u8>>(0)?, row.get::<_, Vec<u8>>(1)?))
        })
        .map_err(failed)?;
    let mut found = Vec::new();
    for row in rows {
        let (envelope, payload) = row.map_err(failed)?;
        let mut observation = Observation::decode(envelope.as_slice()).map_err(failed)?;
        observation.payload = payload;
        found.push(observation);
    }
    Ok(found)
}

/// The lists in force of a key as stored: its last complete list, whose entries share the `list`
/// of its first entry, and each incomplete observation stored after that first entry. The
/// repository stores no list placed before a complete list of its batch, so an incomplete
/// observation stored after the first entry of the last complete list belongs to a list placed
/// after it (API-subject-data-ends-after-absence §31).
fn in_force(tx: &Transaction<'_>, key: &[u8]) -> Result<InForce, StoreError> {
    let last: Option<i64> = tx
        .prepare_cached("SELECT MAX(list) FROM observations WHERE key = ?1")
        .and_then(|mut s| s.query_row(params![key], |row| row.get(0)))
        .map_err(failed)?;
    let payloads =
        |sql: &str, values: &[&dyn rusqlite::ToSql]| -> Result<Vec<Vec<u8>>, StoreError> {
            let mut statement = tx.prepare_cached(sql).map_err(failed)?;
            let rows = statement
                .query_map(values, |row| row.get::<_, Vec<u8>>(0))
                .map_err(failed)?;
            rows.collect::<Result<_, _>>().map_err(failed)
        };
    let complete = match last {
        Some(list) => Some(payloads(
            "SELECT payload FROM observations WHERE list = ?1 ORDER BY payload",
            &[&list],
        )?),
        None => None,
    };
    let incomplete = payloads(
        "SELECT payload FROM observations WHERE key = ?1 AND list IS NULL AND seq > ?2",
        &[&key, &last.unwrap_or(0)],
    )?;
    Ok(InForce {
        complete,
        incomplete,
    })
}

/// Stores each observation of the batch that changes the lists in force of its key
/// (API-subject-data-ends-after-absence §31). Each entry of a complete list stored gets the `seq`
/// of the
/// list's first entry as its `list`.
fn store(tx: &Transaction<'_>, batch: &Batch, now_ms: i64) -> Result<Changes, StoreError> {
    let decided = to_store(batch, key, |key| in_force(tx, key))?;
    let mut insert = tx
        .prepare_cached(
            "INSERT INTO observations
                 (scope, key, payload, complete, stored_at_ms, envelope, list, subject, by_hand)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        )
        .map_err(failed)?;
    let mut first_of_list = tx
        .prepare_cached("UPDATE observations SET list = seq WHERE seq = ?1")
        .map_err(failed)?;
    // The `list` of the complete list a key stores in this batch, once its first entry is.
    let mut lists: BTreeMap<Vec<u8>, i64> = BTreeMap::new();
    let mut changes = Changes::default();
    for (observation, store) in batch.observations.iter().zip(decided.each) {
        if store == Store::Not {
            continue;
        }
        let key = key(observation);
        let list = (store == Store::Complete)
            .then(|| lists.get(&key).copied())
            .flatten();
        let envelope = Observation {
            payload: Vec::new(),
            ..observation.clone()
        }
        .encode_to_vec();
        insert
            .execute(params![
                observation.scope,
                key,
                observation.payload,
                observation.complete,
                now_ms,
                envelope,
                list,
                subject_key(observation),
                observation.is_by_hand()
            ])
            .map_err(failed)?;
        if store == Store::Complete && list.is_none() {
            let seq = tx.last_insert_rowid();
            first_of_list.execute(params![seq]).map_err(failed)?;
            lists.insert(key, seq);
        }
        changes.stored.push(observation.id.clone());
        if !changes.scopes.contains(&observation.scope) {
            changes.scopes.push(observation.scope.clone());
        }
    }
    Ok(changes)
}

/// Replaces the results of one derive scope: its devices, the aliases of its devices, and its
/// topology, whose latest locations it stamps at `now_ms` (ARC-moves-kept-by-the-topology §2).
fn replace(
    tx: &Transaction<'_>,
    target: &DeriveScope,
    derived: &Derived,
    now_ms: i64,
) -> Result<(), StoreError> {
    for table in ["devices", "device_aliases"] {
        tx.prepare_cached(&format!(
            "DELETE FROM {table} WHERE module = ?1 AND derive_scope = ?2"
        ))
        .and_then(|mut delete| delete.execute(params![target.module, target.scope]))
        .map_err(failed)?;
    }
    let mut insert = tx
        .prepare_cached(
            "INSERT INTO devices (module, derive_scope, position, id, scope, body)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        )
        .map_err(failed)?;
    let mut insert_alias = tx
        .prepare_cached(
            "INSERT INTO device_aliases (module, derive_scope, id, position, alias, body)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        )
        .map_err(failed)?;
    for (position, device) in derived.devices.iter().enumerate() {
        insert
            .execute(params![
                target.module,
                target.scope,
                i64::try_from(position).map_err(failed)?,
                device.id.0,
                device.scope,
                StoredDevice::from(device.clone()).encode_to_vec()
            ])
            .map_err(failed)?;
        for (position, alias) in device.aliases.iter().enumerate() {
            insert_alias
                .execute(params![
                    target.module,
                    target.scope,
                    device.id.0,
                    i64::try_from(position).map_err(failed)?,
                    alias.id.0,
                    StoredAlias::from(alias.clone()).encode_to_vec()
                ])
                .map_err(failed)?;
        }
    }
    topology::replace(tx, target, &derived.topology, now_ms)
}

/// The results of one derive scope as they were last committed, its devices and its topology in
/// the order derived.
fn derived(connection: &Connection, target: &DeriveScope) -> Result<Derived, StoreError> {
    let mut statement = connection
        .prepare_cached(
            "SELECT module, derive_scope, id, scope, body FROM devices
             WHERE module = ?1 AND derive_scope = ?2 ORDER BY position",
        )
        .map_err(failed)?;
    let rows = statement
        .query_map(params![target.module, target.scope], DeviceRow::read)
        .map_err(failed)?;
    let mut aliases = aliases(connection, &target.module, &target.scope)?;
    let mut devices = Vec::new();
    for row in rows {
        devices.push(row.map_err(failed)?.into_device(&mut aliases)?);
    }
    Ok(Derived {
        devices,
        topology: topology::read(connection, target)?,
    })
}

/// The aliases of the devices of one derive scope, read in one query, by the identifier of the
/// device that holds them, each device's in their position.
fn aliases(
    connection: &Connection,
    module: &str,
    derive_scope: &str,
) -> Result<BTreeMap<String, Vec<Alias>>, StoreError> {
    let mut statement = connection
        .prepare_cached(
            "SELECT id, alias, body FROM device_aliases WHERE module = ?1 AND derive_scope = ?2
             ORDER BY id, position",
        )
        .map_err(failed)?;
    let rows = statement
        .query_map(params![module, derive_scope], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, Vec<u8>>(2)?,
            ))
        })
        .map_err(failed)?;
    let mut by_device: BTreeMap<String, Vec<Alias>> = BTreeMap::new();
    for row in rows {
        let (id, alias, body) = row.map_err(failed)?;
        let stored = StoredAlias::decode(body.as_slice()).map_err(failed)?;
        by_device.entry(id).or_default().push(Alias {
            id: DeviceId(alias),
            first_seen_ms: stored.first_seen_ms,
            evidence: stored.evidence,
        });
    }
    Ok(by_device)
}

/// A row of `devices`, as the columns `module, derive_scope, id, scope, body` select it.
struct DeviceRow {
    module: String,
    derive_scope: String,
    id: String,
    scope: String,
    body: Vec<u8>,
}

impl DeviceRow {
    fn read(row: &rusqlite::Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            module: row.get(0)?,
            derive_scope: row.get(1)?,
            id: row.get(2)?,
            scope: row.get(3)?,
            body: row.get(4)?,
        })
    }

    /// The device of the row, with its aliases taken from those of its derive scope. A device that
    /// holds no alias has no entry there.
    fn into_device(self, aliases: &mut BTreeMap<String, Vec<Alias>>) -> Result<Device, StoreError> {
        let aliases = aliases.remove(&self.id).unwrap_or_default();
        Ok(Device {
            aliases,
            ..StoredDevice::decode(self.body.as_slice())
                .map_err(failed)?
                .into_device(self.id, self.scope)
        })
    }
}

/// The fields of a [`Device`] besides its identifier, its scope, and its aliases, the `body` of its
/// row. The aliases are kept in `device_aliases` alone.
///
/// The conversion from a [`Device`] names each field of the model without `..`, so a field added
/// to the model does not compile here until it is stored.
#[derive(Clone, PartialEq, Message)]
struct StoredDevice {
    #[prost(message, repeated, tag = "1")]
    identifiers: Vec<Identifier>,
    #[prost(string, tag = "2")]
    vendor: String,
    #[prost(string, tag = "3")]
    model: String,
    #[prost(string, tag = "4")]
    device_type: String,
    #[prost(string, repeated, tag = "5")]
    serial_numbers: Vec<String>,
    #[prost(string, repeated, tag = "6")]
    firmware: Vec<String>,
    #[prost(message, repeated, tag = "7")]
    components: Vec<Component>,
    #[prost(message, repeated, tag = "8")]
    interfaces: Vec<Interface>,
    #[prost(string, repeated, tag = "9")]
    addresses: Vec<String>,
    #[prost(message, repeated, tag = "10")]
    address_history: Vec<StoredAddressSeen>,
    #[prost(string, repeated, tag = "11")]
    evidence: Vec<String>,
    #[prost(message, repeated, tag = "12")]
    merges: Vec<StoredMerge>,
    #[prost(message, repeated, tag = "13")]
    conflicts: Vec<StoredConflict>,
    #[prost(int64, tag = "14")]
    first_seen_ms: i64,
    /// Empty in a body of a version before it.
    #[prost(message, repeated, tag = "15")]
    resolved: Vec<StoredResolved>,
    /// Empty in a body of a version before it (API-bridge-and-resolution-entries §35).
    #[prost(message, repeated, tag = "16")]
    vlans: Vec<Vlan>,
    /// Empty in a body of a version before it (API-bridge-and-resolution-entries §35).
    #[prost(message, repeated, tag = "17")]
    bridge_ports: Vec<BridgePort>,
    /// Empty in a body of a version before it (API-bridge-and-resolution-entries §35).
    #[prost(message, repeated, tag = "18")]
    aggregates: Vec<StoredAggregate>,
    /// None in a body of a version before it (API-bridge-and-resolution-entries §35).
    #[prost(message, optional, tag = "19")]
    spanning_tree: Option<SpanningTree>,
}

/// An [`Alias`] besides its identifier, the `body` of its row in `device_aliases`.
#[derive(Clone, PartialEq, Message)]
struct StoredAlias {
    #[prost(int64, tag = "1")]
    first_seen_ms: i64,
    #[prost(string, repeated, tag = "2")]
    evidence: Vec<String>,
}

impl From<Alias> for StoredAlias {
    fn from(alias: Alias) -> Self {
        let Alias {
            id: _,
            first_seen_ms,
            evidence,
        } = alias;
        Self {
            first_seen_ms,
            evidence,
        }
    }
}

/// An [`AddressSeen`] in a [`StoredDevice`].
#[derive(Clone, PartialEq, Message)]
struct StoredAddressSeen {
    #[prost(string, tag = "1")]
    address: String,
    #[prost(int64, tag = "2")]
    first_seen_ms: i64,
    #[prost(int64, tag = "3")]
    last_seen_ms: i64,
}

/// An [`Aggregate`] in a [`StoredDevice`].
#[derive(Clone, PartialEq, Message)]
struct StoredAggregate {
    #[prost(uint32, tag = "1")]
    index: u32,
    #[prost(message, repeated, tag = "2")]
    ports: Vec<AggregatePort>,
}

/// A [`Resolved`] in a [`StoredDevice`].
#[derive(Clone, PartialEq, Message)]
struct StoredResolved {
    #[prost(string, tag = "1")]
    address: String,
    #[prost(string, tag = "2")]
    mac: String,
    #[prost(string, repeated, tag = "3")]
    evidence: Vec<String>,
}

/// A [`Merge`] in a [`StoredDevice`].
#[derive(Clone, PartialEq, Message)]
struct StoredMerge {
    #[prost(message, optional, tag = "1")]
    by: Option<Identifier>,
    #[prost(message, repeated, tag = "2")]
    held: Vec<Identifier>,
    #[prost(message, repeated, tag = "3")]
    joined: Vec<Identifier>,
    #[prost(string, repeated, tag = "4")]
    evidence: Vec<String>,
    #[prost(bool, tag = "5")]
    by_hand: bool,
}

/// A [`Conflict`] in a [`StoredDevice`].
#[derive(Clone, PartialEq, Message)]
struct StoredConflict {
    #[prost(message, optional, tag = "1")]
    identifier: Option<Identifier>,
    #[prost(string, tag = "2")]
    other: String,
    #[prost(string, repeated, tag = "3")]
    evidence: Vec<String>,
}

impl From<Device> for StoredDevice {
    fn from(device: Device) -> Self {
        let Device {
            id: _,
            aliases: _,
            first_seen_ms,
            scope: _,
            identifiers,
            vendor,
            model,
            device_type,
            serial_numbers,
            firmware,
            components,
            interfaces,
            vlans,
            bridge_ports,
            aggregates,
            spanning_tree,
            addresses,
            resolved,
            address_history,
            evidence,
            merges,
            conflicts,
        } = device;
        Self {
            identifiers,
            vendor,
            model,
            device_type,
            serial_numbers,
            firmware,
            components,
            interfaces,
            addresses,
            address_history: address_history.into_iter().map(Into::into).collect(),
            evidence,
            merges: merges.into_iter().map(Into::into).collect(),
            conflicts: conflicts.into_iter().map(Into::into).collect(),
            first_seen_ms,
            resolved: resolved.into_iter().map(Into::into).collect(),
            vlans,
            bridge_ports,
            aggregates: aggregates.into_iter().map(Into::into).collect(),
            spanning_tree,
        }
    }
}

impl From<Aggregate> for StoredAggregate {
    fn from(aggregate: Aggregate) -> Self {
        let Aggregate { index, ports } = aggregate;
        Self { index, ports }
    }
}

impl From<Resolved> for StoredResolved {
    fn from(resolved: Resolved) -> Self {
        let Resolved {
            address,
            mac,
            evidence,
        } = resolved;
        Self {
            address,
            mac,
            evidence,
        }
    }
}

impl From<AddressSeen> for StoredAddressSeen {
    fn from(seen: AddressSeen) -> Self {
        let AddressSeen {
            address,
            first_seen_ms,
            last_seen_ms,
        } = seen;
        Self {
            address,
            first_seen_ms,
            last_seen_ms,
        }
    }
}

impl From<Merge> for StoredMerge {
    fn from(merge: Merge) -> Self {
        let Merge {
            by,
            held,
            joined,
            evidence,
            by_hand,
        } = merge;
        Self {
            by,
            held,
            joined,
            evidence,
            by_hand,
        }
    }
}

impl From<Conflict> for StoredConflict {
    fn from(conflict: Conflict) -> Self {
        let Conflict {
            identifier,
            other,
            evidence,
        } = conflict;
        Self {
            identifier: Some(identifier),
            other: other.0,
            evidence,
        }
    }
}

impl StoredDevice {
    /// The device of the body, without the aliases it does not hold.
    fn into_device(self, id: String, scope: String) -> Device {
        Device {
            id: DeviceId(id),
            aliases: Vec::new(),
            first_seen_ms: self.first_seen_ms,
            scope,
            identifiers: self.identifiers,
            vendor: self.vendor,
            model: self.model,
            device_type: self.device_type,
            serial_numbers: self.serial_numbers,
            firmware: self.firmware,
            components: self.components,
            interfaces: self.interfaces,
            vlans: self.vlans,
            bridge_ports: self.bridge_ports,
            aggregates: self
                .aggregates
                .into_iter()
                .map(|aggregate| Aggregate {
                    index: aggregate.index,
                    ports: aggregate.ports,
                })
                .collect(),
            spanning_tree: self.spanning_tree,
            addresses: self.addresses,
            resolved: self
                .resolved
                .into_iter()
                .map(|resolved| Resolved {
                    address: resolved.address,
                    mac: resolved.mac,
                    evidence: resolved.evidence,
                })
                .collect(),
            address_history: self
                .address_history
                .into_iter()
                .map(|seen| AddressSeen {
                    address: seen.address,
                    first_seen_ms: seen.first_seen_ms,
                    last_seen_ms: seen.last_seen_ms,
                })
                .collect(),
            evidence: self.evidence,
            merges: self
                .merges
                .into_iter()
                .map(|merge| Merge {
                    by: merge.by,
                    held: merge.held,
                    joined: merge.joined,
                    evidence: merge.evidence,
                    by_hand: merge.by_hand,
                })
                .collect(),
            conflicts: self
                .conflicts
                .into_iter()
                .map(|conflict| Conflict {
                    identifier: conflict.identifier.unwrap_or_default(),
                    other: DeviceId(conflict.other),
                    evidence: conflict.evidence,
                })
                .collect(),
        }
    }
}

/// The view of a unit of work, its own uncommitted changes included.
struct Unit<'a>(&'a Transaction<'a>);

impl Stored for Unit<'_> {
    fn observations(&self, query: &ObservationQuery) -> Result<Vec<Observation>, StoreError> {
        observations(self.0, query)
    }

    fn derived(&self, target: &DeriveScope) -> Result<Derived, StoreError> {
        derived(self.0, target)
    }
}

impl Stored for SqliteRepository {
    fn observations(&self, query: &ObservationQuery) -> Result<Vec<Observation>, StoreError> {
        observations(&*self.lock()?, query)
    }

    fn derived(&self, target: &DeriveScope) -> Result<Derived, StoreError> {
        derived(&*self.lock()?, target)
    }
}

/// The two statements of [`Repository::devices`] and their parameters, as [`listing::paged`]
/// gives them: the devices of the scope and of the identifier or alias, each where set.
fn device_statements(filter: &DeviceFilter, page: Page) -> listing::Listing {
    let id = filter.id.as_ref().map(|id| id.0.as_str());
    // The alias term reads `device_aliases_by_alias`, and then `devices_by_id` for the devices it
    // names: `+` keeps SQLite from searching them by the prefix of the primary key instead, which
    // reads every device of their derive scope.
    let condition = listing::matches(&[
        (filter.scope.as_deref(), "scope = ?n"),
        (
            id,
            "(id = ?n OR (id, +module, +derive_scope) IN (
                SELECT alias.id, alias.module, alias.derive_scope FROM device_aliases AS alias
                WHERE alias.alias = ?n))",
        ),
    ]);
    listing::paged(
        "devices",
        "module, derive_scope, id, scope, body",
        "id, module, derive_scope, position",
        condition,
        page,
    )
}

impl Repository for SqliteRepository {
    fn append(&self, batch: &Batch) -> Result<Changes, StoreError> {
        let mut connection = self.lock()?;
        // Dropped without a commit, the transaction rolls back (§4).
        let tx = connection.transaction().map_err(failed)?;
        let now_ms = millis(self.clock.now());
        let changes = store(&tx, batch, now_ms)?;
        answer(&tx, batch, now_ms)?;
        {
            let mut mark = tx
                .prepare_cached("INSERT OR IGNORE INTO marks (scope) VALUES (?1)")
                .map_err(failed)?;
            for scope in &changes.scopes {
                mark.execute(params![scope]).map_err(failed)?;
            }
        }
        tx.commit().map_err(failed)?;
        Ok(changes)
    }

    fn derive(&self, scope: &str, derive: &Derivation<'_>) -> Result<bool, StoreError> {
        let mut connection = self.lock()?;
        // Dropped without a commit, the transaction rolls back, the mark with it (§5).
        let tx = connection.transaction().map_err(failed)?;
        let unmarked = tx
            .prepare_cached("DELETE FROM marks WHERE scope = ?1")
            .and_then(|mut delete| delete.execute(params![scope]))
            .map_err(failed)?;
        if unmarked == 0 {
            return Ok(false);
        }
        let now_ms = millis(self.clock.now());
        for (target, derived) in derive(scope, &Unit(&tx))? {
            replace(&tx, &target, &derived, now_ms)?;
        }
        tx.commit().map_err(failed)?;
        Ok(true)
    }

    fn marked(&self) -> Result<Vec<String>, StoreError> {
        let connection = self.lock()?;
        let mut statement = connection
            .prepare_cached("SELECT scope FROM marks ORDER BY scope")
            .map_err(failed)?;
        let rows = statement
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(failed)?;
        rows.collect::<Result<_, _>>().map_err(failed)
    }

    fn devices(&self, filter: &DeviceFilter, page: Page) -> Result<Paged<Device>, StoreError> {
        let connection = self.lock()?;
        let Paged { items: rows, total } =
            device_statements(filter, page).run(&connection, DeviceRow::read)?;
        // The aliases of each derive scope on the page, read once.
        let mut by_scope: BTreeMap<(String, String), BTreeMap<String, Vec<Alias>>> =
            BTreeMap::new();
        let mut items = Vec::new();
        for row in rows {
            let key = (row.module.clone(), row.derive_scope.clone());
            let aliases = match by_scope.entry(key) {
                Entry::Occupied(entry) => entry.into_mut(),
                Entry::Vacant(entry) => {
                    let aliases = aliases(&connection, &row.module, &row.derive_scope)?;
                    entry.insert(aliases)
                }
            };
            items.push(row.into_device(aliases)?);
        }
        Ok(Paged { items, total })
    }

    fn links(&self, filter: &LinkFilter, page: Page) -> Result<Paged<ScopedLink>, StoreError> {
        topology::links(&*self.lock()?, filter, page)
    }

    fn locations(
        &self,
        filter: &LocationFilter,
        page: Page,
    ) -> Result<Paged<ScopedLocation>, StoreError> {
        topology::locations(&*self.lock()?, filter, page)
    }

    fn moves(&self, filter: &LocationFilter, page: Page) -> Result<Paged<ScopedMove>, StoreError> {
        topology::moves(&*self.lock()?, filter, page)
    }

    fn define_scope(&self, scope: &Scope) -> Result<(), StoreError> {
        settings::define_scope(&*self.lock()?, scope)
    }

    fn scopes(&self) -> Result<Vec<Scope>, StoreError> {
        settings::scopes(&*self.lock()?)
    }
}

impl Tokens for SqliteRepository {
    fn add_token(&self, token: &Token) -> Result<bool, StoreError> {
        settings::add_token(&*self.lock()?, token)
    }

    fn token(&self, hash: &TokenHash) -> Result<Option<Token>, StoreError> {
        settings::token(&*self.lock()?, hash)
    }

    fn tokens(&self) -> Result<Vec<Token>, StoreError> {
        settings::tokens(&*self.lock()?)
    }

    fn revoke_token(&self, name: &Name) -> Result<TokenChange, StoreError> {
        settings::revoke_token(&*self.lock()?, name.as_str())
    }

    fn delete_token(&self, name: &Name) -> Result<TokenChange, StoreError> {
        settings::delete_token(&*self.lock()?, name.as_str())
    }
}

impl CredentialStore for SqliteRepository {
    fn add_sealed(&self, credential: &SealedCredential) -> Result<bool, StoreError> {
        credentials::add(&*self.lock()?, credential)
    }

    fn replace_sealed(&self, credential: &SealedCredential) -> Result<bool, StoreError> {
        credentials::replace(&*self.lock()?, credential)
    }

    fn delete_sealed(&self, name: &str) -> Result<bool, StoreError> {
        credentials::delete(&*self.lock()?, name)
    }

    fn sealed(&self, scope: Option<&str>) -> Result<Vec<SealedCredential>, StoreError> {
        credentials::sealed(&*self.lock()?, scope)
    }

    fn check_value(&self, fresh: &[u8]) -> Result<Vec<u8>, StoreError> {
        credentials::check_value(&*self.lock()?, fresh)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::sync::Arc;

    use core_app::{DeviceFilter, ObservationQuery, Page};
    use core_model::DeviceId;
    use rusqlite::types::Value;
    use rusqlite::{Connection, params_from_iter};

    use super::{SqliteRepository, SystemClock, device_statements, observation_statement};

    /// A connection to a new database of this schema version, and the directory that holds it.
    pub(crate) fn database() -> (tempfile::TempDir, Connection) {
        let dir = tempfile::TempDir::new().unwrap();
        let path = dir.path().join("scout.db");
        drop(SqliteRepository::open(&path, Arc::new(SystemClock)).unwrap());
        let connection = Connection::open(&path).unwrap();
        (dir, connection)
    }

    /// The plan SQLite takes for `sql` with `values`, one line per step.
    pub(crate) fn plan(connection: &Connection, sql: &str, values: &[Value]) -> String {
        connection
            .prepare(&format!("EXPLAIN QUERY PLAN {sql}"))
            .unwrap()
            .query_map(params_from_iter(values), |row| row.get::<_, String>(3))
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap()
            .join("\n")
    }

    /// The plans SQLite takes for the two statements of `devices` with `filter`.
    fn device_plans(filter: &DeviceFilter) -> [String; 2] {
        let (_dir, connection) = database();
        let listing = device_statements(filter, Page::default());
        [
            plan(&connection, &listing.count, listing.filter_values()),
            plan(&connection, &listing.select, &listing.values),
        ]
    }

    fn id() -> Option<DeviceId> {
        Some(DeviceId("d1".into()))
    }

    // Verifies: Q-5
    /// The devices of one scope are found by the scope index, with an identifier set or without
    /// one, and no statement reads every device.
    #[test]
    fn a_device_filter_by_a_scope_reads_the_scope_index() {
        for id in [None, id()] {
            let filter = DeviceFilter {
                scope: Some("lab".into()),
                id,
            };
            for plan in device_plans(&filter) {
                assert!(plan.contains("devices_by_scope (scope=?)"), "{plan}");
                assert!(!plan.contains("SCAN devices"), "{plan}");
                if filter.id.is_some() {
                    assert!(plan.contains("device_aliases_by_alias (alias=?)"), "{plan}");
                    assert!(!plan.contains("CORRELATED"), "{plan}");
                }
            }
        }
    }

    // Verifies: Q-5
    /// The device of an identifier is found by the identifier index, and the device of an alias by
    /// the alias index and then the identifier index, not by reading every device.
    #[test]
    fn a_device_filter_by_an_identifier_or_alias_reads_their_indexes() {
        let filter = DeviceFilter {
            scope: None,
            id: id(),
        };
        for plan in device_plans(&filter) {
            assert_eq!(plan.matches("devices_by_id (id=?)").count(), 2, "{plan}");
            assert!(plan.contains("device_aliases_by_alias (alias=?)"), "{plan}");
            assert!(!plan.contains("SCAN"), "{plan}");
            assert!(!plan.contains("derive_scope=?"), "{plan}");
        }
    }

    // Verifies: Q-5
    /// The observations of one scope are found by the scope index, in the order they were stored.
    #[test]
    fn an_observation_query_by_a_scope_reads_the_scope_index() {
        let (_dir, connection) = database();
        let (select, values) = observation_statement(&ObservationQuery {
            scope: Some("lab".into()),
        });
        let plan = plan(&connection, &select, &values);
        assert!(plan.contains("observations_by_scope (scope=?)"), "{plan}");
        assert!(!plan.contains("SCAN"), "{plan}");
        assert!(!plan.contains("TEMP B-TREE"), "{plan}");
    }
}
