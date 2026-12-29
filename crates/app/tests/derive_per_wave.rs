//! When a run derives its scope: once at the end of each wave, through the core's runner on the
//! memory adapter, with a deriver that counts its calls (API-subject-data-ends-after-absence §16
//! to §20).

mod common;

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, SystemTime};

use adapter_memory::MemoryRepository;
use adapter_secrets_file::FileSealer;
use adapter_sqlite::{Clock, SqliteRepository, SystemClock};
use app::{App, OpenError, Parts};
use core_app::{
    Changes, Core, Derivation, DeriveInput, DeriveScope, Derived, Deriver, DeviceFilter, Fault,
    Gate, Inquiry, Keyring, LinkFilter, ObservationIntake, ObservationQuery, Page, Paged,
    PlanInput, Planner, Repository, Runner, ScanDispatch, ScopedLink, StoreError, Stored,
    TargetFailure,
};
use core_model::schema::discovery::reachable::v1::Reachable;
use core_model::{
    AddressRange, Batch, Credential, Device, DeviceId, Identifier, Job, Kind, Name, Observation,
    Scope, Source,
};
use prost::Message;
use tempfile::TempDir;

/// A domain module that counts its calls and derives one device for each address observed.
struct Counting(Arc<AtomicUsize>);

impl Deriver for Counting {
    fn name(&self) -> &'static str {
        "inventory"
    }

    fn derive(&self, input: &DeriveInput) -> Derived {
        self.0.fetch_add(1, Ordering::SeqCst);
        let mut ids: Vec<_> = input
            .observations
            .iter()
            .flat_map(|o| o.subject.iter().map(|id| id.value.clone()))
            .collect();
        ids.sort();
        ids.dedup();
        Derived {
            devices: ids
                .into_iter()
                .map(|id| Device {
                    id: DeviceId(id),
                    scope: input.scope.clone(),
                    ..Device::default()
                })
                .collect(),
            ..Derived::default()
        }
    }
}

/// A repository, the memory adapter by default, whose derivations fail while `fail` is set, and
/// always in the scope `failing` names, and whose marked scopes are not read while `unread` is set.
struct Flaky<R: ?Sized = MemoryRepository> {
    inner: Arc<R>,
    fail: AtomicBool,
    failing: Option<&'static str>,
    unread: Option<&'static AtomicBool>,
}

impl Default for Flaky {
    fn default() -> Self {
        Self::on(Arc::new(MemoryRepository::new()))
    }
}

impl<R: ?Sized> Flaky<R> {
    fn on(inner: Arc<R>) -> Self {
        Self {
            inner,
            fail: AtomicBool::new(false),
            failing: None,
            unread: None,
        }
    }

    fn unread_while(inner: Arc<R>, unread: &'static AtomicBool) -> Self {
        Self {
            unread: Some(unread),
            ..Self::on(inner)
        }
    }

    fn failing_in(inner: Arc<R>, scope: &'static str) -> Self {
        Self {
            failing: Some(scope),
            ..Self::on(inner)
        }
    }
}

impl<R: Repository + ?Sized> Stored for Flaky<R> {
    fn observations(&self, query: &ObservationQuery) -> Result<Vec<Observation>, StoreError> {
        self.inner.observations(query)
    }

    fn derived(&self, target: &DeriveScope) -> Result<Derived, StoreError> {
        self.inner.derived(target)
    }
}

impl<R: Repository + ?Sized> Repository for Flaky<R> {
    fn append(&self, batch: &Batch) -> Result<Changes, StoreError> {
        self.inner.append(batch)
    }

    fn derive(&self, scope: &str, derive: &Derivation<'_>) -> Result<bool, StoreError> {
        let failing = |scope: &str, stored: &dyn Stored| {
            if self.fail.load(Ordering::SeqCst) || self.failing == Some(scope) {
                return Err(StoreError("the store is full".into()));
            }
            derive(scope, stored)
        };
        self.inner.derive(scope, &failing)
    }

    fn marked(&self) -> Result<Vec<String>, StoreError> {
        if self
            .unread
            .is_some_and(|unread| unread.load(Ordering::SeqCst))
        {
            return Err(StoreError("the marks are not read".into()));
        }
        self.inner.marked()
    }

