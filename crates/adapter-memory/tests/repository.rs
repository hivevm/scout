//! The repository port, held by the memory adapter. A later adapter of the port passes the same
//! cases.

use adapter_memory::MemoryRepository;
use core_app::{DeriveScope, Derived, DeviceFilter, ObservationQuery, Page, Repository};
use core_model::schema::discovery::reachable::v1::Reachable;
use core_model::{Batch, Device, DeviceId, Identifier, Kind, Observation};
use prost::Message;

fn observation(id: &str, kind: Kind, payload: Vec<u8>) -> Observation {
    Observation {
        id: id.into(),
        scope: "lab".into(),
        subject: vec![Identifier::of("address", "192.0.2.10")],
        kind: Some(kind),
        payload,
        ..Observation::default()
    }
}

fn reachable_payload(address: &str) -> Vec<u8> {
    Reachable {
        address: address.into(),
    }
    .encode_to_vec()
}

fn batch(observations: Vec<Observation>) -> Batch {
    Batch { observations }
}

/// A `discovery.reachable/1` payload with a field number 15 that version 1 does not know, as a
/// later collector might send it.
fn reachable_with_unknown_field() -> Vec<u8> {
    let mut payload = Reachable {
        address: "192.0.2.10".into(),
    }
    .encode_to_vec();
    payload.extend_from_slice(&[0x7a, 0x03, b'n', b'e', b'w']);
    payload
}

// Verifies: ARC-protobuf-schemas
#[test]
fn a_payload_of_an_unknown_kind_comes_back_unchanged() {
    let repository = MemoryRepository::new();
    let payload = vec![0x08, 0x96, 0x01, 0xff]; // bytes no schema describes
    let unknown = observation("o1", Kind::of("vendor.unknown", 1), payload.clone());
    let changes = repository.append(&batch(vec![unknown])).unwrap();
    assert_eq!(changes.stored, ["o1"]);
    let stored = repository
        .observations(&ObservationQuery::default())
        .unwrap();
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].payload, payload);
    assert_eq!(stored[0].kind, Some(Kind::of("vendor.unknown", 1)));
}

// Verifies: ARC-protobuf-schemas
#[test]
fn a_field_the_schema_lacks_comes_back_unchanged() {
    let repository = MemoryRepository::new();
    let payload = reachable_with_unknown_field();
    let reachable = observation("o1", Kind::of("discovery.reachable", 1), payload.clone());
    repository.append(&batch(vec![reachable])).unwrap();
    let stored = repository
        .observations(&ObservationQuery::default())
        .unwrap();
    assert_eq!(stored[0].payload, payload);
}

#[test]
fn an_unchanged_state_is_not_stored_again() {
    let repository = MemoryRepository::new();
    let first = observation(
        "o1",
        Kind::of("discovery.reachable", 1),
        reachable_payload("192.0.2.10"),
    );
    let same = observation(
        "o2",
        Kind::of("discovery.reachable", 1),
        reachable_payload("192.0.2.10"),
    );
    let changed = observation(
        "o3",
        Kind::of("discovery.reachable", 1),
        reachable_payload("192.0.2.11"),
    );
    assert_eq!(
        repository.append(&batch(vec![first])).unwrap().stored,
        ["o1"]
    );
    assert!(
        repository
            .append(&batch(vec![same]))
            .unwrap()
            .stored
            .is_empty()
    );
    let changes = repository.append(&batch(vec![changed])).unwrap();
    assert_eq!(changes.stored, ["o3"]);
    assert_eq!(changes.scopes, ["lab"]);
}

#[test]
fn a_query_returns_only_its_scope() {
    let repository = MemoryRepository::new();
    let mut other_scope = observation(
        "o2",
        Kind::of("discovery.reachable", 1),
        reachable_payload("192.0.2.10"),
    );
    other_scope.scope = "office".into();
    let other_kind = observation(
        "o3",
        Kind::of("vendor.unknown", 1),
        reachable_payload("192.0.2.10"),
    );
    let wanted = observation(
        "o1",
        Kind::of("discovery.reachable", 1),
        reachable_payload("192.0.2.10"),
    );
    repository
        .append(&batch(vec![wanted, other_scope, other_kind]))
        .unwrap();
    let query = ObservationQuery {
        scope: Some("lab".into()),
    };
    let ids: Vec<_> = repository
        .observations(&query)
        .unwrap()
        .into_iter()
        .map(|o| o.id)
        .collect();
    assert_eq!(ids, ["o1", "o3"]);
}

fn device(id: &str, scope: &str) -> Device {
    Device {
        id: DeviceId(id.into()),
        scope: scope.into(),
        identifiers: Vec::new(),
    }
}

#[test]
fn derived_results_replace_only_their_derive_scope() {
    let repository = MemoryRepository::new();
    let lab = DeriveScope {
        module: "inventory".into(),
        scope: "lab".into(),
    };
    let office = DeriveScope {
        module: "inventory".into(),
        scope: "office".into(),
    };
    let derived = |devices| Derived { devices };
    repository
        .replace_derived(&lab, derived(vec![device("a", "lab"), device("b", "lab")]))
        .unwrap();
    repository
        .replace_derived(&office, derived(vec![device("c", "office")]))
        .unwrap();
    repository
        .replace_derived(&lab, derived(vec![device("d", "lab")]))
        .unwrap();
    let all = repository
        .devices(&DeviceFilter::default(), Page::default())
        .unwrap();
    let ids: Vec<_> = all.items.iter().map(|d| d.id.0.as_str()).collect();
    assert_eq!(ids, ["c", "d"]);
}

#[test]
fn devices_come_in_pages_with_the_total() {
    let repository = MemoryRepository::new();
    let lab = DeriveScope {
        module: "inventory".into(),
        scope: "lab".into(),
    };
    let devices = (0..5).map(|n| device(&format!("d{n}"), "lab")).collect();
    repository
        .replace_derived(&lab, Derived { devices })
        .unwrap();
    let page = repository
        .devices(
            &DeviceFilter::default(),
            Page {
                offset: 2,
                limit: 2,
            },
        )
        .unwrap();
    let ids: Vec<_> = page.items.iter().map(|d| d.id.0.as_str()).collect();
    assert_eq!(ids, ["d2", "d3"]);
    assert_eq!(page.total, 5);
}
