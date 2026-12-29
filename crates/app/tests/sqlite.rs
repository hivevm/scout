//! The application on a SQLite database file: what it derived outlives a restart, the
//! configuration sets how long changes are kept, and the server prunes once each time a run
//! completes.

mod common;

use std::net::{IpAddr, Ipv4Addr};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

use adapter_sqlite::{Clock, SqliteRepository, SystemClock};
use app::{App, Config, Parts};
use core_app::{
    DeviceFilter, Inquiry, ObservationIntake, Page, Repository, RunStatus, ScopeDefinition,
    StoreError,
};
use core_model::schema::discovery::reachable::v1::Reachable;
use core_model::schema::inventory::component::v1::Component;
use core_model::schema::inventory::system::v1::System;
use core_model::{AddressRange, Name, Scope};
use core_model::{Batch, Device, Identifier, Kind, Observation, Source};
use prost::Message;
use tempfile::TempDir;

use collector::{Collector, Pace, Rates, Reader};
use core_app::{LinkFilter, LocationFilter, ScanDispatch};
use core_model::Credential;
use core_model::kinds::{self, forwarding_status, identifier, port_id};
use core_model::schema::collect::failure::v1::Failure;
use core_model::schema::inventory::interface::v1::Interface;
use core_model::schema::net::resolution::v1::Resolution;
use core_model::schema::topology::forwarding::v1::Forwarding;
use core_model::schema::topology::neighbor::v1::{Neighbor, Port};
use core_model::topology::{Location, Move, State};

const DAY: Duration = Duration::from_secs(24 * 60 * 60);

/// A clock the test moves forward by hand.
struct TestClock(AtomicU64);