    fn devices(&self, filter: &DeviceFilter, page: Page) -> Result<Paged<Device>, StoreError> {
        self.inner.devices(filter, page)
    }

    fn links(&self, filter: &LinkFilter, page: Page) -> Result<Paged<ScopedLink>, StoreError> {
        self.inner.links(filter, page)
    }

    fn locations(
        &self,
        filter: &core_app::LocationFilter,
        page: Page,
    ) -> Result<Paged<core_app::ScopedLocation>, StoreError> {
        self.inner.locations(filter, page)
    }

    fn moves(
        &self,
        filter: &core_app::LocationFilter,
        page: Page,
    ) -> Result<Paged<core_app::ScopedMove>, StoreError> {
        self.inner.moves(filter, page)
    }

    fn define_scope(&self, scope: &Scope) -> Result<(), StoreError> {
        self.inner.define_scope(scope)
    }

    fn scopes(&self) -> Result<Vec<Scope>, StoreError> {
        self.inner.scopes()
    }
}

/// A planner that yields its waves in turn, each once the one before was dispatched, and records
/// how many devices were listed each time it was asked.
struct Waves {
    waves: Vec<Vec<&'static str>>,
    repository: Arc<Flaky>,
    listed: Arc<Mutex<Vec<usize>>>,
}

impl Planner for Waves {
    fn targets(&self, input: &PlanInput<'_>) -> Vec<Job> {
        let listed = self
            .repository
            .devices(&DeviceFilter::default(), Page::default())
            .unwrap()
            .total;
        self.listed.lock().unwrap().push(listed);
        let dispatched = |target: &&str| input.dispatched.iter().any(|j| j.target == *target);
        let Some(wave) = self.waves.iter().find(|wave| !wave.iter().all(dispatched)) else {
            return Vec::new();
        };
        wave.iter()
            .map(|target| Job {
                run: input.run.into(),
                scope: input.scope.name.to_string(),
                target: (*target).into(),
                hop: 0,
            })
            .collect()
    }

    fn failures(&self, _batch: &Batch) -> Vec<TargetFailure> {
        Vec::new()
    }
}

/// A collector whose every target answers that it is reachable, the same each time.
struct Reachables;

impl ScanDispatch for Reachables {
    fn dispatch(&self, job: &Job, _credentials: &[Credential]) -> Batch {
        Batch {
            observations: vec![reachable(
                &format!("{}/{}", job.run, job.target),
                &job.target,
            )],
        }
    }

    fn discard(&self) {}
}

fn reachable(id: &str, address: &str) -> Observation {
    reachable_in("lab", id, address)
}

fn reachable_in(scope: &str, id: &str, address: &str) -> Observation {
    Observation {
        id: id.into(),
        source: Some(Source {
            collector: "c1".into(),
            adapter: "test".into(),
            run: id.into(),
        }),
        observed_at_ms: 1_000,
        scope: scope.into(),
        subject: vec![Identifier::of("address", address)],
        kind: Some(Kind::of("discovery.reachable", 1)),
        complete: true,
        payload: Reachable {
            address: address.into(),
        }
        .encode_to_vec(),
    }
}

/// A runner over the scope `lab` with the planner of the waves, its core, its repository, the
/// count of derivations, and how many devices were listed each time the planner was asked.
struct Wired {
    runner: Runner,
    core: Arc<Core>,
    repository: Arc<Flaky>,
    derived: Arc<AtomicUsize>,
    listed: Arc<Mutex<Vec<usize>>>,
    _dir: TempDir,
}

