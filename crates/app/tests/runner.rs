//! The steps of a run through the core's runner, with a planner that records what it is asked
//! with: the bound of the hop limit, and what a finished run keeps.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use adapter_memory::MemoryRepository;
use adapter_secrets_file::FileSealer;
use core_app::{
    Core, CredentialEntry, CredentialError, CredentialStore, Credentials, Gate, HOP_LIMIT_BOUND,
    Keyring, PlanInput, Planner, Repository, Runner, ScanDispatch, SealedCredential, StoreError,
    TargetFailure,
};
use core_model::{
    AddressRange, Batch, Credential, Identifier, Job, Kind, Observation, Scope, Secret, Source,
    kinds,
};
use tempfile::TempDir;

/// What the planner was asked with, each time.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Asked {
    hop_limit: u32,
    start: usize,
    observations: usize,
    dispatched: usize,
}

/// A planner that records what it is asked with and yields the target `192.0.2.1` once.
#[derive(Default)]
struct Recording {
    asked: Arc<Mutex<Vec<Asked>>>,
}

impl Planner for Recording {
    fn targets(&self, input: &PlanInput<'_>) -> Vec<Job> {
        let mut asked = self.asked.lock().unwrap();
        asked.push(Asked {
            hop_limit: input.scope.hop_limit,
            start: input.start.len(),
            observations: input.observations.len(),
            dispatched: input.dispatched.len(),
        });
        if input.dispatched.is_empty() && !input.start.is_empty() {
            vec![Job {
                run: input.run.into(),
                scope: input.scope.name.to_string(),
                target: "192.0.2.1".into(),
                hop: 0,
            }]
        } else {
            Vec::new()
        }
    }

    fn failures(&self, _batch: &Batch) -> Vec<TargetFailure> {
        Vec::new()
    }
}

/// A collector whose every target reports one neighbour.
struct Neighbourly;

impl ScanDispatch for Neighbourly {
    fn dispatch(&self, job: &Job, _credentials: &[Credential]) -> Batch {
        Batch {
            observations: vec![Observation {
                id: format!("{}/{}/neighbor", job.run, job.target),
                source: Some(Source {
                    collector: "c1".into(),
                    adapter: "test".into(),
                    run: job.run.clone(),
                }),
                observed_at_ms: 1_000,
                scope: job.scope.clone(),
                subject: vec![Identifier::of("address", &job.target)],
                kind: Some(Kind::of(kinds::NEIGHBOR.0, kinds::NEIGHBOR.1)),
                complete: true,
                payload: Vec::new(),
            }],
        }
    }

    fn discard(&self) {}
}

/// A runner on a repository in memory that holds the scope `lab` of the hop limit, and what its
/// planner is asked with. The scope is stored through the repository, as one stored before the
/// core refused a hop limit over its bound.
fn runner(hop_limit: u32) -> (Runner, Arc<Mutex<Vec<Asked>>>, TempDir) {
    let dir = TempDir::new().unwrap();
    let key = dir.path().join("scout.key");
    adapter_secrets_file::create_key(&key).unwrap();
    let repository = Arc::new(MemoryRepository::new());
    let core = Arc::new(Core::new(repository.clone(), Vec::new()));
    Repository::define_scope(
        &*repository,
        &Scope {
            name: core_model::Name::new("lab").unwrap(),
            ranges: vec![
                AddressRange::new("192.0.2.1".parse().unwrap(), "192.0.2.1".parse().unwrap())
                    .unwrap(),
            ],
            exclusions: Vec::new(),
            hop_limit,
        },
    )
    .unwrap();
    let gate = Arc::new(Gate::new(Arc::new(Neighbourly)));
    let keyring = Keyring::open(
        repository.clone(),
        Arc::new(FileSealer::open(&key).unwrap()),
        Some(gate.clone()),
    )
    .unwrap();
    let planner = Recording::default();
    let asked = planner.asked.clone();
    let runner = Runner::new(repository, core, Arc::new(keyring), gate, Box::new(planner));
    (runner, asked, dir)
}

#[test]
fn a_hop_limit_stored_over_the_bound_plans_with_the_bound() {
    for (given, planned) in [
        (HOP_LIMIT_BOUND + 1, HOP_LIMIT_BOUND),
        (HOP_LIMIT_BOUND, HOP_LIMIT_BOUND),
    ] {
        let (runner, asked, _dir) = runner(given);
        runner.begin("r1", "lab", None).unwrap();
        let _ = runner.next("r1");

        assert_eq!(
            asked.lock().unwrap()[0].hop_limit,
            planned,
            "a scope of {given}"
        );
    }
    assert_eq!(HOP_LIMIT_BOUND, 16);
}

