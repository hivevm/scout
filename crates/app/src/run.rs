//! The driver of the runs: it begins a run through the core's runner and works its jobs in
//! threads of its own, wave by wave, until the planner yields no job more
//! (ARC-synchronous-core §4, §5).

use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use core_app::{RunError, RunStatus, Runner, Runs};
use core_model::{AddressRange, Job};

/// How many jobs of a run are in flight at once. The collector keeps its rates on top.
const WORKERS: usize = 32;

/// The runs of the server, each driven in a thread of its own.
pub(crate) struct Driver {
    runner: Arc<Runner>,
    sequence: AtomicU64,
}

impl Driver {
    pub(crate) fn new(runner: Runner) -> Self {
        Self {
            runner: Arc::new(runner),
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
        std::thread::spawn(move || drive(&runner, &id));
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

/// The runs of a server without a collector: it starts none, so it knows of none.
pub(crate) struct NoCollector;

impl Runs for NoCollector {
    fn start(&self, _: &str, _: Option<Vec<AddressRange>>) -> Result<RunStatus, RunError> {
        Err(RunError::NoCollector)
    }

    fn status(&self, _: &str) -> Option<RunStatus> {
        None
    }
}