fn wired(waves: Vec<Vec<&'static str>>) -> Wired {
    let dir = TempDir::new().unwrap();
    let key = dir.path().join("scout.key");
    adapter_secrets_file::create_key(&key).unwrap();
    let repository = Arc::new(Flaky::default());
    let derived = Arc::new(AtomicUsize::new(0));
    let core = Arc::new(Core::new(
        repository.clone(),
        vec![Box::new(Counting(derived.clone()))],
    ));
    Repository::define_scope(
        &*repository,
        &Scope {
            name: Name::new("lab").unwrap(),
            ranges: vec![
                AddressRange::new("192.0.2.0".parse().unwrap(), "192.0.2.255".parse().unwrap())
                    .unwrap(),
            ],
            exclusions: Vec::new(),
            hop_limit: 3,
        },
    )
    .unwrap();
    let gate = Arc::new(Gate::new(Arc::new(Reachables)));
    let credentials = Arc::new(MemoryRepository::new());
    let keyring = Keyring::open(
        credentials,
        Arc::new(FileSealer::open(&key).unwrap()),
        Some(gate.clone()),
    )
    .unwrap();
    let listed = Arc::new(Mutex::new(Vec::new()));
    let planner = Waves {
        waves,
        repository: repository.clone(),
        listed: listed.clone(),
    };
    let runner = Runner::new(
        repository.clone(),
        core.clone(),
        Arc::new(keyring),
        gate,
        Box::new(planner),
    );
    Wired {
        runner,
        core,
        repository,
        derived,
        listed,
        _dir: dir,
    }
}

impl Wired {
    fn derivations(&self) -> usize {
        self.derived.load(Ordering::SeqCst)
    }

    fn devices(&self) -> Vec<String> {
        self.core
            .devices(&DeviceFilter::default(), Page::default())
            .unwrap()
            .items
            .into_iter()
            .map(|d| d.id.0)
            .collect()
    }

    /// Drives the run as `app` does: each wave's jobs, then the next call, until none is yielded.
    fn drive(&self, id: &str) {
        self.runner.begin(id, "lab", None).unwrap();
        loop {
            let jobs = self.runner.next(id);
            if jobs.is_empty() {
                break;
            }
            for job in &jobs {
                self.runner.run_job(job);
            }
        }
        self.runner.finish(id);
    }
}

const ONE_WAVE: [&str; 5] = [
    "192.0.2.1",
    "192.0.2.2",
    "192.0.2.3",
    "192.0.2.4",
    "192.0.2.5",
];

// Verifies: API-subject-data-ends-after-absence
/// A run of many jobs in one wave stores each job's batch without a derivation, and derives its
/// scope once, when the call after the wave yields no job.
#[test]
fn a_wave_of_many_jobs_derives_its_scope_once_at_its_end() {
    let wired = wired(vec![ONE_WAVE.to_vec()]);
    wired.runner.begin("r1", "lab", None).unwrap();
    let jobs = wired.runner.next("r1");
    assert_eq!(jobs.len(), 5);
    for job in &jobs {
        wired.runner.run_job(job);
    }
    assert_eq!(wired.derivations(), 0, "no job's intake derives");
    assert_eq!(wired.repository.marked().unwrap(), ["lab"]);

    assert!(wired.runner.next("r1").is_empty());
    assert_eq!(wired.derivations(), 1);
    assert!(wired.repository.marked().unwrap().is_empty());
}

// Verifies: API-subject-data-ends-after-absence
/// A run of three waves derives at most three times, and each derivation is committed before the
/// next wave is planned.
#[test]
fn three_waves_derive_at_most_three_times_each_before_the_next_plan() {
    let wired = wired(vec![
        vec!["192.0.2.1"],
        vec!["192.0.2.2", "192.0.2.3"],
        vec!["192.0.2.4"],
    ]);
    wired.drive("r1");
    assert!(wired.derivations() <= 3, "{}", wired.derivations());
    assert_eq!(wired.derivations(), 3);
    assert_eq!(
        *wired.listed.lock().unwrap(),
        [0, 1, 3, 4],
        "each plan sees the devices of every wave before it"
    );
}

// Verifies: API-subject-data-ends-after-absence
/// A second run that stores nothing derives nothing.
#[test]
fn a_second_run_that_stores_nothing_derives_nothing() {
    let wired = wired(vec![ONE_WAVE.to_vec()]);
    wired.drive("r1");
    assert_eq!(wired.derivations(), 1);

    wired.drive("r2");
    assert_eq!(wired.derivations(), 1);
    assert!(wired.runner.status("r2").unwrap().failed.is_empty());
}

