//! The collector: runs the jobs of a run through the reader of one protocol, keeps a rate per
//! collector and per target, and stamps what the reader observed into observations.
//!
//! It speaks to the core through jobs and observations alone, behind the scan dispatch port. In
//! this spec it runs in the server's process.

use std::collections::HashMap;
use std::net::IpAddr;
use std::num::NonZeroU32;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use core_app::ScanDispatch;
use core_model::schema::collect::failure::v1::Failure;
use core_model::{Batch, Credential, Identifier, Job, Kind, Observation, Source, kinds};

/// The reader of one protocol: it queries one target and returns what it observed.
pub trait Reader: Send + Sync {
    /// The name of the adapter, which the source of each observation names.
    fn adapter(&self) -> &str;

    /// Queries the target with the credentials of its scope, and returns its observations with
    /// their subject, kind, completeness, and payload. It waits for `pace` before each request it
    /// sends. It must not store, log, or return a credential.
    fn read(&self, target: IpAddr, credentials: &[Credential], pace: &Pace<'_>)
    -> Vec<Observation>;
}

/// The most requests per second the collector sends, in all and to one target; `None` sends
/// without limit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rates {
    /// The most requests per second to all targets together.
    pub per_collector: Option<NonZeroU32>,
    /// The most requests per second to one target.
    pub per_target: Option<NonZeroU32>,
}

/// The collector of one protocol, behind the scan dispatch port.
pub struct Collector<R> {
    name: String,
    reader: R,
    pacer: Pacer,
    sequence: AtomicU64,
}

impl<R: Reader> Collector<R> {
    /// A collector of the given name, which runs its jobs through the reader at the rates.
    pub fn new(name: impl Into<String>, reader: R, rates: Rates) -> Self {
        Self {
            name: name.into(),
            reader,
            pacer: Pacer::new(rates),
            sequence: AtomicU64::new(0),
        }
    }

    /// The reader the collector runs its jobs through.
    pub fn reader(&self) -> &R {
        &self.reader
    }

    fn stamp(&self, job: &Job, mut observation: Observation, now_ms: i64) -> Observation {
        let n = self.sequence.fetch_add(1, Ordering::Relaxed);
        observation.id = format!("{}/{}/{}/{n}", self.name, job.run, job.target);
        observation.source = Some(Source {
            collector: self.name.clone(),
            adapter: self.reader.adapter().to_owned(),
            run: job.run.clone(),
        });
        observation.observed_at_ms = now_ms;
        observation.scope.clone_from(&job.scope);
        observation
    }
}

impl<R: Reader> ScanDispatch for Collector<R> {
    fn dispatch(&self, job: &Job, credentials: &[Credential]) -> Batch {
        let observations = match job.target.parse::<IpAddr>() {
            Ok(target) => {
                let pace = Pace {
                    pacer: &self.pacer,
                    target,
                };
                self.reader.read(target, credentials, &pace)
            }
            Err(_) => vec![unreadable_target(&job.target)],
        };
        let now_ms = now_ms();
        Batch {
            observations: observations
                .into_iter()
                .map(|o| self.stamp(job, o, now_ms))
                .collect(),
        }
    }
}

/// A target that is no address: the job's failure, without a query.
fn unreadable_target(target: &str) -> Observation {
    let failure = Failure {
        target: target.to_owned(),
        step: "target".into(),
        reason: "the target is no address".into(),
    };
    Observation {
        subject: vec![Identifier::of(kinds::identifier::ADDRESS, target)],
        kind: Some(Kind::of(kinds::FAILURE.0, kinds::FAILURE.1)),
        payload: prost::Message::encode_to_vec(&failure),
        ..Observation::default()
    }
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

/// The pace of the requests to one target of a job.
pub struct Pace<'a> {
    pacer: &'a Pacer,
    target: IpAddr,
}

impl Pace<'_> {
    /// Blocks until one more request to the target keeps both rates, and counts it as sent.
    pub fn wait(&self) {
        self.pacer.wait(self.target);
    }
}

/// How many targets the pacer remembers before it forgets those whose last request lies a whole
/// interval back.
const REMEMBERED: usize = 4096;

/// One second and the margin of 2% by which the pacer stays below each rate.
const MARGIN: Duration = Duration::from_millis(1020);

/// The time of the last request, in all and per target. A request goes once a whole interval of
/// each rate has passed since the last one it counts against. The interval is 2% longer than the
/// rate asks, so that the jitter of the network does not push a device that receives them over
/// the rate: no window of one second holds more requests than the rate, at the collector or at
/// the device.
struct Pacer {
    all: Option<Duration>,
    each: Option<Duration>,
    last: Mutex<Last>,
}

#[derive(Default)]
struct Last {
    all: Option<Instant>,
    each: HashMap<IpAddr, Instant>,
}

impl Pacer {
    fn new(rates: Rates) -> Self {
        let interval = |rate: Option<NonZeroU32>| rate.map(|n| MARGIN / n.get());
        Self {
            all: interval(rates.per_collector),
            each: interval(rates.per_target),
            last: Mutex::default(),
        }
    }

    fn wait(&self, target: IpAddr) {
        loop {
            let mut last = self
                .last
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let now = Instant::now();
            let due = [
                next(last.all, self.all),
                next(last.each.get(&target).copied(), self.each),
            ]
            .into_iter()
            .flatten()
            .max();
            match due {
                Some(due) if due > now => {
                    drop(last);
                    std::thread::sleep(due - now);
                }
                _ => {
                    last.all = Some(now);
                    if let Some(each) = self.each {
                        if last.each.len() >= REMEMBERED {
                            last.each.retain(|_, at| now.duration_since(*at) < each);
                        }
                        last.each.insert(target, now);
                    }
                    return;
                }
            }
        }
    }
}

fn next(last: Option<Instant>, interval: Option<Duration>) -> Option<Instant> {
    Some(last? + interval?)
}
