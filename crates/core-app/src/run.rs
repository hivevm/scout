//! A run: one pass of discovery over a scope. The core offers its steps as synchronous functions,
//! and `app` drives them and awaits the jobs between them (ARC-synchronous-core §5).
//!
//! The planner, `mod-discovery`, decides the jobs from the scope, the start ranges, and the
//! neighbours the run's targets reported so far. Each job opens the credentials of its scope anew,
//! through the keyring, and the scan dispatch queries its target with them; what it returns goes
//! through the intake of the runs, which stores it and marks its scope. At the end of each wave,
//! before it plans the next, the runner derives the inventory and the topology of the marked scope
//! once (API-derive-per-wave §16, §17).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

use core_model::{AddressRange, Batch, Job, Observation, Scope, kinds};

use crate::core::size;
use crate::credential::Keyring;
use crate::error::StoreError;
use crate::ports::{Repository, RunIntake, SCOPE_LIMIT, ScanDispatch};

/// How many neighbour steps a run follows at most, whatever hop limit its scope names. A scope's
/// larger hop limit counts as this bound (the maintainer, 2026-12-23). The core refuses to define a
/// scope whose hop limit lies over it; a scope stored before keeps its own and runs bounded.
pub const HOP_LIMIT_BOUND: u32 = 16;

/// The planner of a run, a domain module: it yields the jobs a run has not dispatched yet, and
/// reads the failures of what a job returned, since only a domain module decodes a payload
/// (ARC-protobuf-schemas §5). It is internal, not a port.
pub trait Planner: Send + Sync {
    /// The jobs to dispatch next, from the input alone.
    fn targets(&self, input: &PlanInput<'_>) -> Vec<Job>;

    /// The failures of a batch that name a step, and each that does not decode, each with where
    /// the fault lies.
    fn failures(&self, batch: &Batch) -> Vec<TargetFailure>;
}

/// What the planner decides the jobs of a run from.
#[derive(Clone, Copy, Debug)]
pub struct PlanInput<'a> {
    /// The run.
    pub run: &'a str,
    /// The scope of the run, its hop limit within [`HOP_LIMIT_BOUND`].
    pub scope: &'a Scope,
    /// The ranges the run starts from.
    pub start: &'a [AddressRange],
    /// The neighbours the targets of the run reported so far, as `topology.neighbor/1`.
    pub observations: &'a [Observation],
    /// The jobs the run dispatched so far.
    pub dispatched: &'a [Job],
}

/// Inbound: an operator starts a run over a scope and follows it.
pub trait Runs: Send + Sync {
    /// Starts a run over the scope from the start ranges, or from its allowed ranges where none
    /// are given, and returns its status as it begins.
    ///
    /// # Errors
    ///
    /// Refuses a scope not defined, start ranges of more than [`SCOPE_LIMIT`] addresses, a start
    /// range that does not lie within the scope's allowed ranges, and a server without a
    /// collector; fails with the repository.
    fn start(&self, scope: &str, start: Option<Vec<AddressRange>>) -> Result<RunStatus, RunError>;

    /// The status of the run, or `None` where no run has the identifier.
    fn status(&self, id: &str) -> Option<RunStatus>;
}

/// Why a run did not start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunError {
    /// No scope has the name.
    UnknownScope(String),
    /// The start ranges hold more addresses than the limit.
    TooLarge {
        /// How many addresses they hold.
        size: u128,
        /// How many they may hold at most.
        limit: u128,
    },
    /// A start range does not lie within the allowed ranges of the scope: an address of it lies in
    /// none of them.
    Outside {
        /// The first start range so found.
        range: AddressRange,
        /// The name of the scope.
        scope: String,
    },
    /// The server has no collector to dispatch the jobs to.
    NoCollector,
    /// The repository failed.
    Store(StoreError),
}