// Verifies: API-subject-data-ends-after-absence
/// A derivation that failed stands in the run's status as a failure of the server and leaves the
/// scope marked; the next wave derives it though that wave stored nothing new.
#[test]
fn a_failed_derivation_is_a_server_failure_and_the_next_wave_derives() {
    let wired = wired(vec![
        vec!["192.0.2.1"],
        vec!["192.0.2.2"],
        vec!["192.0.2.3"],
    ]);
    wired.drive("r0");
    let derived = wired.derivations();
    let r1 = || wired.runner.status("r1").unwrap();

    wired.runner.begin("r1", "lab", None).unwrap();
    let first = wired.runner.next("r1");
    for job in &first {
        wired.runner.run_job(job);
    }
    // The targets of r1 answer as they did in r0, so its jobs store nothing. One change, stored as
    // a job of the first wave would store it, marks the scope.
    wired
        .repository
        .append(&Batch {
            observations: vec![reachable("r1/changed", "192.0.2.9")],
        })
        .unwrap();
    wired.repository.fail.store(true, Ordering::SeqCst);
    let second = wired.runner.next("r1");
    assert_eq!(second.len(), 1, "the run goes on to its next wave");
    assert_eq!(wired.repository.marked().unwrap(), ["lab"]);
    let failed = r1().failed;
    assert_eq!(failed.len(), 1);
    assert_eq!(failed[0].fault, Fault::Server);
    assert!(failed[0].reason.contains("the store is full"), "{failed:?}");

    wired.repository.fail.store(false, Ordering::SeqCst);
    for job in &second {
        wired.runner.run_job(job);
    }
    let _third = wired.runner.next("r1");
    assert_eq!(
        wired.derivations(),
        derived + 1,
        "derived though it stored nothing"
    );
    assert!(wired.repository.marked().unwrap().is_empty());
    assert!(wired.devices().contains(&"192.0.2.9".to_owned()));
}

// Verifies: API-subject-data-ends-after-absence
/// When a run reports itself completed, the devices hold every observation of the run.
#[test]
fn a_completed_run_lists_every_device_it_observed() {
    let wired = wired(vec![ONE_WAVE.to_vec(), vec!["192.0.2.6"]]);
    wired.drive("r1");
    assert!(wired.runner.status("r1").unwrap().completed);
    assert_eq!(
        wired.devices(),
        [
            "192.0.2.1",
            "192.0.2.2",
            "192.0.2.3",
            "192.0.2.4",
            "192.0.2.5",
            "192.0.2.6"
        ]
    );
}

// Verifies: API-subject-data-ends-after-absence
/// A query of devices or links while the scope is marked returns the results last committed, and
/// no derivation runs.
#[test]
fn a_query_of_a_marked_scope_returns_what_was_committed_and_derives_nothing() {
    let wired = wired(vec![vec!["192.0.2.1"], vec!["192.0.2.2"]]);
    wired.runner.begin("r1", "lab", None).unwrap();
    for job in &wired.runner.next("r1") {
        wired.runner.run_job(job);
    }
    for job in &wired.runner.next("r1") {
        wired.runner.run_job(job);
    }
    assert_eq!(wired.derivations(), 1);
    assert_eq!(wired.repository.marked().unwrap(), ["lab"]);

    assert_eq!(wired.devices(), ["192.0.2.1"]);
    let links = wired
        .core
        .links(&LinkFilter::default(), Page::default())
        .unwrap();
    assert_eq!(links.total, 0);
    assert_eq!(wired.derivations(), 1);
    assert_eq!(wired.repository.marked().unwrap(), ["lab"]);
}

// Verifies: API-subject-data-ends-after-absence
/// A batch submitted outside a run is listed when its intake returns, and its derivation covers
/// what a running wave stored in the scope before it.
#[test]
fn a_batch_outside_a_run_is_listed_when_its_intake_returns() {
    let wired = wired(vec![vec!["192.0.2.1"]]);
    wired.runner.begin("r1", "lab", None).unwrap();
    for job in &wired.runner.next("r1") {
        wired.runner.run_job(job);
    }
    assert!(wired.devices().is_empty());

    let receipt = wired
        .core
        .submit(Batch {
            observations: vec![reachable("by-hand", "192.0.2.7")],
        })
        .unwrap();
    assert_eq!(receipt.stored, ["by-hand"]);
    assert_eq!(wired.devices(), ["192.0.2.1", "192.0.2.7"]);
    assert!(wired.repository.marked().unwrap().is_empty());
}