#[test]
fn a_finished_run_answers_its_status_and_keeps_nothing_it_planned_from() {
    let (runner, asked, _dir) = runner(1);
    runner.begin("r1", "lab", None).unwrap();
    for job in runner.next("r1") {
        runner.run_job(&job);
    }
    assert!(runner.next("r1").is_empty());
    assert_eq!(
        asked.lock().unwrap().last(),
        Some(&Asked {
            hop_limit: 1,
            start: 1,
            observations: 1,
            dispatched: 1,
        }),
        "the run planned from its start, its report, and its job"
    );

    runner.finish("r1");

    let status = runner.status("r1").unwrap();
    assert!(status.completed);
    assert_eq!(status.done, ["192.0.2.1"]);
    assert!(status.open.is_empty() && status.failed.is_empty());
    assert!(runner.next("r1").is_empty());
    assert_eq!(
        asked.lock().unwrap().last(),
        Some(&Asked {
            hop_limit: 1,
            start: 0,
            observations: 0,
            dispatched: 0,
        }),
        "a finished run keeps no start, report, or job"
    );
}

const FAKE_COMMUNITY: &str = "fake-community-gate-1";
const FAKE_ROTATED: &str = "fake-community-gate-rotated-2";

/// A point where a scripted call stops, while armed, until the test releases it.
#[derive(Default)]
struct Latch {
    state: Mutex<(bool, bool)>,
    wake: std::sync::Condvar,
}

impl Latch {
    fn arm(&self) {
        *self.state.lock().unwrap() = (true, false);
    }

    /// Stops here while armed, and says it was reached.
    fn pass(&self) {
        let mut state = self.state.lock().unwrap();
        if state.0 {
            state.1 = true;
            self.wake.notify_all();
        }
        while state.0 {
            state = self.wake.wait(state).unwrap();
        }
    }

    fn reached(&self) {
        let state = self.state.lock().unwrap();
        let (_state, timeout) = self
            .wake
            .wait_timeout_while(state, Duration::from_secs(10), |state| !state.1)
            .unwrap();
        assert!(!timeout.timed_out(), "the latch was not reached");
    }

    fn release(&self) {
        self.state.lock().unwrap().0 = false;
        self.wake.notify_all();
    }
}

/// What happened, in order: commits of the store, dispatches with their communities, discards.
#[derive(Default)]
struct Events(Mutex<Vec<String>>);

impl Events {
    fn push(&self, event: String) {
        self.0.lock().unwrap().push(event);
    }

    fn all(&self) -> Vec<String> {
        self.0.lock().unwrap().clone()
    }
}

/// A credential store in memory whose reads stop at one latch, whose writes stop after their
/// commit at another, and whose writes fail on request.
struct Scripted {
    inner: MemoryRepository,
    read: Latch,
    written: Latch,
    failing: AtomicBool,
    events: Arc<Events>,
}

impl Scripted {
    fn write(&self, write: impl FnOnce() -> Result<bool, StoreError>) -> Result<bool, StoreError> {
        if self.failing.load(Ordering::SeqCst) {
            return Err(StoreError("the scripted store fails".into()));
        }
        let changed = write()?;
        self.events.push("commit".into());
        self.written.pass();
        Ok(changed)
    }
}

impl CredentialStore for Scripted {
    fn add_sealed(&self, credential: &SealedCredential) -> Result<bool, StoreError> {
        self.inner.add_sealed(credential)
    }

    fn replace_sealed(&self, credential: &SealedCredential) -> Result<bool, StoreError> {
        self.write(|| self.inner.replace_sealed(credential))
    }

    fn delete_sealed(&self, name: &str) -> Result<bool, StoreError> {
        self.write(|| self.inner.delete_sealed(name))
    }

    fn sealed(&self, scope: Option<&str>) -> Result<Vec<SealedCredential>, StoreError> {
        self.read.pass();
        self.inner.sealed(scope)
    }

    fn check_value(&self, fresh: &[u8]) -> Result<Vec<u8>, StoreError> {
        self.inner.check_value(fresh)
    }
}

/// A collector that records each dispatch with the communities it was given, and each discard.
struct Recorded(Arc<Events>);

impl ScanDispatch for Recorded {
    fn dispatch(&self, job: &Job, credentials: &[Credential]) -> Batch {
        let communities: Vec<_> = credentials
            .iter()
            .filter_map(|credential| match credential {
                Credential::Community(secret) => Some(secret.expose()),
                Credential::User { .. } => None,
            })
            .collect();
        self.0
            .push(format!("dispatch {} {}", job.run, communities.join(",")));
        Batch::default()
    }

    fn discard(&self) {
        self.0.push("discard".into());
    }
}

/// A runner and its keyring on the scripted store, behind the gate before the recorded collector,
/// with the community of the tests stored for the scope `lab`.
struct Gated {
    runner: Arc<Runner>,
    keyring: Arc<Keyring>,
    store: Arc<Scripted>,
    events: Arc<Events>,
    _dir: TempDir,
}

