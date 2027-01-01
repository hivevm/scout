//! The SNMP adapter at the scan dispatch port: the steps its failures name. `simulator record`
//! refuses a failure whose step it does not know, and takes the reader's steps from
//! [`adapter_snmp::STEPS`], so a step of a failure that the list lacks fails here, not in a
//! recording on the day of a device.

#![cfg(feature = "simulator")]

mod support;

use std::collections::BTreeSet;
use std::time::Duration;

use collector::Rates;
use core_app::ScanDispatch;
use support::{Agent, Objects, community, failures, job, oid, text};

use async_snmp::Value;

const SYSTEM: &[u32] = &[1, 3, 6, 1, 2, 1, 1];

/// The system group of a device, which answers the first request of a query.
fn system() -> Objects {
    let mut objects = Objects::new();
    objects.insert(oid(SYSTEM, &[1, 0]), text("Test switch"));
    objects.insert(oid(SYSTEM, &[3, 0]), Value::TimeTicks(1));
    objects.insert(oid(SYSTEM, &[5, 0]), text("sw-steps"));
    objects.insert(oid(SYSTEM, &[7, 0]), Value::Integer(6));
    objects
}

/// The steps of the failures of three queries: one of an agent that leaves every GetNext and
/// GetBulk unanswered, so that each table the reader reads is cut off; one without a credential;
/// and one whose client does not open anew after a discard.
fn steps_sent() -> BTreeSet<String> {
    let agent = Agent::stalling(system(), |_| true);
    let state = tempfile::tempdir().unwrap();
    let collector = agent.collector_with(&state, Rates::default(), |s| {
        s.repetitions = 1;
        s.timeout = Duration::from_millis(300);
        s.retries = 0;
    });
    let mut batches = vec![
        collector.dispatch(&job(), &[community()]),
        collector.dispatch(&job(), &[]),
    ];
    std::fs::remove_dir_all(state.path()).unwrap();
    collector.discard();
    batches.push(collector.dispatch(&job(), &[community()]));
    batches
        .iter()
        .flat_map(failures)
        .map(|failure| failure.step)
        .collect()
}

// Verifies: API-subject-data-ends-after-absence
/// Each step of a failure the reader sends stands in the list of its steps, and the queries reach
/// every step of that list, so that a step the list lacks is one of them (§23).
#[test]
fn each_step_of_a_failure_stands_in_the_list_of_the_reader() {
    let sent = steps_sent();
    let listed: BTreeSet<String> = adapter_snmp::STEPS
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
    let unlisted: Vec<_> = sent.difference(&listed).collect();
    assert!(
        unlisted.is_empty(),
        "steps sent but not listed: {unlisted:?}"
    );
    assert_eq!(sent, listed, "the queries reach every listed step");
}