// Verifies: API-subject-data-ends-after-absence
/// A batch outside a run whose derivation fails stays stored, its scope marked, and the intake
/// fails; the same batch sent again stores nothing, and its intake derives the scope, so the batch
/// is listed when it returns.
#[test]
fn a_batch_outside_a_run_whose_derivation_failed_is_derived_when_it_is_sent_again() {
    let wired = wired(Vec::new());
    let batch = || Batch {
        observations: vec![reachable("by-hand", "192.0.2.7")],
    };
    wired.repository.fail.store(true, Ordering::SeqCst);
    assert!(wired.core.submit(batch()).is_err());
    assert_eq!(wired.repository.marked().unwrap(), ["lab"]);
    let stored = wired
        .repository
        .observations(&ObservationQuery::default())
        .unwrap();
    assert_eq!(stored.len(), 1);
    assert!(wired.devices().is_empty());

    wired.repository.fail.store(false, Ordering::SeqCst);
    let receipt = wired.core.submit(batch()).unwrap();
    assert!(receipt.stored.is_empty(), "{receipt:?}");
    assert_eq!(wired.devices(), ["192.0.2.7"]);
    assert!(wired.repository.marked().unwrap().is_empty());
}

// Verifies: API-subject-data-ends-after-absence
/// The start of the application derives each marked scope before it serves, and fails where that
/// derivation fails, naming each scope that failed, the scopes still marked.
#[test]
fn the_start_derives_each_marked_scope_and_fails_where_it_fails() {
    let repository = Arc::new(Flaky::default());
    repository
        .append(&Batch {
            observations: vec![
                reachable("o1", "192.0.2.1"),
                reachable_in("dc", "o2", "198.51.100.1"),
            ],
        })
        .unwrap();
    repository.fail.store(true, Ordering::SeqCst);
    let error = app::core_on(repository.clone())
        .err()
        .expect("the start fails");
    assert_eq!(
        error,
        StoreError("dc: the store is full; lab: the store is full".into())
    );
    assert_eq!(repository.marked().unwrap(), ["dc", "lab"]);

    repository.fail.store(false, Ordering::SeqCst);
    let core = app::core_on(repository.clone()).unwrap();
    let listed = core
        .devices(&DeviceFilter::default(), Page::default())
        .unwrap();
    assert_eq!(listed.total, 2);
    assert!(repository.marked().unwrap().is_empty());
}

// Verifies: API-subject-data-ends-after-absence
/// `scout serve` does not start on a database with a marked scope that does not derive: the
/// application's open fails and says why, the scope stays marked, and the next open derives it.
#[test]
fn the_application_does_not_open_where_a_marked_scope_does_not_derive() {
    let dir = TempDir::new().unwrap();
    let key = dir.path().join("scout.key");
    app::create_key(&key).unwrap();
    let config = app::Config::new(dir.path().join("scout.db"), key);
    drop(App::open(&config, common::idle()).unwrap());
    let database =
        Arc::new(SqliteRepository::open(&config.database, Arc::new(SystemClock)).unwrap());
    database
        .append(&Batch {
            observations: vec![reachable("o1", "192.0.2.1")],
        })
        .unwrap();

    let failing = |repository: Arc<SqliteRepository>| -> Arc<dyn Repository> {
        let flaky = Flaky::on(repository);
        flaky.fail.store(true, Ordering::SeqCst);
        Arc::new(flaky)
    };
    let Err(error) = App::open(
        &config,
        Parts {
            repository: failing,
            ..common::idle()
        },
    ) else {
        panic!("the application opened");
    };
    assert!(matches!(error, OpenError::Derive(_)), "{error:?}");
    assert_eq!(
        error.to_string(),
        "a marked scope did not derive: store: lab: the store is full"
    );
    assert_eq!(database.marked().unwrap(), ["lab"]);

    let app = App::open(&config, common::idle()).unwrap();
    let listed = app
        .core()
        .devices(&DeviceFilter::default(), Page::default())
        .unwrap();
    assert_eq!(listed.total, 1);
    assert!(database.marked().unwrap().is_empty());
}

/// A clock that reads a day after the Unix epoch: what it stamps is long past the retention by the
/// clock of the system.
struct LongAgo;

