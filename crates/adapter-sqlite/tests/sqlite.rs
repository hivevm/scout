//! What the SQLite adapter gives beyond the port: a database file that outlives the process, its
//! schema version, and pruning by the time each change was stored.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime};

use adapter_sqlite::{Clock, DEFAULT_RETENTION, SqliteRepository};
use core_app::LocationFilter;
use core_app::contract::FakeSealer;
use core_app::{
    Changes, Credentials, Derivation, DeriveScope, Derived, DeviceFilter, Keyring, LinkFilter,
    ObservationQuery, Page, Repository, StoreError, Stored,
};
use core_model::schema::discovery::reachable::v1::Reachable;
use core_model::{
    AddressRange, Auth, Batch, Cipher, Credential, Device, DeviceId, Digest, Identifier, Kind,
    Name, Observation, Privacy, Scope, Secret, Security, Source,
};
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

/// A `discovery.reachable/1` observation about `subject`, whose payload names `address`: a complete
/// list of one, as a source sends it, which replaces the earlier one of its subject.
fn reachable(id: &str, subject: &str, address: &str) -> Observation {
    Observation {
        complete: true,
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
    let batch = Batch {
        observations: vec![observation],
    };
    repository.append(&batch).unwrap()
}

/// `subject` answers again with an entry it holds in force, naming `address`, which stores
/// nothing: its last answer is now, so a prune within the retention after it does not end it
/// (API-subject-data-ends-after-absence §33, §34).
fn answers_again(repository: &SqliteRepository, subject: &str, address: &str) {
    let again = Observation {
        complete: false,
        ..reachable("again", subject, address)
    };
    assert_eq!(store(repository, again), Changes::default());
}

/// Stores the batch, then derives `lab` by `derive` where the batch marked it.
fn append_and_derive(
    repository: &SqliteRepository,
    batch: &Batch,
    derive: &Derivation<'_>,
) -> Result<Changes, StoreError> {
    let changes = repository.append(batch)?;
    repository.derive("lab", derive)?;
    Ok(changes)
}

fn ids(repository: &SqliteRepository) -> Vec<String> {
    repository
        .observations(&ObservationQuery::default())
        .unwrap()
        .into_iter()
        .map(|o| o.id)
        .collect()
}

// Verifies: API-subject-data-ends-after-absence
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
                ..Derived::default()
            },
        )];
        let derive = |_: &str, _: &dyn Stored| Ok(results.clone());
        let batch = Batch {
            observations: vec![reachable("o1", "192.0.2.10", "192.0.2.10")],
        };
        append_and_derive(&repository, &batch, &derive).unwrap();
        let mut office = reachable("o3", "192.0.2.10", "192.0.2.10");
        office.scope = "office".into();
        store(&repository, office);
    }
    let repository = open(&path, TestClock::new());
    assert_eq!(ids(&repository), ["o1", "o3"]);
    assert_eq!(
        repository.marked().unwrap(),
        ["office"],
        "the mark outlives the process"
    );
    let devices = repository
        .devices(&DeviceFilter::default(), Page::default())
        .unwrap();
    assert_eq!(devices.items, [device]);
    let again = store(&repository, reachable("o2", "192.0.2.10", "192.0.2.10"));
    assert_eq!(again, Changes::default());
}

// Verifies: API-subject-data-ends-after-absence
/// The file holds a payload once: in its own column, and not in the envelope beside it. No query
/// of the port tells this apart, since the reading sets the payload from its column.
#[test]
fn a_stored_envelope_holds_no_payload() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("scout.db");
    let observation = reachable("o1", "192.0.2.10", "192.0.2.10");
    store(&open(&path, TestClock::new()), observation.clone());
    let connection = rusqlite::Connection::open(&path).unwrap();
    let (envelope, payload): (Vec<u8>, Vec<u8>) = connection
        .query_row("SELECT envelope, payload FROM observations", [], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })
        .unwrap();
    assert_eq!(payload, observation.payload);
    let envelope = Observation::decode(envelope.as_slice()).unwrap();
    let without = Observation {
        payload: Vec::new(),
        ..observation
    };
    assert_eq!(envelope, without);
}

// Verifies: API-subject-data-ends-after-absence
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

// Verifies: API-subject-data-ends-after-absence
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
    answers_again(&repository, "192.0.2.20", "192.0.2.20");
    clock.advance(31 * DAY);

    assert_eq!(repository.prune(DEFAULT_RETENTION).unwrap(), 2);

    assert_eq!(ids(&repository), ["o3", "o4"]);
    let unchanged = store(&repository, reachable("o5", "192.0.2.20", "192.0.2.20"));
    assert_eq!(unchanged, Changes::default());
}

// Verifies: API-subject-data-ends-after-absence
#[test]
fn pruning_at_a_retention_of_30_days_removes_older_changes() {
    let dir = TempDir::new().unwrap();
    let clock = TestClock::new();
    let repository = open(&dir.path().join("scout.db"), clock.clone());
    store(&repository, reachable("o1", "192.0.2.10", "192.0.2.10"));
    store(&repository, reachable("o2", "192.0.2.10", "192.0.2.11"));
    clock.advance(5 * DAY);
    answers_again(&repository, "192.0.2.10", "192.0.2.11");
    store(&repository, reachable("o3", "192.0.2.20", "192.0.2.20"));
    store(&repository, reachable("o4", "192.0.2.20", "192.0.2.21"));
    clock.advance(26 * DAY);

    assert_eq!(repository.prune(DEFAULT_RETENTION).unwrap(), 0);
    assert_eq!(repository.prune(30 * DAY).unwrap(), 1);

    assert_eq!(ids(&repository), ["o2", "o3", "o4"]);
    assert_eq!(
        repository.marked().unwrap(),
        ["lab"],
        "pruning leaves the mark"
    );
}

