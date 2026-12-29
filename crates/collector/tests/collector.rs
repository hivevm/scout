//! The collector at the scan dispatch port, with a reader of its own in place of a protocol.

use std::net::IpAddr;
use std::num::NonZeroU32;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use collector::{Collector, Pace, Rates, Reader};
use core_app::ScanDispatch;
use core_model::schema::collect::failure::v1::Failure;
use core_model::{Credential, Identifier, Job, Kind, Observation, Secret};
use prost::Message;

/// A reader that sends `requests` requests to each target and observes one fact.
struct Counting {
    requests: usize,
    sent: Sent,
}

/// The requests a reader sent: to which target, and when.
type Sent = Arc<Mutex<Vec<(IpAddr, Instant)>>>;

/// A reader that sends `requests` requests to each target, and what it sent.
fn counting(requests: usize) -> (Counting, Sent) {
    let sent = Sent::default();
    let reader = Counting {
        requests,
        sent: Arc::clone(&sent),
    };
    (reader, sent)
}

impl Reader for Counting {
    fn adapter(&self) -> &str {
        "counting"
    }

    fn read(&self, target: IpAddr, _: &[Credential], pace: &Pace<'_>) -> Vec<Observation> {
        for _ in 0..self.requests {
            let _slot = pace.wait();
            self.sent.lock().unwrap().push((target, Instant::now()));
        }
        vec![Observation {
            subject: vec![Identifier::of("address", &target.to_string())],
            kind: Some(Kind::of("discovery.reachable", 1)),
            complete: true,
            ..Observation::default()
        }]
    }

    /// It keeps no credential.
    fn discard(&self) {}
}

fn job(target: &str) -> Job {
    Job {
        run: "run-1".into(),
        scope: "lab".into(),
        target: target.into(),
        hop: 0,
    }
}

fn rate(n: u32) -> Option<NonZeroU32> {
    NonZeroU32::new(n)
}

/// The most of the times that lie in any window of one second.
fn most_per_second(times: &[Instant]) -> usize {
    times
        .iter()
        .map(|start| {
            times
                .iter()
                .filter(|t| **t >= *start && t.duration_since(*start) < Duration::from_secs(1))
                .count()
        })
        .max()
        .unwrap_or(0)
}

// Verifies: Q-2 ARC-collector-between-core-and-protocols
#[test]
fn the_collector_keeps_its_rate_over_all_targets() {
    let (reader, sent) = counting(8);
    let collector = Collector::new(
        "c1",
        reader,
        Rates {
            per_collector: rate(10),
            per_target: None,
        },
    );
    std::thread::scope(|s| {
        for target in ["192.0.2.1", "192.0.2.2"] {
            let collector = &collector;
            s.spawn(move || collector.dispatch(&job(target), &[]));
        }
    });
    let sent: Vec<Instant> = sent
        .lock()
        .unwrap()
        .clone()
        .into_iter()
        .map(|(_, t)| t)
        .collect();
    assert_eq!(sent.len(), 16);
    assert!(most_per_second(&sent) <= 10, "{}", most_per_second(&sent));
}

// Verifies: Q-2 ARC-collector-between-core-and-protocols
#[test]
fn the_rate_per_target_holds_each_target_apart() {
    let (reader, sent) = counting(6);
    let collector = Collector::new(
        "c1",
        reader,
        Rates {
            per_collector: None,
            per_target: rate(5),
        },
    );
    std::thread::scope(|s| {
        for target in ["192.0.2.1", "192.0.2.2"] {
            let collector = &collector;
            s.spawn(move || collector.dispatch(&job(target), &[]));
        }
    });
    let sent = sent.lock().unwrap().clone();
    for target in ["192.0.2.1", "192.0.2.2"] {
        let target: IpAddr = target.parse().unwrap();
        let times: Vec<Instant> = sent
            .iter()
            .filter(|(t, _)| *t == target)
            .map(|(_, at)| *at)
            .collect();
        assert!(
            most_per_second(&times) <= 5,
            "{target}: {}",
            most_per_second(&times)
        );
    }
    // The rate of one target does not hold the other back: some second holds more requests to
    // both than the rate of one.
    let all: Vec<Instant> = sent.iter().map(|(_, at)| *at).collect();
    assert!(most_per_second(&all) > 5, "{}", most_per_second(&all));
}