impl Clock for LongAgo {
    fn now(&self) -> SystemTime {
        SystemTime::UNIX_EPOCH + Duration::from_secs(24 * 60 * 60)
    }
}

// Verifies: API-subject-data-ends-after-absence
/// A derivation after a prune of `app` that fails leaves the scope the prune marked marked, and is
/// logged once for each scope that failed, as a prune that failed is: after a run, by the run, the
/// scope, and the error of the store; after `App::prune`, by the scope and the error of the store.
/// It fails neither prune. The run is of the scope `office`, whose wave marks `office` alone: the
/// mark of `lab` is the one the prune set when it ended o1.
#[test]
fn a_derivation_after_a_prune_that_fails_leaves_its_scope_marked_and_is_logged_once() {
    let dir = TempDir::new().unwrap();
    let key = dir.path().join("scout.key");
    app::create_key(&key).unwrap();
    let config = app::Config::new(dir.path().join("scout.db"), key);
    drop(App::open(&config, common::idle()).unwrap());
    let database = Arc::new(SqliteRepository::open(&config.database, Arc::new(LongAgo)).unwrap());
    database
        .append(&Batch {
            observations: vec![reachable("o1", "192.0.2.1")],
        })
        .unwrap();
    // Derived when the application opens, so that only the prune marks `lab` again.
    drop(App::open(&config, common::idle()).unwrap());
    assert!(database.marked().unwrap().is_empty());

    let failing = |repository: Arc<SqliteRepository>| -> Arc<dyn Repository> {
        let flaky = Flaky::on(repository);
        flaky.fail.store(true, Ordering::SeqCst);
        Arc::new(flaky)
    };
    let (sender, logs) = mpsc::channel();
    let sender = Mutex::new(sender);
    let parts = Parts {
        repository: failing,
        log: Arc::new(move |message: &str| {
            sender.lock().unwrap().send(message.to_owned()).unwrap();
        }),
        ..common::idle()
    };
    let app = App::open(&config, parts).unwrap();
    let address = "192.0.2.200".parse().unwrap();
    let office = Scope {
        ranges: vec![AddressRange::new(address, address).unwrap()],
        ..Scope::named(Name::new("office").unwrap())
    };
    database.define_scope(&office).unwrap();
    let id = app.services().runs.start("office", None).unwrap().id;
    for scope in ["lab", "office"] {
        let logged = logs
            .recv_timeout(Duration::from_secs(60))
            .expect("a failed derivation after the run was not logged");
        assert!(logged.contains(&id), "{logged}");
        assert!(logged.contains(&format!("scope {scope} ")), "{logged}");
        assert!(logged.contains("the store is full"), "{logged}");
        // `scripts/load-test.sh` fails on a line that starts so.
        let failed = format!(
            "the derivation of the scope {scope} after the prune after the run {id} failed: "
        );
        assert!(logged.starts_with(&failed), "{logged}");
    }
    took_after(&logs, &id);
    let in_lab = ObservationQuery {
        scope: Some("lab".into()),
    };
    assert!(
        database.observations(&in_lab).unwrap().is_empty(),
        "o1 ended"
    );
    assert_eq!(database.marked().unwrap(), ["lab", "office"]);
    let listed = app
        .core()
        .devices(&DeviceFilter::default(), Page::default())
        .unwrap();
    assert_eq!(listed.total, 1, "the results are as they were");

    assert!(app.prune().is_ok());
    for scope in ["lab", "office"] {
        let logged = logs
            .try_recv()
            .expect("a failed derivation after App::prune was not logged");
        assert!(logged.contains(&format!("scope {scope} ")), "{logged}");
        assert!(logged.contains("the store is full"), "{logged}");
    }
    assert_eq!(database.marked().unwrap(), ["lab", "office"]);
    assert!(logs.try_recv().is_err(), "logged more than once");
}

/// Receives the line the driver logs last after the run: how long the prune and the derivation
/// after it took, which a derivation that failed leaves logged too.
fn took_after(logs: &mpsc::Receiver<String>, id: &str) {
    let logged = logs
        .recv_timeout(Duration::from_secs(60))
        .expect("how long the prune after the run took was not logged");
    let took = format!("the prune after the run {id} took ");
    assert!(logged.starts_with(&took), "{logged}");
}