/// The lines of a recorded file without their comments, which `#` starts.
fn recorded_lines(name: &str) -> Vec<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/recorded")
        .join(name);
    std::fs::read_to_string(&path)
        .unwrap()
        .lines()
        .map(|line| line.split('#').next().unwrap_or("").to_owned())
        .collect()
}

/// The bytes of hexadecimal digits, with whitespace between them.
fn bytes(text: &str) -> Vec<u8> {
    let digits: String = text.split_whitespace().collect();
    (0..digits.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&digits[i..i + 2], 16).unwrap())
        .collect()
}

/// The bytes of a recorded file: hexadecimal digits, with `#` starting a comment.
fn recorded(name: &str) -> Vec<u8> {
    bytes(&recorded_lines(name).concat())
}

/// The bodies of a recorded file of one body per line.
fn recorded_bodies(name: &str) -> Vec<Vec<u8>> {
    recorded_lines(name)
        .iter()
        .filter(|line| !line.trim().is_empty())
        .map(|line| bytes(line))
        .collect()
}

// Verifies: API-subject-data-ends-after-absence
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
    // Schema version 1 knew no aliases and no time first seen.
    // A body of a version before the resolved addresses decodes them as empty.
    let device = Device {
        aliases: Vec::new(),
        first_seen_ms: 0,
        resolved: Vec::new(),
        vlans: Vec::new(),
        bridge_ports: Vec::new(),
        aggregates: Vec::new(),
        spanning_tree: None,
        ..core_app::contract::device("d1", "lab")
    };
    assert_eq!(devices.items, [device]);
}

fn inventory() -> DeriveScope {
    DeriveScope {
        module: "inventory".into(),
        scope: "lab".into(),
    }
}

/// The results of the inventory in `lab`, as the next derivation reads them.
fn earlier(repository: &SqliteRepository) -> Derived {
    derived_of(repository, &inventory())
}

/// The results of `target`, as the next derivation reads them.
fn derived_of(repository: &SqliteRepository, target: &DeriveScope) -> Derived {
    read_derived(repository, target).unwrap()
}

/// The results of `target` as the next derivation reads them, or why they cannot be read.
fn read_derived(
    repository: &SqliteRepository,
    target: &DeriveScope,
) -> Result<Derived, StoreError> {
    repository.derived(target)
}

// Verifies: API-subject-data-ends-after-absence
#[test]
fn pruning_leaves_the_results() {
    let dir = TempDir::new().unwrap();
    let clock = TestClock::new();
    let repository = open(&dir.path().join("scout.db"), clock.clone());
    let results = Derived {
        devices: vec![core_app::contract::device("d1", "lab")],
        topology: core_app::contract::topology(""),
    };
    let derive = |_: &str, _: &dyn Stored| Ok(vec![(inventory(), results.clone())]);
    let batch = Batch {
        observations: vec![reachable("o1", "192.0.2.10", "192.0.2.10")],
    };
    append_and_derive(&repository, &batch, &derive).unwrap();
    store(&repository, reachable("o2", "192.0.2.10", "192.0.2.11"));
    clock.advance(91 * DAY);
    answers_again(&repository, "192.0.2.10", "192.0.2.11");

    assert_eq!(repository.prune(DEFAULT_RETENTION).unwrap(), 1);
    assert_eq!(
        repository.marked().unwrap(),
        ["lab"],
        "pruning leaves the mark"
    );

    assert_eq!(earlier(&repository), results);
    let by_alias = DeviceFilter {
        id: Some(DeviceId("d1-was".into())),
        ..DeviceFilter::default()
    };
    let found = repository.devices(&by_alias, Page::default()).unwrap();
    assert_eq!(found.items, results.devices);
}

/// The tables of schema version 1, as that version created them.
const SCHEMA_V1: &str = "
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
PRAGMA user_version = 1;
";

// Verifies: API-subject-data-ends-after-absence
/// A database of schema version 1 opens, and its results carry over: listed, found by their
/// identifier, and read by the next derivation.
#[test]
fn a_database_of_schema_version_1_opens_with_its_results() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("scout.db");
    let connection = rusqlite::Connection::open(&path).unwrap();
    connection.execute_batch(SCHEMA_V1).unwrap();
    connection
        .execute(
            "INSERT INTO devices (module, derive_scope, position, id, scope, body)
             VALUES ('inventory', 'lab', 0, 'd1', 'lab', ?1)",
            [recorded("stored-device.v1.hex")],
        )
        .unwrap();
    drop(connection);
    let device = Device {
        aliases: Vec::new(),
        first_seen_ms: 0,
        resolved: Vec::new(),
        vlans: Vec::new(),
        bridge_ports: Vec::new(),
        aggregates: Vec::new(),
        spanning_tree: None,
        ..core_app::contract::device("d1", "lab")
    };

    let repository = open(&path, TestClock::new());

    let by_id = DeviceFilter {
        id: Some(DeviceId("d1".into())),
        ..DeviceFilter::default()
    };
    let found = repository.devices(&by_id, Page::default()).unwrap();
    assert_eq!(found.items, std::slice::from_ref(&device));
    assert_eq!(
        earlier(&repository),
        Derived {
            devices: vec![device],
            ..Derived::default()
        }
    );
    drop(repository);
    let reopened = open(&path, TestClock::new());
    assert_eq!(reopened.devices(&by_id, Page::default()).unwrap().total, 1);
}

