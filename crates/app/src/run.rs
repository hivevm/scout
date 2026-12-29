//! The driver of the runs: it begins a run through the core's runner and works its jobs in
//! threads of its own, wave by wave, until the planner yields no job more
//! (ARC-synchronous-core §4, §5). Once each time a run completes, it prunes the database by
//! the prune of the parts, in the run's thread after its status reads completed, and once that
//! prune committed, derives each marked scope, so that a scope in which the prune ended a subject
//! lists its results without it (API-subject-data-ends-after-absence §35). Once both completed,
//! it logs how long each took, for the load test of Q-5.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use core_app::{Core, RunError, RunStatus, Runner, Runs, StoreError};
use core_model::{AddressRange, Job};

/// How many jobs of a run are in flight at once. The collector keeps its rates on top.
const WORKERS: usize = 32;

/// What prunes the database after a run, and returns how many rows it removed.
pub(crate) type Pruner = Box<dyn Fn() -> Result<usize, StoreError> + Send + Sync>;

/// The runs of the server, each driven in a thread of its own.
pub(crate) struct Driver {
    runner: Arc<Runner>,
    after: Arc<After>,
    sequence: AtomicU64,
}

/// What the driver does once a run completed: it prunes, then derives each marked scope, and logs
/// a prune or a derivation that failed, by [`prune_then_derive`], and how long both took.
struct After {
    prune: Pruner,
    core: Arc<Core>,
    log: Arc<crate::Log>,
    timer: Arc<crate::Timer>,
}

/// How long a prune took, and the derivation after it.
pub(crate) struct Took {
    prune: Duration,
    derivation: Duration,
}

impl Driver {
    pub(crate) fn new(
        runner: Runner,
        prune: Pruner,
        core: Arc<Core>,
        log: Arc<crate::Log>,
        timer: Arc<crate::Timer>,
    ) -> Self {
        Self {
            runner: Arc::new(runner),
            after: Arc::new(After {
                prune,
                core,
                log,
                timer,
            }),
            sequence: AtomicU64::new(0),
        }
    }

    /// A new identifier of a run: the time the server started it, in milliseconds, and a count,
    /// so that a run of a later start of the server has another.
    fn id(&self) -> String {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_millis());
        let n = self.sequence.fetch_add(1, Ordering::Relaxed);
        format!("run-{now}-{n}")
    }
}

impl Runs for Driver {
    fn start(&self, scope: &str, start: Option<Vec<AddressRange>>) -> Result<RunStatus, RunError> {
        let id = self.id();
        let status = self.runner.begin(&id, scope, start)?;
        let runner = self.runner.clone();
        let after = self.after.clone();
        std::thread::spawn(move || {
            drive(&runner, &id);
            after.run(&id);
        });
        Ok(status)
    }

    fn status(&self, id: &str) -> Option<RunStatus> {
        self.runner.status(id)
    }
}

/// Works the jobs of the run, a wave at a time, until the planner yields none.
fn drive(runner: &Runner, id: &str) {
    loop {
        let jobs = runner.next(id);
        if jobs.is_empty() {
            break;
        }
        let queue = Mutex::new(VecDeque::from(jobs));
        let take = || -> Option<Job> {
            queue
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .pop_front()
        };
        std::thread::scope(|scope| {
            for _ in 0..WORKERS {
                scope.spawn(|| {
                    while let Some(job) = take() {
                        runner.run_job(&job);
                    }
                });
            }
        });
    }
    runner.finish(id);
}

impl After {
    /// Prunes once the run of the identifier completed, and once the prune committed, derives each
    /// marked scope, by [`prune_then_derive`], with the run in each line it logs. Neither a prune
    /// nor a derivation that failed fails anything of the run. Once the prune committed and the
    /// derivation after it returned, it logs one line with how long each took by the timer, in
    /// milliseconds to the microsecond, which `scripts/load-test.sh` reads.
    fn run(&self, id: &str) {
        let after = format!(" after the run {id}");
        // A prune that failed is logged there already; the run has nothing more to do with it.
        if let Ok((_, took)) =
            prune_then_derive(&*self.prune, &self.core, &*self.log, &after, &*self.timer)
        {
            (self.log)(&format!(
                "the prune{after} took {} ms, the derivation after it {} ms",
                millis(took.prune),
                millis(took.derivation)
            ));
        }
    }
}

/// The duration in milliseconds to the microsecond, as `1.250`.
fn millis(duration: Duration) -> String {
    format!(
        "{}.{:03}",
        duration.as_millis(),
        duration.subsec_micros() % 1000
    )
}

/// The one way `app` prunes, for the driver and for [`crate::App::prune`]: it prunes, and once the
/// prune committed, derives each marked scope, also after one that fails
/// (API-subject-data-ends-after-absence §35). It logs a prune that failed once, by `after` and the
/// error of the store, and derives nothing then; it logs each derivation that failed once, by its
/// scope, `after`, and the error, and that scope stays marked. It returns what the prune returned,
/// and how long the prune and the derivation took by the timer.
pub(crate) fn prune_then_derive(
    prune: &dyn Fn() -> Result<usize, StoreError>,
    core: &Core,
    log: &crate::Log,
    after: &str,
    timer: &crate::Timer,
) -> Result<(usize, Took), StoreError> {
    let started = timer();
    let pruned = prune().inspect_err(|error| log(&format!("the prune{after} failed: {error}")))?;
    let committed = timer();
    match core.derive_every_marked() {
        Ok(failures) => {
            for (scope, error) in failures {
                log(&format!(
                    "the derivation of the scope {scope} after the prune{after} failed: {error}"
                ));
            }
        }
        Err(error) => log(&format!(
            "the derivation after the prune{after} failed: {error}"
        )),
    }
    let derived = timer();
    let took = Took {
        prune: committed.saturating_duration_since(started),
        derivation: derived.saturating_duration_since(committed),
    };
    Ok((pruned, took))
}
