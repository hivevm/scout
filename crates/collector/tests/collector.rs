//! The collector at the scan dispatch port, with a reader of its own in place of a protocol.

use std::net::IpAddr;
use std::num::NonZeroU32;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use collector::{Collector, Pace, Rates, Reader};
use core_app::ScanDispatch;
use core_model::schema::collect::failure::v1::Failure;
use core_model::{Credential, Identifier, Job, Kind, Observation, Secret};
use prost::Message;

/// A reader that sends `requests` requests to each target and observes one fact.
struct Counting {
    requests: usize,
    sent: Mutex<Vec<(IpAddr, Instant)>>,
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

// Verifies: Q-2
#[test]
fn the_collector_keeps_its_rate_over_all_targets() {
    let collector = Collector::new(
        "c1",
        Counting {
            requests: 8,
            sent: Mutex::default(),
        },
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
    let sent: Vec<Instant> = collector_sent(&collector)
        .into_iter()
        .map(|(_, t)| t)
        .collect();
    assert_eq!(sent.len(), 16);
    assert!(most_per_second(&sent) <= 10, "{}", most_per_second(&sent));
}

// Verifies: Q-2
#[test]
fn the_rate_per_target_holds_each_target_apart() {
    let collector = Collector::new(
        "c1",
        Counting {
            requests: 6,
            sent: Mutex::default(),
        },
        Rates {
            per_collector: None,
            per_target: rate(5),
        },
    );
    let started = Instant::now();
    std::thread::scope(|s| {
        for target in ["192.0.2.1", "192.0.2.2"] {
            let collector = &collector;
            s.spawn(move || collector.dispatch(&job(target), &[]));
        }
    });
    let sent = collector_sent(&collector);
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
    // Six requests at five per second take a second; two targets side by side take no longer.
    assert!(
        started.elapsed() < Duration::from_millis(1900),
        "{:?}",
        started.elapsed()
    );
}

fn collector_sent(collector: &Collector<Counting>) -> Vec<(IpAddr, Instant)> {
    // The reader is the collector's own; a second dispatch is not needed to read what it sent.
    collector_reader(collector).sent.lock().unwrap().clone()
}

fn collector_reader(collector: &Collector<Counting>) -> &Counting {
    collector.reader()
}

#[test]
fn each_observation_names_its_source_run_and_scope_and_an_id_of_its_own() {
    let collector = Collector::new(
        "c1",
        Counting {
            requests: 0,
            sent: Mutex::default(),
        },
        Rates::default(),
    );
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
    assert_eq!(observations.len(), 2);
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
    assert_ne!(observations[0].id, observations[1].id);
}

#[test]
fn a_target_that_is_no_address_is_a_failure_without_a_query() {
    let collector = Collector::new(
        "c1",
        Counting {
            requests: 1,
            sent: Mutex::default(),
        },
        Rates::default(),
    );
    let batch = collector.dispatch(&job("not-an-address"), &[]);
    let [failure] = batch.observations.as_slice() else {
        panic!("{batch:?}");
    };
    assert_eq!(failure.kind, Some(Kind::of("collect.failure", 1)));
    let payload = Failure::decode(failure.payload.as_slice()).unwrap();
    assert_eq!(payload.target, "not-an-address");
    assert_eq!(payload.step, "target");
    assert!(collector_reader(&collector).sent.lock().unwrap().is_empty());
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