/// One entry of a complete list of the subject at `192.0.2.10`, sent in `run`, whose payload names
/// `address`.
fn listed(id: &str, run: &str, address: &str) -> Observation {
    Observation {
        source: Some(Source {
            run: run.into(),
            ..Source::default()
        }),
        complete: true,
        ..reachable(id, "192.0.2.10", address)
    }
}

fn store_all(repository: &SqliteRepository, observations: Vec<Observation>) -> Changes {
    repository.append(&Batch { observations }).unwrap()
}

// Verifies: API-subject-data-ends-after-absence G-17
/// Pruning keeps every entry of the last complete list of a key, which is its latest state, and
/// the same list sent again is still found unchanged.
#[test]
fn pruning_keeps_the_whole_last_complete_list() {
    let dir = TempDir::new().unwrap();
    let clock = TestClock::new();
    let repository = open(&dir.path().join("scout.db"), clock.clone());
    store_all(&repository, vec![listed("o1", "r1", "192.0.2.1")]);
    store_all(
        &repository,
        vec![
            listed("o2", "r2", "192.0.2.1"),
            listed("o3", "r2", "192.0.2.2"),
        ],
    );
    clock.advance(91 * DAY);
    answers_again(&repository, "192.0.2.10", "192.0.2.1");

    assert_eq!(repository.prune(DEFAULT_RETENTION).unwrap(), 1);

    assert_eq!(ids(&repository), ["o2", "o3"]);
    let same = vec![
        listed("o4", "r3", "192.0.2.2"),
        listed("o5", "r3", "192.0.2.1"),
    ];
    assert_eq!(store_all(&repository, same), Changes::default());
}

// Verifies: API-subject-data-ends-after-absence G-17
/// Pruning keeps the last complete list of a key whole also when an incomplete entry was stored
/// after it: the latest state of the key is that list and every entry stored after it.
#[test]
fn pruning_keeps_the_last_complete_list_when_an_incomplete_entry_follows_it() {
    let dir = TempDir::new().unwrap();
    let clock = TestClock::new();
    let repository = open(&dir.path().join("scout.db"), clock.clone());
    store_all(&repository, vec![listed("o1", "r1", "192.0.2.9")]);
    store_all(
        &repository,
        vec![
            listed("o2", "r2", "192.0.2.1"),
            listed("o3", "r2", "192.0.2.2"),
            listed("o4", "r2", "192.0.2.3"),
        ],
    );
    let added = Observation {
        complete: false,
        ..reachable("o5", "192.0.2.10", "192.0.2.4")
    };
    store(&repository, added);
    clock.advance(91 * DAY);
    answers_again(&repository, "192.0.2.10", "192.0.2.4");

    assert_eq!(repository.prune(DEFAULT_RETENTION).unwrap(), 1);

    assert_eq!(ids(&repository), ["o2", "o3", "o4", "o5"]);
}

// Verifies: API-subject-data-ends-after-absence G-17
/// A database of schema version 2 opens with each complete list it stored in one batch as one
/// list, so the same list sent again is not stored.
#[test]
fn a_database_of_schema_version_2_keeps_its_complete_lists() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("scout.db");
    let list = |run: &str, first: &str, second: &str| {
        vec![
            listed(first, run, "192.0.2.1"),
            listed(second, run, "192.0.2.2"),
        ]
    };
    {
        let repository = open(&path, TestClock::new());
        store_all(&repository, list("r1", "o1", "o2"));
    }
    // What version 2 held: the same rows without the column of their list, and no topology.
    let connection = rusqlite::Connection::open(&path).unwrap();
    drop_topology(&connection);
    connection
        .execute_batch(
            "DROP INDEX observations_by_list;
             ALTER TABLE observations DROP COLUMN list;
             PRAGMA user_version = 2;",
        )
        .unwrap();
    drop(connection);

    let repository = open(&path, TestClock::new());

    assert_eq!(
        store_all(&repository, list("r2", "o3", "o4")),
        Changes::default()
    );
    assert_eq!(ids(&repository), ["o1", "o2"]);
}