impl fmt::Display for RunError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownScope(name) => write!(f, "the scope {name} is not defined"),
            Self::TooLarge { size, limit } => write!(
                f,
                "the start ranges hold {size} addresses, more than the limit of {limit}"
            ),
            Self::Outside { range, scope } => {
                write!(f, "the start range {}", range.first())?;
                if range.first() != range.last() {
                    write!(f, "-{}", range.last())?;
                }
                write!(
                    f,
                    " does not lie within the allowed ranges of the scope {scope}"
                )
            }
            Self::NoCollector => write!(f, "this server has no collector to run jobs"),
            Self::Store(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for RunError {}

/// Where a failure lies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    /// The query of the target failed: the target did not answer, refused, or answered in part.
    Target,
    /// The server failed, not the target, such as a collector whose client did not open. Nothing
    /// of the job is stored, so it does not count as the target's silence.
    Server,
}

/// One failure of a target in a run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetFailure {
    /// The target.
    pub target: String,
    /// The step of the query that failed.
    pub step: String,
    /// Why it failed.
    pub reason: String,
    /// Where the failure lies.
    pub fault: Fault,
}

/// How far a run has come.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunStatus {
    /// The run.
    pub id: String,
    /// Its scope.
    pub scope: String,
    /// Whether every job of it is done and the derivation of its last wave returned.
    pub completed: bool,
    /// The targets queried without a failure.
    pub done: Vec<String>,
    /// The targets dispatched and not yet back.
    pub open: Vec<String>,
    /// The failures of the targets that failed, each target once per step.
    pub failed: Vec<TargetFailure>,
    /// Each credential of the scope that did not open, by its name and scope alone
    /// (SEC-credentials-sealed-in-sqlite §8). The jobs went out without it.
    pub unopened: Vec<(String, String)>,
}

/// The scan dispatch as a run uses it: a job holds the gate open while it uses credentials, and a
/// change of a credential closes it while it writes.
///
/// A job holds the gate from the moment it opens the credentials of its scope until its dispatch
/// returns. The keyring closes the gate before it writes a replacement or a deletion, holds it
/// across the commit, and has the gate discard before it opens again
/// (SEC-credentials-sealed-in-sqlite §13). So no job opens credentials or dispatches between the
/// commit and the discard: a job either ends before the change commits, or opens the changed
/// credentials on a client opened after the discard.
pub struct Gate {
    dispatch: Arc<dyn ScanDispatch>,
    held: RwLock<()>,
}

/// The gate closed: no job opens credentials or dispatches while it lives.
pub(crate) struct Closed<'a> {
    dispatch: &'a dyn ScanDispatch,
    _all: RwLockWriteGuard<'a, ()>,
}

impl Closed<'_> {
    /// Has the scan dispatch drop every credential and key it keeps.
    pub(crate) fn discard(&self) {
        self.dispatch.discard();
    }
}

impl Gate {
    /// The gate before the scan dispatch.
    #[must_use]
    pub fn new(dispatch: Arc<dyn ScanDispatch>) -> Self {
        Self {
            dispatch,
            held: RwLock::new(()),
        }
    }

    /// Not taken twice by one thread: a thread that reads the lock twice deadlocks once a change
    /// waits to close it.
    fn hold(&self) -> RwLockReadGuard<'_, ()> {
        self.held.read().unwrap_or_else(PoisonError::into_inner)
    }

    /// Closes the gate once the jobs that hold it end. The caller must hold no lock a job takes
    /// while it holds the gate, such as one of the store: the job would wait for it, and the
    /// caller for the job.
    pub(crate) fn close(&self) -> Closed<'_> {
        Closed {
            dispatch: &*self.dispatch,
            _all: self.held.write().unwrap_or_else(PoisonError::into_inner),
        }
    }
}

/// What the runner keeps of one run.
struct State {
    scope: Scope,
    start: Vec<AddressRange>,
    dispatched: Vec<Job>,
    reports: Vec<Observation>,
    done: BTreeSet<String>,
    open: BTreeSet<String>,
    failed: Vec<TargetFailure>,
    unopened: BTreeSet<(String, String)>,
    completed: bool,
}