fn gated() -> Gated {
    let dir = TempDir::new().unwrap();
    let key = dir.path().join("scout.key");
    adapter_secrets_file::create_key(&key).unwrap();
    let events = Arc::new(Events::default());
    let store = Arc::new(Scripted {
        inner: MemoryRepository::new(),
        read: Latch::default(),
        written: Latch::default(),
        failing: AtomicBool::new(false),
        events: events.clone(),
    });
    let gate = Arc::new(Gate::new(Arc::new(Recorded(events.clone()))));
    let keyring = Arc::new(
        Keyring::open(
            store.clone(),
            Arc::new(FileSealer::open(&key).unwrap()),
            Some(gate.clone()),
        )
        .unwrap(),
    );
    keyring
        .add_credential(
            "lab-v2c",
            "lab",
            &Credential::Community(Secret::new(FAKE_COMMUNITY)),
        )
        .unwrap();
    let repository = Arc::new(MemoryRepository::new());
    Repository::define_scope(
        &*repository,
        &Scope {
            name: core_model::Name::new("lab").unwrap(),
            ranges: vec![
                AddressRange::new("192.0.2.1".parse().unwrap(), "192.0.2.1".parse().unwrap())
                    .unwrap(),
            ],
            exclusions: Vec::new(),
            hop_limit: 1,
        },
    )
    .unwrap();
    let core = Arc::new(Core::new(repository.clone(), Vec::new()));
    let runner = Runner::new(
        repository,
        core,
        keyring.clone(),
        gate,
        Box::new(Recording::default()),
    );
    Gated {
        runner: Arc::new(runner),
        keyring,
        store,
        events,
        _dir: dir,
    }
}

impl Gated {
    /// Runs the one job of a new run of the identifier, in a thread of its own.
    fn job(&self, run: &str) -> std::thread::JoinHandle<()> {
        let runner = self.runner.clone();
        let run = run.to_owned();
        std::thread::spawn(move || {
            runner.begin(&run, "lab", None).unwrap();
            for job in runner.next(&run) {
                runner.run_job(&job);
            }
        })
    }

    fn replace(&self) -> std::thread::JoinHandle<Result<CredentialEntry, CredentialError>> {
        let keyring = self.keyring.clone();
        std::thread::spawn(move || {
            keyring.replace_credential(
                "lab-v2c",
                "lab",
                &Credential::Community(Secret::new(FAKE_ROTATED)),
            )
        })
    }
}

/// Joins the thread within a bounded time: a deadlock fails the test instead of hanging it.
fn joined<T>(thread: std::thread::JoinHandle<T>) -> T {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !thread.is_finished() {
        assert!(
            Instant::now() < deadline,
            "the thread did not end: deadlock"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    thread.join().unwrap()
}

// Verifies: SEC-credentials-sealed-in-sqlite
/// A job that comes after a replacement committed dispatches only after the discard, with the
/// new credential: no job opens credentials or dispatches between the commit and the discard
/// (§13).
#[test]
fn a_dispatch_after_a_replacement_committed_comes_after_the_discard() {
    let gated = gated();
    gated.store.written.arm();
    let replaced = gated.replace();
    gated.store.written.reached();

    let job = gated.job("r1");
    std::thread::sleep(Duration::from_millis(200));
    gated.store.written.release();
    joined(replaced).unwrap();
    joined(job);

    assert_eq!(
        gated.events.all(),
        [
            "commit".to_owned(),
            "discard".to_owned(),
            format!("dispatch r1 {FAKE_ROTATED}")
        ]
    );
}

// Verifies: SEC-credentials-sealed-in-sqlite
/// A job that holds the gate and has not yet opened its credentials ends, with the credential
/// before the change, and the replacement commits and is answered after it, without a deadlock:
/// the keyring waits for the job holding no lock of the store, and the job reads the store.
#[test]
fn a_replacement_waits_for_a_job_that_has_not_yet_opened_its_credentials() {
    let gated = gated();
    gated.store.read.arm();
    let job = gated.job("r1");
    gated.store.read.reached();

    let replaced = gated.replace();
    std::thread::sleep(Duration::from_millis(200));
    assert!(!replaced.is_finished(), "the replacement did not wait");
    assert!(gated.events.all().is_empty(), "{:?}", gated.events.all());
    gated.store.read.release();
    joined(job);
    joined(replaced).unwrap();

    assert_eq!(
        gated.events.all(),
        [
            format!("dispatch r1 {FAKE_COMMUNITY}"),
            "commit".to_owned(),
            "discard".to_owned()
        ]
    );
}

// Verifies: SEC-credentials-sealed-in-sqlite
/// A replacement or a deletion that the store fails is answered with the failure, discards
/// nothing, and leaves the gate free: the next job dispatches.
#[test]
fn a_change_the_store_fails_leaves_the_gate_free() {
    let gated = gated();
    gated.store.failing.store(true, Ordering::SeqCst);

    let replaced = joined(gated.replace());
    let keyring = gated.keyring.clone();
    let deleted = joined(std::thread::spawn(move || {
        keyring.delete_credential("lab-v2c")
    }));

    assert!(
        matches!(replaced, Err(CredentialError::Store(_))),
        "{replaced:?}"
    );
    assert!(
        matches!(deleted, Err(CredentialError::Store(_))),
        "{deleted:?}"
    );
    joined(gated.job("r1"));
    assert_eq!(
        gated.events.all(),
        [format!("dispatch r1 {FAKE_COMMUNITY}")]
    );
}