// Verifies: ARC-topology-derives-after-the-inventory API-subject-data-ends-after-absence
/// A database of schema version 3 opens with its devices, and then stores and lists a topology.
#[test]
fn a_database_of_schema_version_3_opens_with_its_devices_and_stores_a_topology() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("scout.db");
    let devices = Derived {
        devices: vec![core_app::contract::device("d1", "lab")],
        ..Derived::default()
    };
    let derive_into =
        |repository: &SqliteRepository, id: &str, results: Vec<(DeriveScope, Derived)>| {
            let derive = move |_: &str, _: &dyn Stored| Ok(results.clone());
            let batch = Batch {
                observations: vec![reachable(id, id, "192.0.2.10")],
            };
            append_and_derive(repository, &batch, &derive).unwrap();
        };
    {
        let repository = open(&path, TestClock::new());
        derive_into(&repository, "o1", vec![(inventory(), devices.clone())]);
    }
    // What version 3 held: the same rows without the tables of the topology.
    let connection = rusqlite::Connection::open(&path).unwrap();
    drop_topology(&connection);
    connection
        .execute_batch("PRAGMA user_version = 3;")
        .unwrap();
    drop(connection);

    let repository = open(&path, TestClock::new());

    assert_eq!(earlier(&repository), devices);
    let topology = DeriveScope {
        module: "topology".into(),
        scope: "lab".into(),
    };
    let derived = Derived {
        topology: core_app::contract::topology(""),
        ..Derived::default()
    };
    derive_into(&repository, "o2", vec![(topology, derived.clone())]);
    let listed = repository
        .links(&LinkFilter::default(), Page::default())
        .unwrap();
    let links: Vec<_> = listed.items.into_iter().map(|scoped| scoped.link).collect();
    assert_eq!(links, derived.topology.links);
}

/// Drops the table of the marks, which schema versions before 8 lacked.
/// It drops the tables of the latest locations and the moves first, which versions before 9 lacked.
fn drop_marks(connection: &rusqlite::Connection) {
    drop_moves(connection);
    connection.execute_batch("DROP TABLE marks;").unwrap();
}

/// Drops the last answers, which schema versions before 10 lacked: the table `answers`, and the
/// columns `subject` and `by_hand` of `observations` with their index.
fn drop_answers(connection: &rusqlite::Connection) {
    connection
        .execute_batch(
            "DROP TABLE answers;
             DROP INDEX observations_by_subject;
             ALTER TABLE observations DROP COLUMN subject;
             ALTER TABLE observations DROP COLUMN by_hand;",
        )
        .unwrap();
}

/// Drops the tables of the latest locations and the moves, which schema versions before 9 lacked.
/// It drops the last answers first, which versions before 10 lacked.
fn drop_moves(connection: &rusqlite::Connection) {
    drop_answers(connection);
    connection
        .execute_batch("DROP TABLE locations; DROP TABLE moves;")
        .unwrap();
}

// Verifies: ARC-moves-kept-by-the-topology G-7
/// A database of schema version 8 with devices and links opens, migrates to version 9, and keeps
/// them; it then stores and lists latest locations and moves.
#[test]
fn a_database_of_version_8_migrates_and_keeps_its_results() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("scout.db");
    let inventory_results = Derived {
        devices: vec![core_app::contract::device("d1", "lab")],
        ..Derived::default()
    };
    let topology = DeriveScope {
        module: "topology".into(),
        scope: "lab".into(),
    };
    let links = Derived {
        topology: core_app::contract::topology(""),
        ..Derived::default()
    };
    let derive_into = |repository: &SqliteRepository, id: &str, results: Vec<_>| {
        let derive = move |_: &str, _: &dyn Stored| Ok(results.clone());
        let batch = Batch {
            observations: vec![reachable(id, id, "192.0.2.10")],
        };
        append_and_derive(repository, &batch, &derive).unwrap();
    };
    {
        let repository = open(&path, TestClock::new());
        derive_into(
            &repository,
            "o1",
            vec![
                (inventory(), inventory_results.clone()),
                (topology.clone(), links.clone()),
            ],
        );
    }
    // What version 8 held: the same rows without the tables of the locations and the moves.
    let connection = rusqlite::Connection::open(&path).unwrap();
    drop_moves(&connection);
    connection
        .execute_batch("PRAGMA user_version = 8;")
        .unwrap();
    drop(connection);

    let repository = open(&path, TestClock::new());

    let version: u32 = rusqlite::Connection::open(&path)
        .unwrap()
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap();
    assert_eq!(version, 10);
    assert_eq!(earlier(&repository), inventory_results);
    assert_eq!(derived_of(&repository, &topology), links);
    let listed = repository
        .links(&LinkFilter::default(), Page::default())
        .unwrap();
    assert_eq!(listed.total, links.topology.links.len());
    let moved = Derived {
        topology: core_app::contract::moves(""),
        ..Derived::default()
    };
    derive_into(&repository, "o2", vec![(topology.clone(), moved.clone())]);
    assert_eq!(derived_of(&repository, &topology), moved);
    let listed = repository
        .moves(&LocationFilter::default(), Page::default())
        .unwrap();
    assert_eq!(listed.total, moved.topology.moves.len());
}

