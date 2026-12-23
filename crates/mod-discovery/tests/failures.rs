//! The failures of a batch as the planner reads them for the run: each failure that names a step,
//! with where its fault lies.

use core_app::{Fault, Planner, TargetFailure};
use core_model::kinds;
use core_model::schema::collect::failure::v1::Failure;
use core_model::{Batch, Identifier, Kind, Observation, Source};
use mod_discovery::Discovery;
use prost::Message;

fn observation(subject: &str, kind: (&str, u32), payload: Vec<u8>) -> Observation {
    Observation {
        id: format!("r1/{subject}/{}", kind.0),
        source: Some(Source {
            collector: "c1".into(),
            adapter: "test".into(),
            run: "r1".into(),
        }),
        observed_at_ms: 1_000,
        scope: "lab".into(),
        subject: vec![Identifier::of("address", subject)],
        kind: Some(Kind::of(kind.0, kind.1)),
        complete: true,
        payload,
    }
}

fn failure(target: &str, step: &str, reason: &str) -> Observation {
    let payload = Failure {
        target: target.into(),
        step: step.into(),
        reason: reason.into(),
        answered: false,
    };
    observation(target, kinds::FAILURE, payload.encode_to_vec())
}

#[test]
fn a_failure_of_a_step_is_the_target_s_and_the_empty_list_is_none() {
    let batch = Batch {
        observations: vec![
            failure("192.0.2.1", "system", "timeout"),
            failure("192.0.2.1", "", ""),
            observation("192.0.2.1", kinds::NEIGHBOR, Vec::new()),
        ],
    };

    assert_eq!(
        Discovery.failures(&batch),
        vec![TargetFailure {
            target: "192.0.2.1".into(),
            step: "system".into(),
            reason: "timeout".into(),
            fault: Fault::Target,
        }]
    );
}

#[test]
fn a_client_that_did_not_open_is_the_server_s_fault() {
    let batch = Batch {
        observations: vec![failure("192.0.2.1", kinds::step::CLIENT, "no socket")],
    };

    assert_eq!(
        Discovery.failures(&batch),
        vec![TargetFailure {
            target: "192.0.2.1".into(),
            step: kinds::step::CLIENT.into(),
            reason: "no socket".into(),
            fault: Fault::Server,
        }]
    );
}

#[test]
fn a_failure_that_does_not_decode_is_the_server_s_fault_under_its_subject() {
    let batch = Batch {
        observations: vec![observation("192.0.2.1", kinds::FAILURE, vec![0xff])],
    };

    let failures = Discovery.failures(&batch);

    assert_eq!(failures.len(), 1, "{failures:?}");
    assert_eq!(failures[0].target, "192.0.2.1");
    assert_eq!(failures[0].fault, Fault::Server);
    assert!(
        failures[0].reason.contains("did not decode"),
        "{:?}",
        failures[0].reason
    );
}
