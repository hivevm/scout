//! The collector: runs the jobs of a run through the reader of one protocol, keeps a rate per
//! collector and per target, and stamps what the reader observed into observations.
//!
//! It speaks to the core through jobs and observations, and takes the credentials of a job beside
//! it as a parameter that has no serialized form (ARC-collector-between-core-and-protocols §5).
//! It sits behind the scan dispatch port; in this spec it runs in the server's process.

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
    /// sends. It must not write the credentials anywhere, log them, or return them, nor name one
    /// in an observation. It may keep them and the keys derived from them in memory, for later
    /// queries of the same target, until [`discard`](Self::discard) is called.
    ///
    /// Each failure it returns is a `collect.failure/1` with `answered` set where the target
    /// answered the query, the same on every failure of the query. The collector sets their
    /// subject to the asked address and sends the empty list where it returns no failure
    /// (API-failures-are-complete-lists §4).
    fn read(&self, target: IpAddr, credentials: &[Credential], pace: &Pace<'_>)
    -> Vec<Observation>;

    /// Drops every credential and every key derived from one that it keeps, so that the next
    /// read opens anew and derives its keys again (SEC-credentials-sealed-in-sqlite §13).
    fn discard(&self);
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
    started: u64,
    sequence: AtomicU64,
}

impl<R: Reader> Collector<R> {
    /// A collector of the given name, which runs its jobs through the reader at the rates.
    pub fn new(name: impl Into<String>, reader: R, rates: Rates) -> Self {
        Self {
            name: name.into(),
            reader,
            pacer: Pacer::new(rates),
            started: started(),
            sequence: AtomicU64::new(0),
        }
    }

    fn stamp(&self, job: &Job, mut observation: Observation, now_ms: i64) -> Observation {
        let n = self.sequence.fetch_add(1, Ordering::Relaxed);
        observation.id = format!(
            "{}/{}/{}/{}-{n}",
            self.name, job.run, job.target, self.started
        );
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
    fn discard(&self) {
        self.reader.discard();
    }

    fn dispatch(&self, job: &Job, credentials: &[Credential]) -> Batch {
        let (address, mut observations) = match job.target.parse::<IpAddr>() {
            Ok(target) => {
                let pace = Pace {
                    pacer: &self.pacer,
                    target,
                };
                let read = self.reader.read(target, credentials, &pace);
                (target.to_string(), read)
            }
            Err(_) => {
                let failure = Failure {
                    target: job.target.clone(),
                    step: "target".into(),
                    reason: "the target is no address".into(),
                    answered: false,
                };
                (job.target.clone(), vec![failed(failure)])
            }
        };
        close_failures(&address, &mut observations);
        let now_ms = now_ms();
        Batch {
            observations: observations
                .into_iter()
                .map(|o| self.stamp(job, o, now_ms))
                .collect(),
        }
    }
}

/// Makes the failures of one query its complete list under the asked address
/// (API-failures-are-complete-lists §2, §4): each failure names the address alone as its subject,
/// and a query without a failure sends the empty list, of a target that answered. It reads the
/// kind of each observation, never its payload, which only a domain module decodes
/// (ARC-protobuf-schemas §5).
fn close_failures(address: &str, observations: &mut Vec<Observation>) {
    if !observations.iter().any(is_failure) {
        let empty = Failure {
            target: address.to_owned(),
            answered: true,
            ..Failure::default()
        };
        observations.push(failed(empty));
    }
    let subject = vec![Identifier::of(kinds::identifier::ADDRESS, address)];
    for observation in observations.iter_mut().filter(|o| is_failure(o)) {
        observation.subject.clone_from(&subject);
    }
}

fn is_failure(observation: &Observation) -> bool {
    observation
        .kind
        .as_ref()
        .is_some_and(|k| (k.name.as_str(), k.version) == kinds::FAILURE)
}

/// One entry of a failure list, before the collector sets its subject.
fn failed(failure: Failure) -> Observation {
    Observation {
        kind: Some(Kind::of(kinds::FAILURE.0, kinds::FAILURE.1)),
        complete: true,
        payload: prost::Message::encode_to_vec(&failure),
        ..Observation::default()
    }
}

/// When the collector started, in nanoseconds since the epoch, and later than any other collector
/// of the process started, so that the ids of a collector started again in the same run differ.
fn started() -> u64 {
    static LAST: AtomicU64 = AtomicU64::new(0);
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_nanos()).unwrap_or(u64::MAX));
    let after = |last: u64| now.max(last.saturating_add(1));
    LAST.try_update(Ordering::Relaxed, Ordering::Relaxed, |last| {
        Some(after(last))
    })
    .map_or(now, after)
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
    /// Blocks until one more request to the target keeps both rates, and counts it as sent. The
    /// reader holds the slot it returns until the request has returned: the request to the
    /// target is counted as sent no earlier than then, since the reader's library may send it
    /// later than the pace allowed it.
    pub fn wait(&self) -> Slot<'_> {
        self.pacer.wait(self.target, 1);
        Slot {
            pace: self,
            slots: 1,
        }
    }

    /// Blocks until a request that the reader's library sends together with a request of its
    /// own, back to back, keeps both rates, and counts the two as sent. The pair takes two slots:
    /// it waits two intervals after the last request, and the next request waits two intervals
    /// after it, so that the slot of the library's request stays free on both sides. The reader
    /// holds the slot it returns as for `wait`.
    ///
    /// At a rate of one per second the pair is itself two requests in one second; the rate per
    /// target holds for such a request from two per second on. A device whose agent restarted
    /// since its last answer gets one request more than the rate, once: the library repeats a
    /// request that the device reports as outside its time window, and the adapter cannot see
    /// that coming.
    pub fn wait_pair(&self) -> Slot<'_> {
        self.pacer.wait(self.target, 2);
        Slot {
            pace: self,
            slots: 2,
        }
    }
}