// Verifies: API-subject-data-ends-after-absence
/// A database of schema version 9 with stored observations, results, and a mark opens on the
/// clock supplied, migrates to version 10, and keeps its results and its mark. Each subject with a
/// stored observation other than a correction by hand takes the time of the step as its last
/// answer, under its own key, though its observations are 200 days older. One of the two subjects
/// answers again within the retention: a prune at exactly the retention after the step ends none,
/// one a millisecond later ends the other alone, and one past the retention after the new answer
/// ends the subject that answered. The merge and the link set by hand, corrections by hand, stay.
#[test]
fn a_database_of_version_9_stamps_each_subject_with_the_time_of_the_step() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("scout.db");
    let clock = TestClock::new();
    let results = Derived {
        devices: vec![core_app::contract::device("d1", "lab")],
        ..Derived::default()
    };
    let (name, version) = core_model::kinds::CORRECTION;
    let correction = Observation {
        subject: vec![
            Identifier::of("address", "192.0.2.10"),
            Identifier::of("address", "192.0.2.99"),
        ],
        kind: Some(Kind::of(name, version)),
        ..reachable("c1", "192.0.2.10", "192.0.2.10")
    };
    let (name, version) = core_model::kinds::LINK_CORRECTION;
    let link = Observation {
        subject: vec![
            Identifier::of("device", "device-a"),
            Identifier::of("interface", "1"),
            Identifier::of("device", "device-b"),
            Identifier::of("interface", "2"),
        ],
        kind: Some(Kind::of(name, version)),
        ..reachable("l1", "192.0.2.10", "192.0.2.10")
    };
    {
        let repository = open(&path, clock.clone());
        let derive = |_: &str, _: &dyn Stored| Ok(vec![(inventory(), results.clone())]);
        let batch = Batch {
            observations: vec![reachable("o1", "192.0.2.10", "192.0.2.10")],
        };
        append_and_derive(&repository, &batch, &derive).unwrap();
        store(&repository, reachable("o2", "192.0.2.20", "192.0.2.20"));
        store(&repository, correction);
        store(&repository, link);
    }
    // What version 9 held: the same rows without the last answers.
    let connection = rusqlite::Connection::open(&path).unwrap();
    drop_answers(&connection);
    connection
        .execute_batch("PRAGMA user_version = 9;")
        .unwrap();
    drop(connection);

    clock.advance(200 * DAY);
    let repository = open(&path, clock.clone());

    let version: u32 = rusqlite::Connection::open(&path)
        .unwrap()
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap();
    assert_eq!(version, 10);
    assert_eq!(earlier(&repository), results);
    assert_eq!(repository.marked().unwrap(), ["lab"]);
    clock.advance(10 * DAY);
    answers_again(&repository, "192.0.2.20", "192.0.2.20");
    clock.advance(20 * DAY);
    assert_eq!(repository.prune(30 * DAY).unwrap(), 0);
    assert_eq!(ids(&repository), ["o1", "o2", "c1", "l1"]);
    clock.advance(Duration::from_millis(1));
    assert_eq!(repository.prune(30 * DAY).unwrap(), 1);
    assert_eq!(ids(&repository), ["o2", "c1", "l1"]);
    clock.advance(10 * DAY);
    assert_eq!(repository.prune(30 * DAY).unwrap(), 1);
    assert_eq!(ids(&repository), ["c1", "l1"]);
    assert_eq!(earlier(&repository), results, "the prune deletes no result");
}

/// Drops the tables of the credentials, which schema versions before 7 lacked, and the table of
/// the marks, which versions before 8 lacked.
fn drop_credentials(connection: &rusqlite::Connection) {
    drop_marks(connection);
    connection
        .execute_batch("DROP TABLE credentials; DROP TABLE credential_check;")
        .unwrap();
}

/// Drops the index of the devices by their scope, which schema versions before 6 lacked, and the
/// tables of the credentials, which versions before 7 lacked.
fn drop_devices_by_scope(connection: &rusqlite::Connection) {
    drop_credentials(connection);
    connection
        .execute_batch("DROP INDEX devices_by_scope;")
        .unwrap();
}

/// Drops the tables of the scopes and the tokens, which schema versions before 5 lacked, and what
/// versions 6 and 7 added.
fn drop_settings(connection: &rusqlite::Connection) {
    drop_devices_by_scope(connection);
    connection
        .execute_batch("DROP TABLE scopes; DROP TABLE tokens;")
        .unwrap();
}

// Verifies: API-subject-data-ends-after-absence
/// A database of schema version 5 opens with its devices and gains the index of their scope, and a
/// filter by their scope lists them.
#[test]
fn a_database_of_schema_version_5_opens_and_lists_its_devices_by_scope() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("scout.db");
    let devices = vec![core_app::contract::device("d1", "lab")];
    {
        let repository = open(&path, TestClock::new());
        let results = vec![(
            inventory(),
            Derived {
                devices: devices.clone(),
                ..Derived::default()
            },
        )];
        let derive = move |_: &str, _: &dyn Stored| Ok(results.clone());
        let batch = Batch {
            observations: vec![reachable("o1", "o1", "192.0.2.10")],
        };
        append_and_derive(&repository, &batch, &derive).unwrap();
    }
    // What version 5 held: the same rows without the index of the devices by their scope.
    let connection = rusqlite::Connection::open(&path).unwrap();
    drop_devices_by_scope(&connection);
    connection
        .execute_batch("PRAGMA user_version = 5;")
        .unwrap();
    drop(connection);

    let repository = open(&path, TestClock::new());

    let connection = rusqlite::Connection::open(&path).unwrap();
    let indexed: bool = connection
        .query_row(
            "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE name = 'devices_by_scope')",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert!(indexed);
    let filter = DeviceFilter {
        scope: Some("lab".into()),
        id: None,
    };
    let listed = repository.devices(&filter, Page::default()).unwrap();
    assert_eq!(listed.items, devices);
}

