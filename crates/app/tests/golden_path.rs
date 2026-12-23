//! The golden path: a source submits a batch through the observation intake, and an operator
//! lists the devices through the inquiry. The pattern every later slice copies.

use core_app::{DeviceFilter, Inquiry, IntakeError, ObservationIntake, Page};
use core_model::schema::discovery::reachable::v1::Reachable;
use core_model::{Batch, Identifier, Kind, Observation, Source};
use prost::Message;

fn reachable(id: &str, scope: &str, address: &str) -> Observation {
    Observation {
        id: id.into(),
        source: Some(Source {
            collector: "c1".into(),
            adapter: "test".into(),
            run: "r1".into(),
        }),
        observed_at_ms: 1_766_400_000_000,
        scope: scope.into(),
        subject: vec![Identifier::of("address", address)],
        kind: Some(Kind::of("discovery.reachable", 1)),
        complete: true,
        payload: Reachable {
            address: address.into(),
        }
        .encode_to_vec(),
    }
}

fn lab_devices(core: &impl Inquiry) -> Vec<core_model::Device> {
    let filter = DeviceFilter {
        scope: Some("lab".into()),
        ..DeviceFilter::default()
    };
    core.devices(&filter, Page::default()).unwrap().items
}

// Verifies: OPS-rust-toolchain-with-fuzzing ARC-ports-and-adapters
#[test]
fn a_reachable_address_becomes_a_device_of_its_scope() {
    let core = app::in_memory();
    let batch = Batch {
        observations: vec![reachable("o1", "lab", "192.0.2.10")],
    };
    let receipt = core.submit(batch).unwrap();
    assert_eq!(receipt.stored, ["o1"]);
    let devices = lab_devices(&core);
    assert_eq!(devices.len(), 1);
    assert_eq!(devices[0].scope, "lab");
    assert_eq!(
        devices[0].identifiers,
        vec![Identifier::of("address", "192.0.2.10")]
    );
}

// Verifies: OPS-rust-toolchain-with-fuzzing
#[test]
fn the_same_batch_twice_is_one_device_and_no_change() {
    let core = app::in_memory();
    let batch = Batch {
        observations: vec![reachable("o1", "lab", "192.0.2.10")],
    };
    core.submit(batch.clone()).unwrap();
    let second = core.submit(batch).unwrap();
    assert!(second.stored.is_empty());
    assert_eq!(lab_devices(&core).len(), 1);
}

// Verifies: ARC-protobuf-schemas
#[test]
fn an_unknown_kind_is_stored_but_derives_no_device() {
    let core = app::in_memory();
    let mut unknown = reachable("o1", "lab", "192.0.2.10");
    unknown.kind = Some(Kind::of("vendor.unknown", 1));
    let receipt = core
        .submit(Batch {
            observations: vec![unknown],
        })
        .unwrap();
    assert_eq!(receipt.stored, ["o1"]);
    assert!(lab_devices(&core).is_empty());
}

#[test]
fn devices_of_another_scope_stay_apart() {
    let core = app::in_memory();
    let observations = vec![
        reachable("o1", "lab", "192.0.2.10"),
        reachable("o2", "office", "192.0.2.10"),
    ];
    core.submit(Batch { observations }).unwrap();
    assert_eq!(lab_devices(&core).len(), 1);
    let all = core
        .devices(&DeviceFilter::default(), Page::default())
        .unwrap();
    assert_eq!(all.total, 2);
}

#[test]
fn an_observation_without_a_scope_is_refused() {
    let core = app::in_memory();
    let observation = reachable("o1", "", "192.0.2.10");
    let error = core
        .submit(Batch {
            observations: vec![observation],
        })
        .unwrap_err();
    assert_eq!(
        error,
        IntakeError::Invalid {
            index: 0,
            reason: "no scope"
        }
    );
}

#[test]
fn an_observation_without_a_subject_is_refused() {
    let core = app::in_memory();
    let mut observation = reachable("o1", "lab", "192.0.2.10");
    observation.subject.clear();
    let error = core
        .submit(Batch {
            observations: vec![observation],
        })
        .unwrap_err();
    assert_eq!(
        error,
        IntakeError::Invalid {
            index: 0,
            reason: "no subject"
        }
    );
}

#[test]
fn a_kind_without_a_version_is_refused() {
    let core = app::in_memory();
    let mut observation = reachable("o1", "lab", "192.0.2.10");
    observation.kind = Some(Kind::of("discovery.reachable", 0));
    let error = core
        .submit(Batch {
            observations: vec![observation],
        })
        .unwrap_err();
    assert_eq!(
        error,
        IntakeError::Invalid {
            index: 0,
            reason: "no kind"
        }
    );
}