// Verifies: ARC-collector-between-core-and-protocols
#[test]
fn each_observation_names_its_source_run_and_scope_and_an_id_of_its_own() {
    let (reader, _) = counting(0);
    let collector = Collector::new("c1", reader, Rates::default());
    let first = collector.dispatch(
        &job("192.0.2.1"),
        &[Credential::Community(Secret::new("x"))],
    );
    let second = collector.dispatch(&job("192.0.2.1"), &[]);
    let observations: Vec<_> = first
        .observations
        .iter()
        .chain(&second.observations)
        .collect();
    // Each query sends its fact and its empty failure list.
    assert_eq!(observations.len(), 4);
    for o in &observations {
        let source = o.source.as_ref().unwrap();
        assert_eq!(
            (source.collector.as_str(), source.adapter.as_str()),
            ("c1", "counting")
        );
        assert_eq!(source.run, "run-1");
        assert_eq!(o.scope, "lab");
        assert!(o.observed_at_ms > 0);
    }
    let ids: std::collections::BTreeSet<_> = observations.iter().map(|o| &o.id).collect();
    assert_eq!(ids.len(), observations.len());
}

#[test]
fn a_target_that_is_no_address_is_a_failure_without_a_query() {
    let (reader, sent) = counting(1);
    let collector = Collector::new("c1", reader, Rates::default());
    let batch = collector.dispatch(&job("not-an-address"), &[]);
    let [failure] = batch.observations.as_slice() else {
        panic!("{batch:?}");
    };
    assert_eq!(failure.kind, Some(Kind::of("collect.failure", 1)));
    assert!(
        failure.complete,
        "a failure is one fact, complete as the adapter's are"
    );
    let payload = Failure::decode(failure.payload.as_slice()).unwrap();
    assert_eq!(payload.target, "not-an-address");
    assert_eq!(payload.step, "target");
    assert!(sent.lock().unwrap().is_empty());
}

/// A reader that sends one request, which returns late, then a pair, then one request.
struct Paired {
    sent: std::sync::Arc<Mutex<Vec<Instant>>>,
}

impl Reader for Paired {
    fn adapter(&self) -> &str {
        "paired"
    }

    fn read(&self, _: IpAddr, _: &[Credential], pace: &Pace<'_>) -> Vec<Observation> {
        let sent = || self.sent.lock().unwrap().push(Instant::now());
        {
            let _slot = pace.wait();
            sent();
            std::thread::sleep(Duration::from_millis(150));
        }
        {
            let _slot = pace.wait_pair();
            sent();
        }
        let _slot = pace.wait();
        sent();
        Vec::new()
    }

    /// It keeps no credential.
    fn discard(&self) {}
}

// Verifies: Q-2
#[test]
fn a_pair_keeps_a_free_slot_on_both_sides_and_a_slot_counts_from_its_return() {
    let sent = std::sync::Arc::default();
    let collector = Collector::new(
        "c1",
        Paired {
            sent: std::sync::Arc::clone(&sent),
        },
        Rates {
            per_collector: None,
            per_target: rate(10),
        },
    );
    collector.dispatch(&job("192.0.2.1"), &[]);
    let [single, pair, after] = sent.lock().unwrap().clone().try_into().unwrap();
    // An interval at ten per second is 102 ms.
    let (returned, two) = (Duration::from_millis(150), Duration::from_millis(204));
    assert!(pair - single >= returned + two, "{:?}", pair - single);
    assert!(after - pair >= two, "{:?}", after - pair);
}

#[test]
fn a_collector_started_again_in_the_same_run_repeats_no_id() {
    let ids = |_| {
        let (reader, _) = counting(0);
        let batch = Collector::new("c1", reader, Rates::default()).dispatch(&job("192.0.2.1"), &[]);
        batch.observations[0].id.clone()
    };
    let (first, again) = (ids(1), ids(2));
    assert_ne!(first, again);
}

/// A reader that fails a query: it sends `failures` of a target that did not answer, under a
/// subject of its own that names more than the asked address.
struct Failing {
    failures: Vec<(&'static str, &'static str)>,
}

impl Reader for Failing {
    fn adapter(&self) -> &str {
        "failing"
    }