// Verifies: API-rest-on-axum-with-tokens API-subject-data-ends-after-absence
/// A database of schema version 4 opens with its devices and its links, and then keeps scopes and
/// tokens.
#[test]
fn a_database_of_schema_version_4_opens_with_its_results_and_keeps_scopes_and_tokens() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("scout.db");
    let derived = Derived {
        devices: vec![core_app::contract::device("d1", "lab")],
        topology: core_app::contract::topology(""),
    };
    {
        let repository = open(&path, TestClock::new());
        let results = vec![(inventory(), derived.clone())];
        let derive = move |_: &str, _: &dyn Stored| Ok(results.clone());
        let batch = Batch {
            observations: vec![reachable("o1", "o1", "192.0.2.10")],
        };
        append_and_derive(&repository, &batch, &derive).unwrap();
    }
    // What version 4 held: the same rows without the scopes and the tokens.
    let connection = rusqlite::Connection::open(&path).unwrap();
    drop_settings(&connection);
    connection
        .execute_batch("PRAGMA user_version = 4;")
        .unwrap();
    drop(connection);

    let repository = open(&path, TestClock::new());

    assert_eq!(earlier(&repository), derived);
    let listed = repository
        .links(&LinkFilter::default(), Page::default())
        .unwrap();
    assert_eq!(listed.total, derived.topology.links.len());
    core_app::contract::scopes_are_kept_by_name(&repository);
    core_app::contract::a_token_is_kept_by_its_hash(&repository);
}

/// Drops the tables of the topology, which schema versions before 4 lacked, and those of the
/// scopes and the tokens, which versions before 5 lacked.
fn drop_topology(connection: &rusqlite::Connection) {
    drop_settings(connection);
    let tables: Vec<String> = connection
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name LIKE 'topology%'")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(tables.len(), 4, "{tables:?}");
    for table in tables {
        connection
            .execute_batch(&format!("DROP TABLE {table};"))
            .unwrap();
    }
}

// Verifies: ARC-topology-derives-after-the-inventory API-subject-data-ends-after-absence
/// The bodies of a topology as schema version 4 stored them still decode to every field, read by
/// the next derivation and listed as links, so a changed tag or state number of a body fails here
/// before it breaks a database.
#[test]
fn a_recorded_topology_of_schema_version_4_still_decodes() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("scout.db");
    drop(open(&path, TestClock::new()));
    let connection = rusqlite::Connection::open(&path).unwrap();
    let ends = [
        ("d:a", "d:b"),
        ("d:a", "p:chassis-id:p"),
        ("d:b", "d:a"),
        ("d:b", "d:a"),
    ];
    let links = recorded_bodies("stored-link.v4.hex");
    assert_eq!(links.len(), ends.len());
    for (position, (body, (first, second))) in (0_i64..).zip(links.iter().zip(ends)) {
        connection
            .execute(
                "INSERT INTO topology_links
                     (module, derive_scope, position, first_end, second_end, body)
                 VALUES ('topology', 'lab', ?1, ?2, ?3, ?4)",
                rusqlite::params![position, first, second, body],
            )
            .unwrap();
    }
    for (table, file) in [
        ("topology_placeholders", "stored-placeholder.v4.hex"),
        ("topology_ports", "stored-port.v4.hex"),
        ("topology_loops", "stored-loop.v4.hex"),
    ] {
        for (position, body) in (0_i64..).zip(recorded_bodies(file)) {
            connection
                .execute(
                    &format!(
                        "INSERT INTO {table} (module, derive_scope, position, body)
                         VALUES ('topology', 'lab', ?1, ?2)"
                    ),
                    rusqlite::params![position, body],
                )
                .unwrap();
        }
    }
    drop(connection);
    let repository = open(&path, TestClock::new());
    let mut topology = core_app::contract::topology("");
    // Recorded before a link could be set by hand: it holds none.
    topology
        .links
        .retain(|link| link.state != core_model::topology::State::ByHand);

    let target = DeriveScope {
        module: "topology".into(),
        scope: "lab".into(),
    };
    assert_eq!(derived_of(&repository, &target).topology, topology);
    let listed = repository
        .links(&LinkFilter::default(), Page::default())
        .unwrap();
    let links: Vec<_> = listed.items.into_iter().map(|scoped| scoped.link).collect();
    assert_eq!(links, topology.links);
}

// Verifies: API-rest-on-axum-with-tokens
/// A scope body stored before a range held its ends in their canonical form, with a range and an
/// exclusion in IPv4-mapped form, is listed by its IPv4 addresses.
#[test]
fn a_recorded_scope_in_ipv4_mapped_form_is_listed_by_its_ipv4_addresses() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("scout.db");
    drop(open(&path, TestClock::new()));
    let connection = rusqlite::Connection::open(&path).unwrap();
    connection
        .execute(
            "INSERT INTO scopes (name, body) VALUES ('lab', ?1)",
            [recorded("stored-scope.v8.hex")],
        )
        .unwrap();
    drop(connection);
    let repository = open(&path, TestClock::new());
    let ip = |text: &str| text.parse().unwrap();
    let range = |first, last| AddressRange::new(ip(first), ip(last)).unwrap();
    assert_eq!(
        repository.scopes().unwrap(),
        [Scope {
            ranges: vec![range("192.0.2.10", "192.0.2.12")],
            exclusions: vec![range("192.0.2.11", "192.0.2.11")],
            hop_limit: 2,
            ..Scope::named(Name::new("lab").unwrap())
        }]
    );
}

