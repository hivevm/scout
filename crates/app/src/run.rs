//! The driver of the runs: it begins a run through the core's runner and works its jobs in
//! threads of its own, wave by wave, until the planner yields no job more
//! (ARC-synchronous-core §4, §5). Once each time a run completes, it prunes the changes older
//! than the retention, in the run's thread after its status reads completed.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use core_app::{RunError, RunStatus, Runner, Runs, StoreError};
use core_model::{AddressRange, Job};

/// How many jobs of a run are in flight at once. The collector keeps its rates on top.
const WORKERS: usize = 32;

/// What prunes the database after a run, and returns how many changes it removed.
pub(crate) type Pruner = Box<dyn Fn() -> Result<usize, StoreError> + Send + Sync>;

/// The runs of the server, each driven in a thread of its own.
pub(crate) struct Driver {
    runner: Arc<Runner>,
    after: Arc<After>,
    sequence: AtomicU64,
}

/// What the driver does once a run completed: it prunes, and logs a prune that failed.
struct After {
    prune: Pruner,
    log: Arc<crate::Log>,
}

impl Driver {
    pub(crate) fn new(runner: Runner, prune: Pruner, log: Arc<crate::Log>) -> Self {
        Self {
            runner: Arc::new(runner),
            after: Arc::new(After { prune, log }),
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
    /// Prunes once the run of the identifier completed. A prune that failed is logged once, by the
    /// run and the error of the store, which names no value of an observation, and fails nothing of
    /// the run.
    fn run(&self, id: &str) {
        if let Err(error) = (self.prune)() {
            (self.log)(&format!("the prune after the run {id} failed: {error}"));
        }
    }
}