    fn read(&self, target: IpAddr, _: &[Credential], _: &Pace<'_>) -> Vec<Observation> {
        self.failures
            .iter()
            .map(|&(step, reason)| Observation {
                subject: vec![
                    Identifier::of("address", &target.to_string()),
                    Identifier::of("engine-id", "8000"),
                ],
                kind: Some(Kind::of("collect.failure", 1)),
                complete: true,
                payload: Failure {
                    target: target.to_string(),
                    step: step.into(),
                    reason: reason.into(),
                    answered: false,
                }
                .encode_to_vec(),
                ..Observation::default()
            })
            .collect()
    }

    /// It keeps no credential.
    fn discard(&self) {}
}

/// The failures of a batch with their subjects and whether each is complete.
fn failure_list(batch: &core_model::Batch) -> Vec<(Vec<Identifier>, bool, Failure)> {
    batch
        .observations
        .iter()
        .filter(|o| o.kind == Some(Kind::of("collect.failure", 1)))
        .map(|o| {
            let failure = Failure::decode(o.payload.as_slice()).unwrap();
            (o.subject.clone(), o.complete, failure)
        })
        .collect()
}

// Verifies: API-subject-data-ends-after-absence ARC-collector-between-core-and-protocols
#[test]
fn a_query_that_answered_without_a_failure_sends_the_complete_empty_list() {
    let (reader, _) = counting(0);
    let collector = Collector::new("c1", reader, Rates::default());
    let batch = collector.dispatch(&job("192.0.2.1"), &[]);
    let [(subject, complete, failure)] = failure_list(&batch).try_into().unwrap();
    assert_eq!(subject, [Identifier::of("address", "192.0.2.1")]);
    assert!(complete);
    assert_eq!(
        failure,
        Failure {
            target: "192.0.2.1".into(),
            answered: true,
            ..Failure::default()
        }
    );
    let others = batch.observations.len() - 1;
    assert_eq!(others, 1, "the reader's observation is kept: {batch:?}");
}

// Verifies: API-subject-data-ends-after-absence ARC-collector-between-core-and-protocols
#[test]
fn a_query_that_did_not_answer_sends_its_failures_under_the_asked_address_alone() {
    let reader = Failing {
        failures: vec![("system", "timeout"), ("interfaces", "timeout")],
    };
    let collector = Collector::new("c1", reader, Rates::default());
    let batch = collector.dispatch(&job("192.0.2.1"), &[]);
    let list = failure_list(&batch);
    assert_eq!(list.len(), 2, "no empty list beside failures: {batch:?}");
    for (subject, complete, failure) in list {
        assert_eq!(subject, [Identifier::of("address", "192.0.2.1")]);
        assert!(complete);
        assert!(!failure.answered);
        assert_eq!(failure.target, "192.0.2.1");
    }
}

// Verifies: API-subject-data-ends-after-absence
#[test]
fn a_target_that_is_no_address_sends_its_failure_under_that_target() {
    let (reader, _) = counting(1);
    let collector = Collector::new("c1", reader, Rates::default());
    let batch = collector.dispatch(&job("not-an-address"), &[]);
    let [(subject, complete, failure)] = failure_list(&batch).try_into().unwrap();
    assert_eq!(subject, [Identifier::of("address", "not-an-address")]);
    assert!(complete);
    assert!(!failure.answered);
    assert_eq!(failure.step, "target");
}

/// A reader that keeps nothing and counts the discards it is asked for.
struct Discarding(Arc<AtomicUsize>);

impl Reader for Discarding {
    fn adapter(&self) -> &str {
        "discarding"
    }

    fn read(&self, _: IpAddr, _: &[Credential], _: &Pace<'_>) -> Vec<Observation> {
        Vec::new()
    }

    fn discard(&self) {
        self.0.fetch_add(1, Ordering::Relaxed);
    }
}

// Verifies: SEC-credentials-sealed-in-sqlite ARC-collector-between-core-and-protocols
/// A discard at the scan dispatch port reaches the reader, which drops what it keeps (§13).
#[test]
fn a_discard_reaches_the_reader() {
    let discards = Arc::new(AtomicUsize::new(0));
    let collector = Collector::new(
        "test-collector",
        Discarding(discards.clone()),
        Rates::default(),
    );
    collector.discard();
    collector.discard();
    assert_eq!(discards.load(Ordering::Relaxed), 2);
}