/// A database at the configuration with an observation in the scope `dc` and one in `lab`, both
/// stamped long ago and derived by an open, so that the next prune ends both and marks both
/// scopes.
fn ended_in_dc_and_lab(config: &app::Config) -> Arc<SqliteRepository> {
    drop(App::open(config, common::idle()).unwrap());
    let database = Arc::new(SqliteRepository::open(&config.database, Arc::new(LongAgo)).unwrap());
    database
        .append(&Batch {
            observations: vec![
                reachable_in("dc", "o1", "198.51.100.1"),
                reachable_in("lab", "o2", "192.0.2.1"),
            ],
        })
        .unwrap();
    drop(App::open(config, common::idle()).unwrap());
    assert!(database.marked().unwrap().is_empty());
    database
}

/// The database whose derivations fail in the scope `dc`, the first of `dc` and `lab` by name.
fn failing_in_dc(repository: Arc<SqliteRepository>) -> Arc<dyn Repository> {
    Arc::new(Flaky::failing_in(repository, "dc"))
}

/// Parts whose derivations fail in `dc`, and which send each line they log.
fn failing_in_dc_and_logged() -> (Parts, mpsc::Receiver<String>) {
    let (sender, logs) = mpsc::channel();
    let sender = Mutex::new(sender);
    let parts = Parts {
        repository: failing_in_dc,
        log: Arc::new(move |message: &str| {
            sender.lock().unwrap().send(message.to_owned()).unwrap();
        }),
        ..common::idle()
    };
    (parts, logs)
}

/// How many devices the application lists, in every scope.
fn listed(app: &App) -> usize {
    app.core()
        .devices(&DeviceFilter::default(), Page::default())
        .unwrap()
        .total
}

// Verifies: API-subject-data-ends-after-absence
/// `App::prune` derives every scope the prune marked, also after one that fails (§35): of `dc` and
/// `lab`, `dc` fails and stays marked with its results as they were, `lab` derives without the
/// subject that ended, and the failure of `dc` is logged once, naming it.
#[test]
fn a_prune_through_the_application_derives_every_marked_scope_after_one_that_fails() {
    let dir = TempDir::new().unwrap();
    let key = dir.path().join("scout.key");
    app::create_key(&key).unwrap();
    let config = app::Config::new(dir.path().join("scout.db"), key);
    let database = ended_in_dc_and_lab(&config);
    let (parts, logs) = failing_in_dc_and_logged();
    let app = App::open(&config, parts).unwrap();
    assert_eq!(listed(&app), 2);

    assert!(app.prune().is_ok());
    assert_eq!(database.marked().unwrap(), ["dc"]);
    assert_eq!(listed(&app), 1, "lab lists nothing, dc as it was");
    let logged = logs.try_recv().expect("the failure of dc was not logged");
    assert!(logged.contains("scope dc "), "{logged}");
    assert!(logged.contains("the store is full"), "{logged}");
    assert!(
        logs.try_recv().is_err(),
        "logged more than the failure of dc"
    );
}