impl State {
    fn status(&self, id: &str) -> RunStatus {
        RunStatus {
            id: id.to_owned(),
            scope: self.scope.name.to_string(),
            completed: self.completed,
            done: self.done.iter().cloned().collect(),
            open: self.open.iter().cloned().collect(),
            failed: self.failed.clone(),
            unopened: self.unopened.iter().cloned().collect(),
        }
    }
}

/// The steps of the runs of the server. It keeps each run in memory, while the server runs.
pub struct Runner {
    repository: Arc<dyn Repository>,
    intake: Arc<dyn RunIntake>,
    keyring: Arc<Keyring>,
    gate: Arc<Gate>,
    planner: Box<dyn Planner>,
    runs: Mutex<BTreeMap<String, State>>,
}

impl Runner {
    /// A runner that reads the scopes from the repository, hands the observations to the intake,
    /// opens the credentials through the keyring, and dispatches through the gate.
    #[must_use]
    pub fn new(
        repository: Arc<dyn Repository>,
        intake: Arc<dyn RunIntake>,
        keyring: Arc<Keyring>,
        gate: Arc<Gate>,
        planner: Box<dyn Planner>,
    ) -> Self {
        Self {
            repository,
            intake,
            keyring,
            gate,
            planner,
            runs: Mutex::new(BTreeMap::new()),
        }
    }

    fn runs(&self) -> MutexGuard<'_, BTreeMap<String, State>> {
        self.runs.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Begins the run of the identifier over the scope, from the start ranges or the scope's
    /// allowed ranges.
    ///
    /// # Errors
    ///
    /// As [`Runs::start`].
    pub fn begin(
        &self,
        id: &str,
        scope: &str,
        start: Option<Vec<AddressRange>>,
    ) -> Result<RunStatus, RunError> {
        let mut found = self
            .repository
            .scopes()
            .map_err(RunError::Store)?
            .into_iter()
            .find(|defined| defined.name == scope)
            .ok_or_else(|| RunError::UnknownScope(scope.to_owned()))?;
        let start = start.unwrap_or_else(|| found.ranges.clone());
        let size = size(&start);
        if size > SCOPE_LIMIT {
            return Err(RunError::TooLarge {
                size,
                limit: SCOPE_LIMIT,
            });
        }
        // A start range lies within where adding it to the allowed ranges adds no address. The local
        // `size` shadows the function, hence its path.
        let allowed = crate::core::size(&found.ranges);
        let mut with = found.ranges.clone();
        for range in &start {
            with.push(*range);
            if crate::core::size(&with) != allowed {
                return Err(RunError::Outside {
                    range: *range,
                    scope: scope.to_owned(),
                });
            }
            with.pop();
        }
        found.hop_limit = found.hop_limit.min(HOP_LIMIT_BOUND);
        let state = State {
            scope: found,
            start,
            dispatched: Vec::new(),
            reports: Vec::new(),
            done: BTreeSet::new(),
            open: BTreeSet::new(),
            failed: Vec::new(),
            unopened: BTreeSet::new(),
            completed: false,
        };
        let status = state.status(id);
        self.runs().insert(id.to_owned(), state);
        Ok(status)
    }

