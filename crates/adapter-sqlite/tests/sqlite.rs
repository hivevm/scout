//! What the SQLite adapter gives beyond the port: a database file that outlives the process, its
//! schema version, and pruning by the time each change was stored.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime};

use adapter_sqlite::{Clock, DEFAULT_RETENTION, SqliteRepository};
use core_app::{
    Changes, DeriveScope, Derived, DeviceFilter, ObservationQuery, Page, Repository, StoreError,
    StoredObservations,
};
use core_model::schema::discovery::reachable::v1::Reachable;
use core_model::{Batch, Identifier, Kind, Observation};
use prost::Message;
use tempfile::TempDir;

const DAY: Duration = Duration::from_secs(24 * 60 * 60);

/// A clock the test moves forward by hand.
struct TestClock(AtomicU64);

impl TestClock {
    fn new() -> Arc<Self> {
        Arc::new(Self(AtomicU64::new(1_766_400_000_000)))
    }

    fn advance(&self, by: Duration) {
        let millis = u64::try_from(by.as_millis()).unwrap();
        self.0.fetch_add(millis, Ordering::SeqCst);
    }
}

impl Clock for TestClock {
    fn now(&self) -> SystemTime {
        SystemTime::UNIX_EPOCH + Duration::from_millis(self.0.load(Ordering::SeqCst))
    }
}

fn open(path: &Path, clock: Arc<TestClock>) -> SqliteRepository {
    SqliteRepository::open(path, clock).unwrap()
}

/// A `discovery.reachable/1` observation about `subject`, whose payload names `address`.
fn reachable(id: &str, subject: &str, address: &str) -> Observation {
    Observation {
        id: id.into(),
        scope: "lab".into(),
        subject: vec![Identifier::of("address", subject)],
        kind: Some(Kind::of("discovery.reachable", 1)),
        payload: Reachable {
            address: address.into(),
        }
        .encode_to_vec(),
        ..Observation::default()
    }
}

fn store(repository: &SqliteRepository, observation: Observation) -> Changes {
    let nothing = |_: &Changes, _: &dyn StoredObservations| Ok(Vec::new());
    let batch = Batch {
        observations: vec![observation],
    };
    repository.append(&batch, &nothing).unwrap()
}

fn ids(repository: &SqliteRepository) -> Vec<String> {
    repository
        .observations(&ObservationQuery::default())
        .unwrap()
        .into_iter()
        .map(|o| o.id)
        .collect()
}

// Verifies: API-sqlite-transaction-per-batch
#[test]
fn a_reopened_database_holds_what_was_stored() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("scout.db");
    // Every field of the device, so that the file holds them all across the restart.
    let device = core_app::contract::device("d1", "lab");
    {
        let repository = open(&path, TestClock::new());
        let results = vec![(
            DeriveScope {
                module: "inventory".into(),
                scope: "lab".into(),
            },
            Derived {
                devices: vec![device.clone()],
            },
        )];
        let derive = |_: &Changes, _: &dyn StoredObservations| Ok(results.clone());
        let batch = Batch {
            observations: vec![reachable("o1", "192.0.2.10", "192.0.2.10")],
        };
        repository.append(&batch, &derive).unwrap();
    }
    let repository = open(&path, TestClock::new());
    assert_eq!(ids(&repository), ["o1"]);
    let devices = repository
        .devices(&DeviceFilter::default(), Page::default())
        .unwrap();
    assert_eq!(devices.items, [device]);
    let again = store(&repository, reachable("o2", "192.0.2.10", "192.0.2.10"));
    assert_eq!(again, Changes::default());
}

// Verifies: API-sqlite-transaction-per-batch
#[test]
fn a_database_of_an_unknown_schema_version_is_refused() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("scout.db");
    drop(open(&path, TestClock::new()));
    rusqlite_set_user_version(&path, 99);
    let error = SqliteRepository::open(&path, TestClock::new())
        .err()
        .expect("the database is refused");
    assert_eq!(error, StoreError("unknown schema version 99".into()));
}

/// Sets the schema version of a database file as a later release might have left it.
fn rusqlite_set_user_version(path: &Path, version: u32) {
    let connection = rusqlite::Connection::open(path).unwrap();
    connection
        .pragma_update(None, "user_version", version)
        .unwrap();
}

// Verifies: API-sqlite-transaction-per-batch
#[test]
fn pruning_at_the_default_retention_keeps_the_latest_state_of_each_subject() {
    let dir = TempDir::new().unwrap();
    let clock = TestClock::new();
    let repository = open(&dir.path().join("scout.db"), clock.clone());
    store(&repository, reachable("o1", "192.0.2.10", "192.0.2.10"));
    store(&repository, reachable("o2", "192.0.2.10", "192.0.2.11"));
    store(&repository, reachable("o3", "192.0.2.20", "192.0.2.20"));
    clock.advance(60 * DAY);
    store(&repository, reachable("o4", "192.0.2.10", "192.0.2.12"));
    clock.advance(31 * DAY);

    assert_eq!(repository.prune(DEFAULT_RETENTION).unwrap(), 2);

    assert_eq!(ids(&repository), ["o3", "o4"]);
    let unchanged = store(&repository, reachable("o5", "192.0.2.20", "192.0.2.20"));
    assert_eq!(unchanged, Changes::default());
}

// Verifies: API-sqlite-transaction-per-batch
#[test]
fn pruning_at_a_retention_of_30_days_removes_older_changes() {
    let dir = TempDir::new().unwrap();
    let clock = TestClock::new();
    let repository = open(&dir.path().join("scout.db"), clock.clone());
    store(&repository, reachable("o1", "192.0.2.10", "192.0.2.10"));
    store(&repository, reachable("o2", "192.0.2.10", "192.0.2.11"));
    clock.advance(5 * DAY);
    store(&repository, reachable("o3", "192.0.2.20", "192.0.2.20"));
    store(&repository, reachable("o4", "192.0.2.20", "192.0.2.21"));
    clock.advance(26 * DAY);

    assert_eq!(repository.prune(DEFAULT_RETENTION).unwrap(), 0);
    assert_eq!(repository.prune(30 * DAY).unwrap(), 1);

    assert_eq!(ids(&repository), ["o2", "o3", "o4"]);
}

/// The bytes of a recorded file: hexadecimal digits, with `#` starting a comment.
fn recorded(name: &str) -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/recorded")
        .join(name);
    let text = std::fs::read_to_string(&path).unwrap();
    let digits: String = text
        .lines()
        .map(|line| line.split('#').next().unwrap_or(""))
        .flat_map(str::split_whitespace)
        .collect();
    (0..digits.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&digits[i..i + 2], 16).unwrap())
        .collect()
}

// Verifies: API-sqlite-transaction-per-batch
/// A device body as schema version 1 stored it still decodes to every field of the device, so a
/// changed tag of `StoredDevice` fails here before it breaks a database.
#[test]
fn a_recorded_device_body_of_schema_version_1_still_decodes() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("scout.db");
    drop(open(&path, TestClock::new()));
    let connection = rusqlite::Connection::open(&path).unwrap();
    connection
        .execute(
            "INSERT INTO devices (module, derive_scope, position, id, scope, body)
             VALUES ('inventory', 'lab', 0, 'd1', 'lab', ?1)",
            [recorded("stored-device.v1.hex")],
        )
        .unwrap();
    drop(connection);
    let repository = open(&path, TestClock::new());
    let devices = repository
        .devices(&DeviceFilter::default(), Page::default())
        .unwrap();
    assert_eq!(devices.items, [core_app::contract::device("d1", "lab")]);
}