/// The slot of a request to one target, held until the request returned; when it is dropped,
/// the next request to the target waits its interval from then.
#[must_use = "a slot counts its request from when it is dropped"]
pub struct Slot<'a> {
    pace: &'a Pace<'a>,
    slots: u32,
}

impl Drop for Slot<'_> {
    fn drop(&mut self) {
        self.pace.pacer.returned(self.pace.target, self.slots);
    }
}

/// How many targets the pacer remembers before it forgets those whose last request lies two whole
/// intervals back, the most a pair waits after it.
const REMEMBERED: usize = 4096;

/// One second and the margin of 2% by which the pacer stays below each rate.
const MARGIN: Duration = Duration::from_millis(1020);

/// The time of the last request, in all and per target. A request goes once a whole interval of
/// each rate has passed since the last one it counts against. The interval is 2% longer than the
/// rate asks, so that the jitter of the network does not push a device that receives them over
/// the rate: no window of one second holds more requests than the rate at the collector, but for
/// a pair at a rate of one and the repeat after a restart below, and none at a device whose path
/// delays two requests by less than 20 ms against each other.
///
/// At a rate of one per second the pair is itself two requests in one second; the rate per target
/// holds for such a request from two per second on. A device whose agent restarted since its last
/// answer gets one request more than the rate, once, and so does the collector: the library
/// repeats a request that the device reports as outside its time window, and the adapter cannot
/// see that coming.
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

    /// Waits for a request of `slots` slots: `slots` intervals after the last request, which is
    /// then counted `slots - 1` intervals later than now.
    fn wait(&self, target: IpAddr, slots: u32) {
        let after = |interval: Option<Duration>| interval.map(|i| i * slots);
        loop {
            let mut last = self
                .last
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let now = Instant::now();
            let due = [
                next(last.all, after(self.all)),
                next(last.each.get(&target).copied(), after(self.each)),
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
                    let later = |interval: Option<Duration>| {
                        now + interval.map_or(Duration::ZERO, |i| i * (slots - 1))
                    };
                    last.all = Some(later(self.all));
                    if let Some(each) = self.each {
                        if last.each.len() >= REMEMBERED {
                            last.each
                                .retain(|_, at| now.saturating_duration_since(*at) < each * 2);
                        }
                        last.each.insert(target, later(self.each));
                    }
                    return;
                }
            }
        }
    }

    /// Counts the request to the target that returned now as sent no earlier than now, so that
    /// a library that sent it late does not bring the next request closer to it than the
    /// interval.
    fn returned(&self, target: IpAddr, slots: u32) {
        let Some(each) = self.each else { return };
        let mut last = self
            .last
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let at = Instant::now() + each * (slots - 1);
        let counted = last.each.entry(target).or_insert(at);
        *counted = (*counted).max(at);
    }
}

fn next(last: Option<Instant>, interval: Option<Duration>) -> Option<Instant> {
    Some(last? + interval?)
}
