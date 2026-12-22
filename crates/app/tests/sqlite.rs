//! The application on a SQLite database file: what it derived outlives a restart, and the
//! configuration sets how long changes are kept.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime};

use adapter_sqlite::Clock;
use app::{App, Config};
use core_app::{DeviceFilter, Inquiry, ObservationIntake, Page};
use core_model::schema::discovery::reachable::v1::Reachable;
use core_model::{Batch, Device, Identifier, Kind, Observation};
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

// Verifies: API-sqlite-transaction-per-batch
#[test]
fn after_a_restart_the_inquiry_lists_the_same_devices() {
    let dir = TempDir::new().unwrap();
    let config = Config::new(dir.path().join("scout.db"));
    let before = {
        let app = App::open(&config).unwrap();
        let observations = vec![
            reachable("o1", "192.0.2.10", true),
            reachable("o2", "192.0.2.11", true),
        ];
        app.core().submit(Batch { observations }).unwrap();
        devices(&app)
    };
    assert_eq!(before.len(), 2);
    let app = App::open(&config).unwrap();
    assert_eq!(devices(&app), before);
}

// Verifies: API-sqlite-transaction-per-batch
#[test]
fn the_configured_retention_decides_what_pruning_removes() {
    let dir = TempDir::new().unwrap();
    let clock = Arc::new(TestClock(AtomicU64::new(1_766_400_000_000)));
    let mut config = Config::new(dir.path().join("scout.db"));
    assert_eq!(config.retention, 90 * DAY);
    config.retention = 30 * DAY;
    let app = App::open_with_clock(&config, clock.clone()).unwrap();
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