    /// The jobs of the run to dispatch next, each marked open; none where the run is done.
    ///
    /// The caller calls it once every job of the wave before has returned. It first derives the
    /// scope of the run where it is marked, and the derivation commits before it plans, so the call
    /// that yields no job derives the last wave (API-derive-per-wave §17). A derivation that fails
    /// stands in the run's status as a failure of the server, and the run goes on; its scope stays
    /// marked for the next wave (§18). The runs stay unlocked while it derives, so their status
    /// answers meanwhile.
    #[must_use]
    pub fn next(&self, id: &str) -> Vec<Job> {
        let Some(scope) = self
            .runs()
            .get(id)
            .map(|state| state.scope.name.to_string())
        else {
            return Vec::new();
        };
        let derived = self.intake.derive_marked(&scope);
        let mut runs = self.runs();
        let Some(state) = runs.get_mut(id) else {
            return Vec::new();
        };
        if let Err(error) = derived {
            state.failed.push(TargetFailure {
                target: scope.clone(),
                step: "derive".to_owned(),
                reason: format!("the scope {scope} was not derived: {error}"),
                fault: Fault::Server,
            });
        }
        let jobs = self.planner.targets(&PlanInput {
            run: id,
            scope: &state.scope,
            start: &state.start,
            observations: &state.reports,
            dispatched: &state.dispatched,
        });
        for job in &jobs {
            state.open.insert(job.target.clone());
        }
        state.dispatched.extend(jobs.iter().cloned());
        jobs
    }

    /// Runs one job: opens the credentials of its scope, has the scan dispatch query its target,
    /// and hands what it observed to the intake.
    pub fn run_job(&self, job: &Job) {
        let outcome = self.query(job).and_then(|batch| self.take_in(job, batch));
        let mut runs = self.runs();
        let Some(state) = runs.get_mut(&job.run) else {
            return;
        };
        state.open.remove(&job.target);
        match outcome {
            Ok((failures, reports)) => {
                state.reports.extend(reports);
                if failures.is_empty() {
                    state.done.insert(job.target.clone());
                } else {
                    state.failed.extend(failures);
                }
            }
            Err(failure) => state.failed.push(failure),
        }
    }

    /// Opens the credentials of the job's scope and dispatches it, holding the gate throughout.
    fn query(&self, job: &Job) -> Result<Batch, TargetFailure> {
        let server = |reason: String| TargetFailure {
            target: job.target.clone(),
            step: String::new(),
            reason,
            fault: Fault::Server,
        };
        let _held = self.gate.hold();
        let found = self
            .keyring
            .for_scope(&job.scope)
            .map_err(|error| server(format!("the credentials did not load: {error}")))?;
        if let Some(state) = self.runs().get_mut(&job.run) {
            state.unopened.extend(found.unopened.iter().cloned());
        }
        Ok(self.gate.dispatch.dispatch(job, &found.credentials))
    }

    /// Hands the batch to the intake, unless a failure of it is the server's; returns the failures
    /// of the target and the neighbours it reported.
    fn take_in(
        &self,
        job: &Job,
        batch: Batch,
    ) -> Result<(Vec<TargetFailure>, Vec<Observation>), TargetFailure> {
        let failures = self.planner.failures(&batch);
        if let Some(fault) = failures.iter().find(|f| f.fault == Fault::Server) {
            return Err(fault.clone());
        }
        let reports = batch
            .observations
            .iter()
            .filter(|o| o.is(kinds::NEIGHBOR))
            .cloned()
            .collect();
        self.intake.take_in(batch).map_err(|error| {
            let reason = format!("the observations were not stored: {error}");
            TargetFailure {
                target: job.target.clone(),
                step: String::new(),
                reason,
                fault: Fault::Server,
            }
        })?;
        Ok((failures, reports))
    }

    /// Marks the run completed, and drops what it planned from: its status alone stays. The caller
    /// calls it once [`next`](Self::next) yielded no job, so after the derivation of the last wave
    /// returned (API-derive-per-wave §18).
    pub fn finish(&self, id: &str) {
        if let Some(state) = self.runs().get_mut(id) {
            state.completed = true;
            state.start = Vec::new();
            state.dispatched = Vec::new();
            state.reports = Vec::new();
        }
    }

    /// The status of the run, or `None` where no run has the identifier.
    #[must_use]
    pub fn status(&self, id: &str) -> Option<RunStatus> {
        self.runs().get(id).map(|state| state.status(id))
    }
}
