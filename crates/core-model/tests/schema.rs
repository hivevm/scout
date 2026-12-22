//! The schemas under `schema/`: recorded bytes of each version of each kind still decode, and the
//! envelope keeps every field and the payload as sent.

use std::path::{Path, PathBuf};

use core_model::schema::discovery::reachable::v1::Reachable;
use core_model::{Batch, Identifier, Kind, Observation, Source};
use prost::Message;

fn schema_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../schema")
}

/// The bytes of a recorded file: hexadecimal digits, with `#` starting a comment.
fn recorded(package: &str) -> Vec<u8> {
    let path = schema_root()
        .join("recorded")
        .join(format!("{package}.hex"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!(
            "{}: {e} — every version of every kind needs recorded bytes",
            path.display()
        )
    });
    let digits: String = text
        .lines()
        .map(|line| line.split('#').next().unwrap_or_default())
        .flat_map(str::split_whitespace)
        .collect();
    (0..digits.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&digits[i..i + 2], 16).expect("hexadecimal digits"))
        .collect()
}

fn packages(dir: &Path, found: &mut Vec<String>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            packages(&path, found);
        } else if path.extension().is_some_and(|ext| ext == "proto") {
            let text = std::fs::read_to_string(&path).unwrap();
            let package = text
                .lines()
                .find_map(|line| line.strip_prefix("package "))
                .and_then(|rest| rest.strip_suffix(';'))
                .unwrap_or_else(|| panic!("{}: no package line", path.display()));
            found.push(package.to_owned());
        }
    }
}

// Verifies: ARC-protobuf-schemas
#[test]
fn every_schema_package_has_recorded_bytes() {
    let mut found = Vec::new();
    packages(&schema_root().join("scout"), &mut found);
    assert!(!found.is_empty());
    for package in found {
        assert!(
            !recorded(&package).is_empty(),
            "{package}: recorded bytes are empty"
        );
    }
}

// Verifies: ARC-protobuf-schemas
#[test]
fn recorded_reachable_v1_still_decodes() {
    let reachable = Reachable::decode(recorded("scout.discovery.reachable.v1").as_slice()).unwrap();
    assert_eq!(reachable.address, "192.0.2.10");
}

// Verifies: ARC-protobuf-schemas
#[test]
fn recorded_envelope_v1_still_decodes() {
    let batch = Batch::decode(recorded("scout.envelope.v1").as_slice()).unwrap();
    assert_eq!(batch.observations.len(), 1);
    let observation = &batch.observations[0];
    assert_eq!(observation.id, "o1");
    assert_eq!(observation.scope, "lab");
    assert_eq!(observation.observed_at_ms, 1_766_400_000_000);
    assert_eq!(observation.kind, Some(Kind::of("discovery.reachable", 1)));
    assert_eq!(
        observation.subject,
        vec![Identifier::of("address", "192.0.2.10")]
    );
    assert!(observation.complete);
    let source = observation.source.as_ref().unwrap();
    assert_eq!(
        (
            source.collector.as_str(),
            source.adapter.as_str(),
            source.run.as_str()
        ),
        ("c1", "a1", "r1")
    );
    let reachable = Reachable::decode(observation.payload.as_slice()).unwrap();
    assert_eq!(reachable.address, "192.0.2.10");
}

// Verifies: ARC-protobuf-schemas
#[test]
fn the_envelope_survives_encoding_with_the_payload_as_sent() {
    let mut payload = Reachable {
        address: "192.0.2.10".into(),
    }
    .encode_to_vec();
    // Field 15 of a later version of the kind, unknown to version 1.
    payload.extend_from_slice(&[0x7a, 0x03, b'n', b'e', b'w']);
    let observation = Observation {
        id: "o1".into(),
        source: Some(Source {
            collector: "c1".into(),
            adapter: "a1".into(),
            run: "r1".into(),
        }),
        observed_at_ms: 1_766_400_000_000,
        scope: "lab".into(),
        subject: vec![Identifier::of("address", "192.0.2.10")],
        kind: Some(Kind::of("discovery.reachable", 1)),
        complete: true,
        payload: payload.clone(),
    };
    let decoded = Observation::decode(observation.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded, observation);
    assert_eq!(decoded.payload, payload);
    // The payload still decodes as version 1, which skips the field it does not know.
    assert_eq!(
        Reachable::decode(decoded.payload.as_slice())
            .unwrap()
            .address,
        "192.0.2.10"
    );
}

#[test]
fn a_kind_reads_as_name_and_version() {
    assert_eq!(
        Kind::of("topology.neighbor", 1).to_string(),
        "topology.neighbor/1"
    );
}