// Verifies: ARC-topology-derives-after-the-inventory API-subject-data-ends-after-absence
/// A topology body that lacks what its item cannot be without fails to read, and is not read as
/// an item with an empty or a default field.
#[test]
fn a_topology_body_without_a_required_field_fails_to_read() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("scout.db");
    drop(open(&path, TestClock::new()));
    // Each a hand-written body of the field numbers of the recorded files.
    let cases = [
        // A link of state 9, which no state has.
        (
            "topology_links",
            "0a 05 0a 01 61 1a 00  0a 05 0a 01 62 1a 00  10 09",
        ),
        // A link of one end.
        ("topology_links", "0a 05 0a 01 61 1a 00  10 01"),
        // A link whose first end has no port.
        (
            "topology_links",
            "0a 03 0a 01 61  0a 05 0a 01 62 1a 00  10 01",
        ),
        // A port without its port.
        ("topology_ports", "0a 01 61"),
        // A loop hint of one port.
        ("topology_loops", "0a 01 61  12 00"),
    ];
    let connection = rusqlite::Connection::open(&path).unwrap();
    for (case, (table, body)) in cases.iter().enumerate() {
        let scope = format!("case-{case}");
        let ends = if *table == "topology_links" {
            "first_end, second_end,"
        } else {
            ""
        };
        let values = if *table == "topology_links" {
            "'d:a', 'd:b',"
        } else {
            ""
        };
        connection
            .execute(
                &format!(
                    "INSERT INTO {table} (module, derive_scope, position, {ends} body)
                     VALUES ('topology', ?1, 0, {values} ?2)"
                ),
                rusqlite::params![scope, bytes(body)],
            )
            .unwrap();
    }
    drop(connection);
    let repository = open(&path, TestClock::new());

    for (case, (table, _)) in cases.iter().enumerate() {
        let scope = format!("case-{case}");
        let target = DeriveScope {
            module: "topology".into(),
            scope: scope.clone(),
        };
        let read = read_derived(&repository, &target);
        assert!(read.is_err(), "case {case}: {read:?}");
        if *table == "topology_links" {
            let filter = LinkFilter {
                scope: Some(scope),
                end: None,
            };
            let listed = repository.links(&filter, Page::default());
            assert!(listed.is_err(), "case {case}: {listed:?}");
        }
    }
}

/// The secrets of the credentials of the tests below, obvious fakes.
const SECRETS: [&str; 3] = [
    core_app::contract::FAKE_COMMUNITY,
    "fake-auth-password-x7",
    "fake-priv-password-x7",
];

/// A keyring of the fake sealer on the repository, which holds a community and a user.
fn keyring_with_two(repository: Arc<SqliteRepository>) -> Keyring {
    let keyring = Keyring::open(repository, Arc::new(FakeSealer(0x5a)), None).unwrap();
    keyring
        .add_credential(
            "lab-community",
            "lab",
            &Credential::Community(Secret::new(SECRETS[0])),
        )
        .unwrap();
    let user = Credential::User {
        name: "fake-user-x7".into(),
        security: Security::AuthPriv(
            Auth {
                digest: Digest::Sha256,
                password: Secret::new(SECRETS[1]),
            },
            Privacy {
                cipher: Cipher::Aes128,
                password: Secret::new(SECRETS[2]),
            },
        ),
    };
    keyring.add_credential("lab-user", "lab", &user).unwrap();
    keyring
}

// Verifies: SEC-credentials-sealed-in-sqlite Q-1
/// The database file holds each credential by its name, scope, kind, and user name, and none of
/// its secrets: the store keeps what the core sealed (§7).
#[test]
fn the_database_file_holds_no_stored_secret() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("scout.db");
    let repository = Arc::new(open(&path, TestClock::new()));
    let keyring = keyring_with_two(repository.clone());
    assert_eq!(keyring.for_scope("lab").unwrap().credentials.len(), 2);
    drop(keyring);
    drop(repository);
    let file = std::fs::read(&path).unwrap();
    let holds = |text: &str| file.windows(text.len()).any(|w| w == text.as_bytes());
    assert!(
        holds("lab-community") && holds("fake-user-x7"),
        "the file was read"
    );
    for secret in SECRETS {
        assert!(!holds(secret), "the database file holds {secret}");
    }
}

// Verifies: SEC-credentials-sealed-in-sqlite API-subject-data-ends-after-absence
/// A database of schema version 6 opens with its devices, and then keeps sealed credentials and a
/// check value (§7).
#[test]
fn a_database_of_schema_version_6_opens_and_keeps_credentials() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("scout.db");
    {
        let repository = open(&path, TestClock::new());
        let results = vec![(
            inventory(),
            Derived {
                devices: vec![core_app::contract::device("d1", "lab")],
                ..Derived::default()
            },
        )];
        let derive = move |_: &str, _: &dyn Stored| Ok(results.clone());
        let batch = Batch {
            observations: vec![reachable("o1", "o1", "192.0.2.10")],
        };
        append_and_derive(&repository, &batch, &derive).unwrap();
    }
    let connection = rusqlite::Connection::open(&path).unwrap();
    drop_credentials(&connection);
    connection
        .execute_batch("PRAGMA user_version = 6;")
        .unwrap();
    drop(connection);

    let repository = Arc::new(open(&path, TestClock::new()));
    let listed = repository
        .devices(&DeviceFilter::default(), Page::default())
        .unwrap();
    assert_eq!(listed.total, 1);
    let keyring = keyring_with_two(repository);
    let names: Vec<_> = keyring
        .credentials()
        .unwrap()
        .into_iter()
        .map(|entry| entry.name)
        .collect();
    assert_eq!(names, ["lab-community", "lab-user"]);
}