impl TestClock {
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

fn reachable(id: &str, address: &str, complete: bool) -> Observation {
    Observation {
        id: id.into(),
        scope: "lab".into(),
        subject: vec![Identifier::of("address", address)],
        kind: Some(Kind::of("discovery.reachable", 1)),
        complete,
        payload: Reachable {
            address: address.into(),
        }
        .encode_to_vec(),
        ..Observation::default()
    }
}

/// The subject at `address` answers again with the complete list of one it holds, which stores
/// nothing: its last answer is now, so a prune within the retention after it does not end it
/// (API-subject-data-ends-after-absence §33, §34).
fn answers_again(app: &App, address: &str) {
    let observations = vec![reachable("again", address, true)];
    let receipt = app.core().submit(Batch { observations }).unwrap();
    assert_eq!(receipt.stored, Vec::<String>::new());
}

fn devices(app: &App) -> Vec<Device> {
    app.core()
        .devices(&DeviceFilter::default(), Page::default())
        .unwrap()
        .items
}

// Verifies: API-subject-data-ends-after-absence
#[test]
fn after_a_restart_the_inquiry_lists_the_same_devices() {
    let dir = TempDir::new().unwrap();
    let config = config(&dir);
    let before = {
        let app = App::open(&config, common::idle()).unwrap();
        define_lab(&app);
        let observations = vec![
            reachable("o1", "192.0.2.10", true),
            reachable("o2", "192.0.2.11", true),
        ];
        app.core().submit(Batch { observations }).unwrap();
        devices(&app)
    };
    assert_eq!(before.len(), 2);
    let app = App::open(&config, common::idle()).unwrap();
    assert_eq!(devices(&app), before);
}

// Verifies: API-subject-data-ends-after-absence
#[test]
fn the_configured_retention_decides_what_pruning_removes() {
    let dir = TempDir::new().unwrap();
    let clock = Arc::new(TestClock(AtomicU64::new(1_766_400_000_000)));
    let mut config = config(&dir);
    assert_eq!(config.retention, 90 * DAY);
    config.retention = 30 * DAY;
    let app = App::open(
        &config,
        Parts {
            clock: clock.clone(),
            ..common::idle()
        },
    )
    .unwrap();
    define_lab(&app);
    // Two states of one subject: the first is a change older than the retention.
    for observation in [
        reachable("o1", "192.0.2.10", false),
        reachable("o2", "192.0.2.10", true),
    ] {
        app.core()
            .submit(Batch {
                observations: vec![observation],
            })
            .unwrap();
    }
    clock.advance(29 * DAY);
    assert_eq!(app.prune().unwrap(), 0);
    answers_again(&app, "192.0.2.10");
    clock.advance(2 * DAY);
    assert_eq!(app.prune().unwrap(), 1);
    assert_eq!(devices(&app).len(), 1);
}

/// What a device at `address` answered: its system and one chassis of serial number `serial`.
fn answer(run: &str, address: &str, serial: &str) -> Vec<Observation> {
    let system = System {
        object_id: "1.3.6.1.4.1.890.1.15".into(),
        ..System::default()
    };
    let chassis = Component {
        name: "Unit 1".into(),
        class: "chassis".into(),
        serial_number: serial.into(),
        ..Component::default()
    };
    let observation = |n: usize, kind: &str, payload: Vec<u8>| Observation {
        id: format!("{run}/{n}"),
        source: Some(Source {
            collector: "c1".into(),
            adapter: "test".into(),
            run: run.into(),
        }),
        scope: "lab".into(),
        subject: vec![Identifier::of("address", address)],
        kind: Some(Kind::of(kind, 1)),
        complete: true,
        payload,
        ..Observation::default()
    };
    vec![
        observation(0, "inventory.system", system.encode_to_vec()),
        observation(1, "inventory.component", chassis.encode_to_vec()),
    ]
}

// Verifies: API-subject-data-ends-after-absence Q-3
#[test]
fn a_device_keeps_its_identifier_from_batch_to_batch_and_across_a_restart() {
    let dir = TempDir::new().unwrap();
    let config = config(&dir);
    let first = {
        let app = App::open(&config, common::idle()).unwrap();
        define_lab(&app);
        let observations = vec![reachable("o1", "192.0.2.10", true)];
        app.core().submit(Batch { observations }).unwrap();
        devices(&app)
    };
    assert_eq!(first.len(), 1);
    let app = App::open(&config, common::idle()).unwrap();
    let observations = answer("r2", "192.0.2.10", "S");
    app.core().submit(Batch { observations }).unwrap();
    let by_id = DeviceFilter {
        id: Some(first[0].id.clone()),
        ..DeviceFilter::default()
    };
    let found = app.core().devices(&by_id, Page::default()).unwrap().items;
    assert_eq!(found.len(), 1, "{:#?}", devices(&app));
    assert_eq!(found[0].id, first[0].id);
    assert_eq!(found[0].serial_numbers, ["S"]);
}

// Verifies: API-subject-data-ends-after-absence Q-3
#[test]
fn a_device_keeps_its_identifier_after_pruning_removes_the_observation_it_was_founded_on() {
    let dir = TempDir::new().unwrap();
    let clock = Arc::new(TestClock(AtomicU64::new(1_766_400_000_000)));
    let config = config(&dir);
    let app = App::open(
        &config,
        Parts {
            clock: clock.clone(),
            ..common::idle()
        },
    )
    .unwrap();
    define_lab(&app);
    // Founded on an answered address, then known by its serial number, then the address answers
    // again in a later state, which leaves the founding observation an old change.
    for observations in [
        vec![reachable("o1", "192.0.2.10", false)],
        answer("r2", "192.0.2.10", "S"),
        vec![reachable("o3", "192.0.2.10", true)],
    ] {
        app.core().submit(Batch { observations }).unwrap();
    }
    let founded = devices(&app);
    assert_eq!(founded.len(), 1);
    assert_eq!(founded[0].id.0, "lab/address=192.0.2.10");
    clock.advance(91 * DAY);
    answers_again(&app, "192.0.2.10");
    assert_eq!(app.prune().unwrap(), 1);
    // The next batch of the scope derives anew, without the founding observation.
    let observations = vec![reachable("o4", "192.0.2.11", true)];
    app.core().submit(Batch { observations }).unwrap();
    let after = devices(&app);
    let device = after
        .iter()
        .find(|d| d.serial_numbers == ["S"])
        .unwrap_or_else(|| panic!("no device of S: {after:#?}"));
    assert_eq!(device.id, founded[0].id);
    assert!(!device.evidence.contains(&"o1".to_owned()), "{device:#?}");
}

/// The configuration of the database `scout.db` in the directory, and of a key file beside it,
/// made where none is.
fn config(dir: &TempDir) -> Config {
    let key = dir.path().join("scout.key");
    if !key.exists() {
        app::create_key(&key).unwrap();
    }
    Config::new(dir.path().join("scout.db"), key)
}

// Verifies: API-subject-data-ends-after-absence
/// A database in which a batch was stored without its derivation, as when the server stopped
/// before a wave ended, is derived when the application opens it, before the first request.
#[test]
fn a_marked_scope_is_derived_when_the_application_opens() {
    let dir = TempDir::new().unwrap();
    let config = config(&dir);
    drop(App::open(&config, common::idle()).unwrap());
    {
        let repository = SqliteRepository::open(&config.database, Arc::new(SystemClock)).unwrap();
        let observations = vec![
            reachable("o1", "192.0.2.10", true),
            reachable("o2", "192.0.2.11", true),
        ];
        repository.append(&Batch { observations }).unwrap();
        assert_eq!(repository.marked().unwrap(), ["lab"]);
    }
    let app = App::open(&config, common::idle()).unwrap();
    assert_eq!(devices(&app).len(), 2);
    let repository = SqliteRepository::open(&config.database, Arc::new(SystemClock)).unwrap();
    assert!(repository.marked().unwrap().is_empty());
}

/// Defines the scope `lab` with one address, which no stored observation names, so that a run of
/// it changes nothing the prune of a test decides on.
fn define_lab(app: &App) {
    let address = IpAddr::V4(Ipv4Addr::new(192, 0, 2, 200));
    let scope = Scope {
        ranges: vec![AddressRange::new(address, address).unwrap()],
        ..Scope::named(Name::new("lab").unwrap())
    };
    app.core().define_scope(&scope).unwrap();
}

/// Starts a run over `lab` and returns its identifier.
fn start_run(app: &App) -> String {
    app.services().runs.start("lab", None).unwrap().id
}

/// The status of the run once it reads completed. The deadline only guards a run that hangs.
fn completed(app: &App, id: &str) -> RunStatus {
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        let status = app.services().runs.status(id).unwrap();
        if status.completed {
            return status;
        }
        assert!(
            Instant::now() < deadline,
            "the run did not complete: {status:?}"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Parts on the clock whose prune is the database's own, and which send what each prune returned.
fn watched(clock: &Arc<TestClock>) -> (Parts, Receiver<Result<usize, StoreError>>) {
    let (sender, pruned) = mpsc::channel();
    let sender = Mutex::new(sender);
    let parts = Parts {
        clock: clock.clone(),
        prune: Arc::new(move |repository: &SqliteRepository, retention| {
            let result = repository.prune(retention);
            sender.lock().unwrap().send(result.clone()).unwrap();
            result
        }),
        ..common::idle()
    };
    (parts, pruned)
}

/// What the prune after a run returned. The deadline only guards a prune that never comes.
fn after_the_run(pruned: &Receiver<Result<usize, StoreError>>) -> Result<usize, StoreError> {
    pruned
        .recv_timeout(Duration::from_secs(60))
        .expect("no prune after the run")
}

/// What `App::prune` returned, which it pruned by the watched prune of the parts, once.
fn by_the_parts(
    app: &App,
    pruned: &Receiver<Result<usize, StoreError>>,
) -> Result<usize, StoreError> {
    let result = app.prune();
    assert_eq!(
        pruned.try_recv(),
        Ok(result.clone()),
        "not pruned by the parts"
    );
    assert!(pruned.try_recv().is_err(), "pruned more than once");
    result
}

// Verifies: API-subject-data-ends-after-absence
/// A server on the default retention prunes its old changes when a run completes, without anyone
/// calling the prune, and keeps the lists in force of the subject.
#[test]
fn a_completed_run_prunes_the_changes_older_than_the_retention() {
    let dir = TempDir::new().unwrap();
    let clock = Arc::new(TestClock(AtomicU64::new(1_766_400_000_000)));
    let (parts, pruned) = watched(&clock);
    let app = App::open(&config(&dir), parts).unwrap();
    define_lab(&app);
    // Two states of one subject: the first is a change, the second the list in force.
    for observation in [
        reachable("o1", "192.0.2.10", false),
        reachable("o2", "192.0.2.10", true),
    ] {
        app.core()
            .submit(Batch {
                observations: vec![observation],
            })
            .unwrap();
    }
    let before = devices(&app);
    assert_eq!(before.len(), 1);
    clock.advance(91 * DAY);
    answers_again(&app, "192.0.2.10");
    let id = start_run(&app);
    assert_eq!(after_the_run(&pruned).unwrap(), 1);
    assert!(completed(&app, &id).completed);
    assert_eq!(
        by_the_parts(&app, &pruned).unwrap(),
        0,
        "the change outlived the run"
    );
    // A batch of another subject derives the scope anew, from what the prune kept.
    let observations = vec![reachable("o3", "192.0.2.11", true)];
    app.core().submit(Batch { observations }).unwrap();
    let after = devices(&app);
    let kept = after
        .iter()
        .find(|device| device.id == before[0].id)
        .unwrap_or_else(|| panic!("the device of the list in force is gone: {after:#?}"));
    assert!(kept.evidence.contains(&"o2".to_owned()), "{kept:#?}");
    assert!(!kept.evidence.contains(&"o1".to_owned()), "{kept:#?}");
}

// Verifies: API-subject-data-ends-after-absence
/// The prune after a run removes by the configured retention and the clock passed in: a change of
/// 31 days goes under a retention of 30, and one of 29 days stays.
#[test]
fn the_prune_after_a_run_removes_by_the_configured_retention() {
    let dir = TempDir::new().unwrap();
    let clock = Arc::new(TestClock(AtomicU64::new(1_766_400_000_000)));
    let mut config = config(&dir);
    config.retention = 30 * DAY;
    let (parts, pruned) = watched(&clock);
    let app = App::open(&config, parts).unwrap();
    define_lab(&app);
    let change = |old: &str, new: &str, address: &str| {
        for observation in [
            reachable(old, address, false),
            reachable(new, address, true),
        ] {
            app.core()
                .submit(Batch {
                    observations: vec![observation],
                })
                .unwrap();
        }
    };
    change("o1", "o2", "192.0.2.10");
    clock.advance(2 * DAY);
    change("o3", "o4", "192.0.2.11");
    // The change of o1 is 31 days old now, the change of o3 29 days. Both subjects answer again,
    // so that neither ends.
    clock.advance(29 * DAY);
    answers_again(&app, "192.0.2.10");
    answers_again(&app, "192.0.2.11");
    let id = start_run(&app);
    assert_eq!(after_the_run(&pruned).unwrap(), 1);
    assert!(completed(&app, &id).completed);
    clock.advance(2 * DAY);
    assert_eq!(
        by_the_parts(&app, &pruned).unwrap(),
        1,
        "the change of 29 days did not stay"
    );
}

// Verifies: API-subject-data-ends-after-absence
/// A prune that fails fails nothing of the run: its status reads completed before the prune
/// returns, as without the prune, and the failure is logged once.
#[test]
fn a_prune_that_fails_leaves_the_run_completed_and_is_logged_once() {
    let dir = TempDir::new().unwrap();
    let (release, released) = mpsc::channel::<()>();
    let released = Mutex::new(released);
    let (sender, logs) = mpsc::channel();
    let sender = Mutex::new(sender);
    let logged = Arc::new(Mutex::new(Vec::new()));
    let kept = logged.clone();
    let parts = Parts {
        // The prune waits until the test saw the run completed, then fails.
        prune: Arc::new(move |_: &SqliteRepository, _| {
            released.lock().unwrap().recv().unwrap();
            Err(StoreError("database is locked".into()))
        }),
        log: Arc::new(move |message: &str| {
            kept.lock().unwrap().push(message.to_owned());
            sender.lock().unwrap().send(()).unwrap();
        }),
        ..common::idle()
    };
    let app = App::open(&config(&dir), parts).unwrap();
    define_lab(&app);
    let id = start_run(&app);
    // The prune has not returned yet, so this is the status without it.
    let before = completed(&app, &id);
    release.send(()).unwrap();
    logs.recv_timeout(Duration::from_secs(60))
        .expect("the failed prune was not logged");
    let logged = logged.lock().unwrap().clone();
    assert_eq!(logged.len(), 1, "{logged:?}");
    assert!(logged[0].contains(&id), "{logged:?}");
    assert!(logged[0].contains("database is locked"), "{logged:?}");
    // `scripts/load-test.sh` waits for a line that starts so.
    let failed = format!("the prune after the run {id} failed: ");
    assert!(logged[0].starts_with(&failed), "{logged:?}");
    assert_eq!(completed(&app, &id), before);
}

// Verifies: API-subject-data-ends-after-absence
/// `App::prune` prunes by the prune of the parts: one that fails returns its error, is logged once
/// by the log of the parts, and derives nothing after it, so a marked scope stays marked (§35).
#[test]
fn a_prune_of_the_application_that_fails_is_returned_logged_once_and_derives_nothing() {
    let dir = TempDir::new().unwrap();
    let config = config(&dir);
    let logged = Arc::new(Mutex::new(Vec::new()));
    let kept = logged.clone();
    let parts = Parts {
        prune: Arc::new(|_: &SqliteRepository, _| Err(StoreError("database is locked".into()))),
        log: Arc::new(move |message: &str| kept.lock().unwrap().push(message.to_owned())),
        ..common::idle()
    };
    let app = App::open(&config, parts).unwrap();
    define_lab(&app);
    // A batch stored beside the application marks `lab`, and nothing derives it yet.
    let database = SqliteRepository::open(&config.database, Arc::new(SystemClock)).unwrap();
    let observations = vec![reachable("o1", "192.0.2.10", true)];
    database.append(&Batch { observations }).unwrap();
    assert_eq!(database.marked().unwrap(), ["lab"]);
    assert_eq!(app.prune(), Err(StoreError("database is locked".into())));
    let logged = logged.lock().unwrap().clone();
    assert_eq!(logged, ["the prune failed: store: database is locked"]);
    assert_eq!(
        database.marked().unwrap(),
        ["lab"],
        "it derived after the failed prune"
    );
}

// Verifies: Q-5
/// Once the prune after a run and the derivation after it completed, the server logs one line with
/// how long each took, by the run and on the timer passed in, in milliseconds to the microsecond:
/// its readings are 0, 7.25, and 18.251 ms after a start, so the prune took 7.25 ms and the
/// derivation 11.001 ms. `scripts/load-test.sh` reads this line.
#[test]
fn the_prune_after_a_run_logs_how_long_it_and_the_derivation_after_it_took() {
    let dir = TempDir::new().unwrap();
    let start = Instant::now();
    let readings = Mutex::new([0, 7_250, 18_251].into_iter());
    let (sender, logs) = mpsc::channel();
    let sender = Mutex::new(sender);
    let parts = Parts {
        timer: Arc::new(move || {
            let us = readings.lock().unwrap().next().expect("a fourth reading");
            start + Duration::from_micros(us)
        }),
        log: Arc::new(move |message: &str| {
            sender.lock().unwrap().send(message.to_owned()).unwrap();
        }),
        ..common::idle()
    };
    let app = App::open(&config(&dir), parts).unwrap();
    define_lab(&app);
    let id = start_run(&app);
    let logged = logs
        .recv_timeout(Duration::from_secs(60))
        .expect("the prune after the run was not logged");
    assert_eq!(
        logged,
        format!("the prune after the run {id} took 7.250 ms, the derivation after it 11.001 ms")
    );
    assert!(completed(&app, &id).completed);
    assert!(app.prune().is_ok());
    assert!(logs.try_recv().is_err(), "logged more than the one line");
}

/// The switch whose forwarding table places the endpoint E, by its MAC address of RFC 7042.
const SWITCH: &str = "192.0.2.1";
const MAC_E: &str = "00:00:5e:00:53:01";

/// The time of the clock in milliseconds since the Unix epoch.
fn now_ms(clock: &TestClock) -> i64 {
    i64::try_from(clock.0.load(Ordering::SeqCst)).unwrap()
}

/// What the switch answered in `run`, observed now by the clock: its system, its interfaces `ge1`
/// to `ge6`, and its forwarding table read to its end, which holds E at `ge<port>`, or no row
/// without a port.
fn forwarding(clock: &TestClock, run: &str, port: Option<u32>) -> Batch {
    let mut observations = Vec::new();
    let mut add = |kind: (&str, u32), complete: bool, payload: Vec<u8>| {
        observations.push(Observation {
            id: format!("{run}/{}", observations.len()),
            source: Some(Source {
                collector: "c1".into(),
                adapter: "test".into(),
                run: run.into(),
            }),
            observed_at_ms: now_ms(clock),
            scope: "lab".into(),
            subject: vec![Identifier::of(identifier::ADDRESS, SWITCH)],
            kind: Some(Kind::of(kind.0, kind.1)),
            complete,
            payload,
        });
    };
    add(kinds::SYSTEM, false, System::default().encode_to_vec());
    for index in 1..=6 {
        let interface = Interface {
            index,
            name: format!("ge{index}"),
            ..Interface::default()
        };
        add(kinds::INTERFACE, true, interface.encode_to_vec());
    }
    let entry = port.map_or_else(Forwarding::default, |port| Forwarding {
        mac: MAC_E.into(),
        interface_index: port,
        bridge_port: port,
        vlan: 0,
        status: forwarding_status::LEARNED.into(),
    });
    add(kinds::FORWARDING, true, entry.encode_to_vec());
    Batch { observations }
}

/// The latest locations and the moves the database holds, read beside the application.
fn results(config: &Config) -> (Vec<Location>, Vec<Move>) {
    let repository = SqliteRepository::open(&config.database, Arc::new(SystemClock)).unwrap();
    let filter = LocationFilter::default();
    let locations = repository
        .locations(&filter, Page::default())
        .unwrap()
        .items;
    let moves = repository.moves(&filter, Page::default()).unwrap().items;
    (
        locations
            .into_iter()
            .map(|scoped| scoped.location)
            .collect(),
        moves.into_iter().map(|scoped| scoped.moved).collect(),
    )
}

/// An application on the clock, with the database's own prune, which sends what each prune
/// returned.
fn open_on(config: &Config, clock: &Arc<TestClock>) -> (App, Receiver<Result<usize, StoreError>>) {
    let (parts, pruned) = watched(clock);
    let app = App::open(config, parts).unwrap();
    define_lab(&app);
    (app, pruned)
}

// Verifies: ARC-moves-kept-by-the-topology G-7
/// Under the move retention of 90 days that `app` passes, beside a retention of the observations
/// of 30 days, by the clock the test supplies: a prune a day after a move at t keeps it; a prune
/// at t plus 91 days deletes it, and keeps the move of t plus 1 day, 90 days old then.
#[test]
fn a_prune_deletes_a_move_older_than_the_move_retention() {
    let dir = TempDir::new().unwrap();
    let clock = Arc::new(TestClock(AtomicU64::new(1_766_400_000_000)));
    let mut config = config(&dir);
    config.retention = 30 * DAY;
    let (app, pruned) = open_on(&config, &clock);
    let t = now_ms(&clock);
    for (run, port) in [("r1", 4), ("r2", 5)] {
        app.core()
            .submit(forwarding(&clock, run, Some(port)))
            .unwrap();
    }
    clock.advance(DAY);
    app.core()
        .submit(forwarding(&clock, "r3", Some(6)))
        .unwrap();
    let (_, moves) = results(&config);
    let times: Vec<i64> = moves.iter().map(|moved| moved.at_ms).collect();
    assert_eq!(times, [t, t + 86_400_000], "{moves:#?}");
    by_the_parts(&app, &pruned).unwrap();
    assert_eq!(
        results(&config).1,
        moves,
        "a move within its retention is gone"
    );
    clock.advance(90 * DAY);
    // The switch answers again as in r3, which stores nothing, so that its subject does not end.
    let again = app
        .core()
        .submit(forwarding(&clock, "r4", Some(6)))
        .unwrap();
    assert_eq!(again.stored, Vec::<String>::new());
    // The changes of r1 and r2 go: their forwarding tables, 2 observations, as a list unchanged
    // since r1 was not stored again. The move of t goes too.
    assert_eq!(
        by_the_parts(&app, &pruned).unwrap(),
        2 + 1,
        "the prune counts the move it deleted"
    );
    assert_eq!(
        results(&config).1,
        moves[1..],
        "the move of t did not go, or the later one went"
    );
}

// Verifies: ARC-moves-kept-by-the-topology G-7
/// E placed by a list stored 200 days ago, and then no list places it: the prune after the next
/// run keeps its latest location, stamped by the list that left it; a prune 90 days later, at the
/// retention of 90 days, keeps it; a prune 91 days later, past the retention, deletes it.
#[test]
fn a_prune_deletes_a_latest_location_left_longer_than_the_retention() {
    let dir = TempDir::new().unwrap();
    let clock = Arc::new(TestClock(AtomicU64::new(1_766_400_000_000)));
    let config = config(&dir);
    let (app, pruned) = open_on(&config, &clock);
    app.core()
        .submit(forwarding(&clock, "r1", Some(5)))
        .unwrap();
    clock.advance(200 * DAY);
    app.core().submit(forwarding(&clock, "r2", None)).unwrap();
    let left = results(&config).0;
    assert_eq!(left.len(), 1, "{left:#?}");
    assert!(!left[0].placed, "{left:#?}");
    let id = start_run(&app);
    after_the_run(&pruned).unwrap();
    assert!(completed(&app, &id).completed);
    assert_eq!(
        results(&config).0,
        left,
        "the prune after the run deleted it"
    );
    clock.advance(90 * DAY);
    by_the_parts(&app, &pruned).unwrap();
    assert_eq!(
        results(&config).0,
        left,
        "left for exactly 90 days, it went"
    );
    clock.advance(DAY);
    by_the_parts(&app, &pruned).unwrap();
    assert_eq!(results(&config).0, [], "left for 91 days, it stayed");
}

// Verifies: ARC-moves-kept-by-the-topology G-7
/// E placed by a list stored 200 days ago, which still places it, as the switch answers again
/// with it unchanged: a prune past the retention after the list keeps its latest location, which
/// has no stamp.
#[test]
fn a_prune_keeps_the_latest_location_of_a_device_still_placed() {
    let dir = TempDir::new().unwrap();
    let clock = Arc::new(TestClock(AtomicU64::new(1_766_400_000_000)));
    let config = config(&dir);
    let (app, pruned) = open_on(&config, &clock);
    app.core()
        .submit(forwarding(&clock, "r1", Some(5)))
        .unwrap();
    let placed = results(&config).0;
    assert_eq!(placed.len(), 1, "{placed:#?}");
    assert!(placed[0].placed, "{placed:#?}");
    clock.advance(200 * DAY);
    let again = app
        .core()
        .submit(forwarding(&clock, "r2", Some(5)))
        .unwrap();
    assert_eq!(again.stored, Vec::<String>::new());
    by_the_parts(&app, &pruned).unwrap();
    assert_eq!(results(&config).0, placed);
}

// Verifies: API-subject-data-ends-after-absence
/// `App::prune` derives each scope its prune marked, once the prune committed: a subject that last
/// answered more than the retention ago ends, and its device leaves the devices at once.
#[test]
fn the_prune_of_the_application_derives_the_scope_it_marked() {
    let dir = TempDir::new().unwrap();
    let clock = Arc::new(TestClock(AtomicU64::new(1_766_400_000_000)));
    let config = config(&dir);
    let (app, pruned) = open_on(&config, &clock);
    let observations = vec![reachable("o1", "192.0.2.10", true)];
    app.core().submit(Batch { observations }).unwrap();
    assert_eq!(devices(&app).len(), 1);
    clock.advance(91 * DAY);
    assert_eq!(by_the_parts(&app, &pruned).unwrap(), 1);
    assert_eq!(devices(&app), [], "the marked scope was not derived");
    let repository = SqliteRepository::open(&config.database, Arc::new(SystemClock)).unwrap();
    assert!(repository.marked().unwrap().is_empty());
}

/// The switch A at [`SWITCH`] as the reader of a collector reads it: while it answers, what
/// [`forwarding`] holds, with E at `ge5`; while it is silent, the failure of a target that did not
/// answer.
struct SwitchA {
    clock: Arc<TestClock>,
    silent: Arc<AtomicBool>,
}

impl Reader for SwitchA {
    fn adapter(&self) -> &str {
        "test"
    }

    fn read(&self, _: IpAddr, _: &[Credential], _: &Pace<'_>) -> Vec<Observation> {
        if !self.silent.load(Ordering::SeqCst) {
            return forwarding(&self.clock, "answer", Some(5)).observations;
        }
        let failure = Failure {
            target: SWITCH.into(),
            step: "target".into(),
            reason: "no answer".into(),
            answered: false,
        };
        vec![Observation {
            kind: Some(Kind::of(kinds::FAILURE.0, kinds::FAILURE.1)),
            complete: true,
            payload: failure.encode_to_vec(),
            ..Observation::default()
        }]
    }

    fn discard(&self) {}
}

/// Waits until `done` holds of the application, and panics with what it last saw. The deadline
/// only guards a derivation that never comes.
fn until<T: std::fmt::Debug>(app: &App, read: impl Fn(&App) -> T, done: impl Fn(&T) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        let seen = read(app);
        if done(&seen) {
            return;
        }
        assert!(Instant::now() < deadline, "never came: {seen:#?}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

// Verifies: API-subject-data-ends-after-absence G-17
/// Endpoint E is learned at switch A's `ge5` in a run on the clock supplied, and A is silent in
/// each later run. Silent for less than the retention, A, E, the stale link, and E's placed latest
/// location stay. Once the clock passes the retention after A's last answer, the prune after the
/// next run ends A's subject, and the derivation after it leaves A and E gone from the devices and
/// the link gone, and E's latest location left, stamped by the time of that derivation. Past
/// another retention, the prune after the next run deletes that location.
#[test]
fn a_silent_switch_ends_one_retention_after_its_last_answer_and_its_endpoints_with_it() {
    let dir = TempDir::new().unwrap();
    let clock = Arc::new(TestClock(AtomicU64::new(1_766_400_000_000)));
    let silent = Arc::new(AtomicBool::new(false));
    let reader = SwitchA {
        clock: clock.clone(),
        silent: silent.clone(),
    };
    let collector: Arc<dyn ScanDispatch> = Arc::new(Collector::new("c1", reader, Rates::default()));
    let config = config(&dir);
    let (parts, pruned) = watched(&clock);
    let app = App::open(&config, Parts { collector, ..parts }).unwrap();
    let address = IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1));
    let scope = Scope {
        ranges: vec![AddressRange::new(address, address).unwrap()],
        ..Scope::named(Name::new("lab").unwrap())
    };
    app.core().define_scope(&scope).unwrap();
    let run = |app: &App| {
        let id = start_run(app);
        after_the_run(&pruned).unwrap();
        assert!(completed(app, &id).completed);
    };
    let learned = Identifier::of(identifier::LEARNED_MAC, MAC_E);
    let links = |app: &App| {
        app.core()
            .links(&LinkFilter::default(), Page::default())
            .unwrap()
            .items
    };

    run(&app);
    let found = devices(&app);
    assert_eq!(found.len(), 2, "{found:#?}");
    assert!(found.iter().any(|d| d.identifiers.contains(&learned)));
    assert_eq!(links(&app).len(), 1);

    silent.store(true, Ordering::SeqCst);
    clock.advance(10 * DAY);
    run(&app);
    assert_eq!(devices(&app), found, "silent within the retention");
    let stale = links(&app);
    assert_eq!(stale.len(), 1, "{stale:#?}");
    assert_eq!(stale[0].link.state, State::Stale, "{stale:#?}");
    let (locations, _) = results(&config);
    assert_eq!(locations.len(), 1, "{locations:#?}");
    assert!(locations[0].placed, "{locations:#?}");

    clock.advance(80 * DAY + Duration::from_millis(1));
    let ended = now_ms(&clock);
    run(&app);
    until(&app, devices, Vec::is_empty);
    assert_eq!(links(&app), []);
    let (locations, _) = results(&config);
    assert_eq!(locations.len(), 1, "{locations:#?}");
    assert!(!locations[0].placed, "{locations:#?}");
    assert_eq!(locations[0].left_ms, Some(ended), "{locations:#?}");

    clock.advance(90 * DAY + Duration::from_millis(1));
    run(&app);
    assert_eq!(results(&config).0, [], "left for longer than the retention");
}

/// What one query at `address` answered in `run`, observed now by the clock: each entry of its
/// kind, read to its end where it is complete, of the subject the address asked.
fn query(
    clock: &TestClock,
    run: &str,
    address: &str,
    entries: Vec<((&str, u32), bool, Vec<u8>)>,
) -> Batch {
    let observations = entries
        .into_iter()
        .enumerate()
        .map(|(n, (kind, complete, payload))| Observation {
            id: format!("{run}/{address}/{n}"),
            source: Some(Source {
                collector: "c1".into(),
                adapter: "test".into(),
                run: run.into(),
            }),
            observed_at_ms: now_ms(clock),
            scope: "lab".into(),
            subject: vec![Identifier::of(identifier::ADDRESS, address)],
            kind: Some(Kind::of(kind.0, kind.1)),
            complete,
            payload,
        })
        .collect();
    Batch { observations }
}

/// The system answer of a Zyxel, as an entry of [`query`].
fn zyxel() -> ((&'static str, u32), bool, Vec<u8>) {
    let system = System {
        object_id: "1.3.6.1.4.1.890.1.15".into(),
        ..System::default()
    };
    (kinds::SYSTEM, false, system.encode_to_vec())
}

/// A unit of a stack of the serial number, as an entry of [`query`] in a complete list.
fn unit(serial: &str) -> ((&'static str, u32), bool, Vec<u8>) {
    let chassis = Component {
        name: format!("Unit {serial}"),
        class: "chassis".into(),
        serial_number: serial.into(),
        ..Component::default()
    };
    (kinds::COMPONENT, true, chassis.encode_to_vec())
}

/// The complete failure list of a query at `target`: empty where it answered, else the failure
/// of a target that did not answer.
fn failures(target: &str, answered: bool) -> ((&'static str, u32), bool, Vec<u8>) {
    let failure = if answered {
        Failure {
            target: target.into(),
            answered: true,
            ..Failure::default()
        }
    } else {
        Failure {
            target: target.into(),
            step: "target".into(),
            reason: "no answer".into(),
            answered: false,
        }
    };
    (kinds::FAILURE, true, failure.encode_to_vec())
}

/// Submits the batch, which the subject sent unchanged before: it stores nothing, and sets the
/// subject's last answer (API-subject-data-ends-after-absence §33).
fn unchanged(app: &App, batch: Batch) {
    let receipt = app.core().submit(batch).unwrap();
    assert_eq!(receipt.stored, Vec::<String>::new());
}

/// The serial numbers the one device holds, sorted.
fn serials(app: &App) -> Vec<String> {
    let found = devices(app);
    assert_eq!(found.len(), 1, "{found:#?}");
    let mut serials = found[0].serial_numbers.clone();
    serials.sort();
    serials
}

// Verifies: API-subject-data-ends-after-absence G-17
/// A stack asked at A lists S1, S2, and S3; asked at B, it lists S1, S2, and S4, and A is no
/// longer asked. The device lists S3 beside S4 until the subject of A ends. Once the clock passes
/// the retention after A's last answer, while B answered within it, the prune and its derivation
/// leave the device listing S1, S2, and S4 under the identifier it had (clauses 32 and 34).
#[test]
fn a_renumbered_stack_lists_its_current_members_once_its_old_subject_ended() {
    let dir = TempDir::new().unwrap();
    let clock = Arc::new(TestClock(AtomicU64::new(1_766_400_000_000)));
    let config = config(&dir);
    let (app, pruned) = open_on(&config, &clock);
    let (a, b) = ("192.0.2.10", "192.0.2.11");
    let at_b = |run: &str| {
        let entries = vec![zyxel(), unit("S1"), unit("S2"), unit("S4")];
        query(&clock, run, b, entries)
    };
    let at_a = vec![zyxel(), unit("S1"), unit("S2"), unit("S3")];
    app.core().submit(query(&clock, "r1", a, at_a)).unwrap();
    clock.advance(DAY);
    app.core().submit(at_b("r2")).unwrap();
    let before = devices(&app);
    assert_eq!(serials(&app), ["S1", "S2", "S3", "S4"]);

    clock.advance(60 * DAY);
    unchanged(&app, at_b("r3"));
    clock.advance(30 * DAY);
    assert!(by_the_parts(&app, &pruned).unwrap() > 0);
    assert_eq!(serials(&app), ["S1", "S2", "S4"]);
    let after = devices(&app);
    assert_eq!(after[0].id, before[0].id);
    assert_eq!(after[0].addresses, [b]);
}

/// The router that resolves addresses to the MAC addresses the switch learned.
const ROUTER: &str = "192.0.2.254";
/// The address the router resolves to E's MAC address.
const X: &str = "192.0.2.50";

/// What the router answered in `run`: its system and its resolution table, read to its end,
/// which resolves X to E's MAC address.
fn router(clock: &TestClock, run: &str) -> Batch {
    let entry = Resolution {
        address: X.into(),
        mac: MAC_E.into(),
        interface_index: 1,
        r#type: "dynamic".into(),
    };
    let entries = vec![
        (kinds::SYSTEM, false, System::default().encode_to_vec()),
        (kinds::RESOLUTION, true, entry.encode_to_vec()),
    ];
    query(clock, run, ROUTER, entries)
}

/// The addresses the devices list as resolved.
fn resolved(app: &App) -> Vec<String> {
    devices(app)
        .iter()
        .flat_map(|d| d.resolved.iter().map(|r| r.address.clone()))
        .collect()
}

// Verifies: API-subject-data-ends-after-absence G-17 Q-3
/// The switch learns E, and the router resolves X to E's MAC address, so E lists X. The router
/// then stays silent while the switch answers: asked again, it does not answer, and that failure
/// does not keep its subject. Once the clock passes the retention after the router's last answer,
/// the prune and its derivation leave E without X, and no device lists X (clauses 33 and 34).
#[test]
fn a_silent_router_loses_its_resolved_addresses_at_the_end_of_its_subject() {
    let dir = TempDir::new().unwrap();
    let clock = Arc::new(TestClock(AtomicU64::new(1_766_400_000_000)));
    let config = config(&dir);
    let (app, pruned) = open_on(&config, &clock);
    app.core()
        .submit(forwarding(&clock, "r1", Some(5)))
        .unwrap();
    app.core().submit(router(&clock, "r1")).unwrap();
    assert_eq!(resolved(&app), [X]);

    clock.advance(60 * DAY);
    unchanged(&app, forwarding(&clock, "r2", Some(5)));
    let silent = vec![failures(ROUTER, false)];
    app.core()
        .submit(query(&clock, "r2", ROUTER, silent))
        .unwrap();
    clock.advance(30 * DAY + Duration::from_millis(1));
    assert!(by_the_parts(&app, &pruned).unwrap() > 0);
    let learned = Identifier::of(identifier::LEARNED_MAC, MAC_E);
    let found = devices(&app);
    assert!(
        found.iter().any(|d| d.identifiers.contains(&learned)),
        "E stays while its switch answers: {found:#?}"
    );
    assert_eq!(resolved(&app), Vec::<String>::new(), "{found:#?}");
}

// Verifies: API-subject-data-ends-after-absence
/// The switch learns E at `ge5`. A day later, in a new run, it answers with a forwarding table
/// read to its end that no longer holds E's MAC address. The derivation after it leaves E gone
/// from the devices and the switch alone, while the switch answers (clause 37).
#[test]
fn an_endpoint_leaves_once_no_entry_in_force_names_it_while_its_switch_answers() {
    let dir = TempDir::new().unwrap();
    let clock = Arc::new(TestClock(AtomicU64::new(1_766_400_000_000)));
    let config = config(&dir);
    let (app, _) = open_on(&config, &clock);
    let learned = Identifier::of(identifier::LEARNED_MAC, MAC_E);
    app.core()
        .submit(forwarding(&clock, "r1", Some(5)))
        .unwrap();
    let found = devices(&app);
    assert_eq!(found.len(), 2, "{found:#?}");
    assert!(found.iter().any(|d| d.identifiers.contains(&learned)));

    clock.advance(DAY);
    app.core().submit(forwarding(&clock, "r2", None)).unwrap();
    let left = devices(&app);
    assert_eq!(left.len(), 1, "{left:#?}");
    assert!(!left[0].identifiers.contains(&learned), "{left:#?}");
    assert_eq!(left[0].addresses, [SWITCH], "{left:#?}");
}

/// The interface `ge1`, as an entry of [`query`] in a complete list.
fn ge1() -> ((&'static str, u32), bool, Vec<u8>) {
    let interface = Interface {
        index: 1,
        name: "ge1".into(),
        ..Interface::default()
    };
    (kinds::INTERFACE, true, interface.encode_to_vec())
}

/// The neighbour table of a query, read to its end, that sees the device at `address` by LLDP
/// at `ge1`, as an entry of [`query`].
fn sees(address: &str) -> ((&'static str, u32), bool, Vec<u8>) {
    let named = |id: &str| Port {
        id: id.into(),
        id_type: port_id::INTERFACE_NAME.into(),
        ..Port::default()
    };
    let neighbor = Neighbor {
        protocol: "lldp".into(),
        local_port: Some(named("ge1")),
        management_addresses: vec![address.into()],
        port: Some(named("ge1")),
        ..Neighbor::default()
    };
    (kinds::NEIGHBOR, true, neighbor.encode_to_vec())
}

// Verifies: API-subject-data-ends-after-absence G-17
/// Device D of serial number S answers at A and at B, and C sees D at B by LLDP, `ge1` to `ge1`:
/// one link. A is no longer asked, while B and C answer. Once the clock passes the retention after
/// A's last answer, the prune ends A's subject, and B then does not answer: D counts as silent, and
/// its link turns stale (clauses 27 and 34).
#[test]
fn an_address_no_longer_asked_stops_keeping_its_device_from_turning_silent() {
    let dir = TempDir::new().unwrap();
    let clock = Arc::new(TestClock(AtomicU64::new(1_766_400_000_000)));
    let config = config(&dir);
    let (app, pruned) = open_on(&config, &clock);
    let (a, b, c) = ("192.0.2.10", "192.0.2.11", "192.0.2.12");
    let d_at = |run: &str, address: &str| {
        let entries = vec![zyxel(), unit("S"), ge1(), failures(address, true)];
        query(&clock, run, address, entries)
    };
    let c_sees_b = |run: &str| query(&clock, run, c, vec![ge1(), sees(b), failures(c, true)]);
    app.core().submit(d_at("r1", a)).unwrap();
    app.core().submit(d_at("r1", b)).unwrap();
    app.core().submit(c_sees_b("r1")).unwrap();
    let links = |app: &App| {
        app.core()
            .links(&LinkFilter::default(), Page::default())
            .unwrap()
            .items
    };
    let linked = links(&app);
    assert_eq!(linked.len(), 1, "{linked:#?}");
    assert_ne!(linked[0].link.state, State::Stale, "{linked:#?}");

    clock.advance(60 * DAY);
    unchanged(&app, d_at("r2", b));
    unchanged(&app, c_sees_b("r2"));
    clock.advance(30 * DAY + Duration::from_millis(1));
    assert!(by_the_parts(&app, &pruned).unwrap() > 0);
    let found = devices(&app);
    let d = found
        .iter()
        .find(|d| d.serial_numbers == ["S"])
        .unwrap_or_else(|| panic!("no device of S: {found:#?}"));
    assert_eq!(d.addresses, [b], "{d:#?}");
    let silent = vec![failures(b, false)];
    app.core().submit(query(&clock, "r3", b, silent)).unwrap();
    let stale = links(&app);
    assert_eq!(stale.len(), 1, "{stale:#?}");
    assert_eq!(stale[0].link.state, State::Stale, "{stale:#?}");
}
