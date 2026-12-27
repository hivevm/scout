//! The application on a SQLite database file: what it derived outlives a restart, the
//! configuration sets how long changes are kept, and the server prunes once each time a run
//! completes.

mod common;

use std::net::{IpAddr, Ipv4Addr};
use std::sync::atomic::{AtomicU64, Ordering};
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

fn devices(app: &App) -> Vec<Device> {
    app.core()
        .devices(&DeviceFilter::default(), Page::default())
        .unwrap()
        .items
}

// Verifies: API-derive-per-wave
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

// Verifies: API-derive-per-wave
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

// Verifies: API-derive-per-wave Q-3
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

// Verifies: API-derive-per-wave Q-3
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

// Verifies: API-derive-per-wave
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

// Verifies: API-derive-per-wave API-lists-in-force-by-order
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
    let id = start_run(&app);
    assert_eq!(after_the_run(&pruned).unwrap(), 1);
    assert!(completed(&app, &id).completed);
    assert_eq!(app.prune().unwrap(), 0, "the change outlived the run");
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

// Verifies: API-derive-per-wave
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
    // The change of o1 is 31 days old now, the change of o3 29 days.
    clock.advance(29 * DAY);
    let id = start_run(&app);
    assert_eq!(after_the_run(&pruned).unwrap(), 1);
    assert!(completed(&app, &id).completed);
    clock.advance(2 * DAY);
    assert_eq!(
        app.prune().unwrap(),
        1,
        "the change of 29 days did not stay"
    );
}

// Verifies: API-derive-per-wave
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
    assert_eq!(completed(&app, &id), before);
}