// Verifies: API-subject-data-ends-after-absence
/// The driver's prune after a run derives every scope the prune marked, also after one that fails
/// (§35), as `App::prune` does: of `dc` and `lab`, `dc` fails and stays marked, `lab` derives, and
/// the failure of `dc` is logged once, by the run and the scope. The run is of the scope `office`.
#[test]
fn the_prune_after_a_run_derives_every_marked_scope_after_one_that_fails() {
    let dir = TempDir::new().unwrap();
    let key = dir.path().join("scout.key");
    app::create_key(&key).unwrap();
    let config = app::Config::new(dir.path().join("scout.db"), key);
    let database = ended_in_dc_and_lab(&config);
    let (parts, logs) = failing_in_dc_and_logged();
    let app = App::open(&config, parts).unwrap();
    let address = "192.0.2.200".parse().unwrap();
    let office = Scope {
        ranges: vec![AddressRange::new(address, address).unwrap()],
        ..Scope::named(Name::new("office").unwrap())
    };
    database.define_scope(&office).unwrap();

    let id = app.services().runs.start("office", None).unwrap().id;
    let logged = logs
        .recv_timeout(Duration::from_secs(60))
        .expect("the failure of dc after the run was not logged");
    assert!(logged.contains(&id), "{logged}");
    assert!(logged.contains("scope dc "), "{logged}");
    assert!(logged.contains("the store is full"), "{logged}");
    took_after(&logs, &id);
    // `app` logs the failure of `dc` once it tried every marked scope, so `lab` is derived by
    // now. The loop holds only for an `app` that logs each failure as it happens; its deadline
    // guards a derivation that never comes.
    let deadline = std::time::Instant::now() + Duration::from_secs(60);
    while database.marked().unwrap() != ["dc"] {
        assert!(
            std::time::Instant::now() < deadline,
            "{:?}",
            database.marked().unwrap()
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(listed(&app), 1, "lab lists nothing, dc as it was");
    assert!(
        logs.try_recv().is_err(),
        "logged more than the failure of dc"
    );
}

// Verifies: API-subject-data-ends-after-absence
/// A start with a marked scope that fails derives every other marked scope first, then fails to
/// start and names each failure (§21): of `dc` and `lab`, `lab` derives, `dc` stays marked, and the
/// open fails naming `dc` alone.
#[test]
fn a_start_derives_every_other_marked_scope_then_fails_naming_each_failure() {
    let dir = TempDir::new().unwrap();
    let key = dir.path().join("scout.key");
    app::create_key(&key).unwrap();
    let config = app::Config::new(dir.path().join("scout.db"), key);
    drop(App::open(&config, common::idle()).unwrap());
    let database =
        Arc::new(SqliteRepository::open(&config.database, Arc::new(SystemClock)).unwrap());
    database
        .append(&Batch {
            observations: vec![
                reachable_in("dc", "o1", "198.51.100.1"),
                reachable_in("lab", "o2", "192.0.2.1"),
            ],
        })
        .unwrap();
    assert_eq!(database.marked().unwrap(), ["dc", "lab"]);

    let Err(error) = App::open(
        &config,
        Parts {
            repository: failing_in_dc,
            ..common::idle()
        },
    ) else {
        panic!("the application opened");
    };
    assert!(matches!(error, OpenError::Derive(_)), "{error:?}");
    assert_eq!(
        error.to_string(),
        "a marked scope did not derive: store: dc: the store is full"
    );
    assert_eq!(database.marked().unwrap(), ["dc"]);
}

/// Set while the repository of
/// `a_prune_whose_marked_scopes_are_not_read_is_logged_once_and_fails_nothing` reads no marked
/// scope.
static UNREAD: AtomicBool = AtomicBool::new(false);

// Verifies: API-subject-data-ends-after-absence
/// A prune after which the marked scopes are not read derives none, logs that once by the error of
/// the store, and fails nothing of the prune (§35).
#[test]
fn a_prune_whose_marked_scopes_are_not_read_is_logged_once_and_fails_nothing() {
    let dir = TempDir::new().unwrap();
    let key = dir.path().join("scout.key");
    app::create_key(&key).unwrap();
    let config = app::Config::new(dir.path().join("scout.db"), key);
    let database = ended_in_dc_and_lab(&config);
    let (sender, logs) = mpsc::channel();
    let sender = Mutex::new(sender);
    let parts = Parts {
        repository: |repository| Arc::new(Flaky::unread_while(repository, &UNREAD)),
        log: Arc::new(move |message: &str| {
            sender.lock().unwrap().send(message.to_owned()).unwrap();
        }),
        ..common::idle()
    };
    let app = App::open(&config, parts).unwrap();

    UNREAD.store(true, Ordering::SeqCst);
    let pruned = app.prune();
    UNREAD.store(false, Ordering::SeqCst);
    assert!(pruned.is_ok(), "{pruned:?}");
    let logged = logs.try_recv().expect("the marks not read were not logged");
    assert!(logged.contains("the marks are not read"), "{logged}");
    // `scripts/load-test.sh` fails on a line that starts so, with the run after `the prune`.
    assert!(
        logged.starts_with("the derivation after the prune failed: "),
        "{logged}"
    );
    assert!(logs.try_recv().is_err(), "logged more than once");
    assert_eq!(database.marked().unwrap(), ["dc", "lab"]);
}