/// The census the load test reports: the stored observations by kind, an unchanged one sent again
/// not counted twice.
#[test]
fn the_census_counts_the_stored_observations_by_kind() {
    let dir = TempDir::new().unwrap();
    let repository = open(&dir.path().join("scout.db"), TestClock::new());
    assert!(repository.census().unwrap().is_empty());
    store(&repository, reachable("o1", "192.0.2.10", "192.0.2.10"));
    store(&repository, reachable("o2", "192.0.2.11", "192.0.2.11"));
    store(&repository, reachable("o3", "192.0.2.11", "192.0.2.11"));
    let census = repository.census().unwrap();
    assert_eq!(
        census.into_iter().collect::<Vec<_>>(),
        [("discovery.reachable/1".to_owned(), 2)]
    );
}

/// The observations a recording is written from: every one stored, of every scope, its payload with
/// it, in the order stored; an unchanged one sent again is stored once.
#[test]
fn every_observation_is_read_with_its_payload_in_the_order_stored() {
    let dir = TempDir::new().unwrap();
    let repository = open(&dir.path().join("scout.db"), TestClock::new());
    assert!(repository.every_observation().unwrap().is_empty());
    let other = Observation {
        scope: "other".into(),
        ..reachable("o2", "192.0.2.10", "192.0.2.10")
    };
    for observation in [
        reachable("o3", "192.0.2.11", "192.0.2.11"),
        other.clone(),
        reachable("o1", "192.0.2.10", "192.0.2.10"),
        reachable("o4", "192.0.2.11", "192.0.2.11"),
    ] {
        store(&repository, observation);
    }
    assert_eq!(
        repository.every_observation().unwrap(),
        [
            reachable("o3", "192.0.2.11", "192.0.2.11"),
            other,
            reachable("o1", "192.0.2.10", "192.0.2.10"),
        ]
    );
}

/// Every row of the table of sealed credentials and of its check value, as SQLite holds them.
fn credential_rows(path: &Path) -> Vec<Vec<u8>> {
    let connection = rusqlite::Connection::open(path).unwrap();
    let mut rows = Vec::new();
    for select in [
        "SELECT name || scope || kind || COALESCE(user, ''), sealed FROM credentials ORDER BY name",
        "SELECT id, sealed FROM credential_check",
    ] {
        let mut statement = connection.prepare(select).unwrap();
        let read = statement
            .query_map([], |row| {
                let key: rusqlite::types::Value = row.get(0)?;
                let mut bytes = format!("{key:?}").into_bytes();
                bytes.extend(row.get::<_, Vec<u8>>(1)?);
                Ok(bytes)
            })
            .unwrap();
        rows.extend(read.map(Result::unwrap));
    }
    rows
}

/// The rows of the tokens, each as text, in the order of their hashes.
fn token_rows(path: &Path) -> Vec<String> {
    let connection = rusqlite::Connection::open(path).unwrap();
    let mut statement = connection
        .prepare("SELECT hex(hash) || ' ' || name || ' ' || role || ' ' || revoked FROM tokens ORDER BY hash")
        .unwrap();
    let rows = statement.query_map([], |row| row.get(0)).unwrap();
    rows.map(Result::unwrap).collect()
}

// Verifies: API-subject-data-ends-after-absence SEC-credentials-sealed-in-sqlite
/// A database of schema version 7 opens with its results and no scope marked, and the step to
/// version 8 leaves the sealed credentials, their check value, and the tokens byte for byte as they
/// were.
#[test]
fn a_database_of_schema_version_7_opens_with_no_mark_and_its_credentials_unchanged() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("scout.db");
    {
        let repository = Arc::new(open(&path, TestClock::new()));
        let results = vec![(
            inventory(),
            Derived {
                devices: vec![core_app::contract::device("d1", "lab")],
                ..Derived::default()
            },
        )];
        let derive = move |_: &str, _: &dyn Stored| Ok(results.clone());
        let batch = Batch {
            observations: vec![reachable("o1", "o1", "192.0.2.10")],
        };
        append_and_derive(&repository, &batch, &derive).unwrap();
        core_app::contract::a_token_is_kept_by_its_hash(&*repository);
        drop(keyring_with_two(repository));
    }
    let connection = rusqlite::Connection::open(&path).unwrap();
    drop_marks(&connection);
    connection
        .execute_batch("PRAGMA user_version = 7;")
        .unwrap();
    drop(connection);
    let sealed = credential_rows(&path);
    assert_eq!(sealed.len(), 3, "two credentials and the check value");
    let tokens = token_rows(&path);
    assert_eq!(tokens.len(), 2, "two tokens");

    let repository = open(&path, TestClock::new());
    assert!(repository.marked().unwrap().is_empty());
    let listed = repository
        .devices(&DeviceFilter::default(), Page::default())
        .unwrap();
    assert_eq!(listed.total, 1);
    drop(repository);
    assert_eq!(credential_rows(&path), sealed);
    assert_eq!(token_rows(&path), tokens);
}
