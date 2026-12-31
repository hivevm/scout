//! The tests every adapter of the repository passes (ARC-ports-and-adapters, *Out of scope*: the
//! contract test comes with the second adapter of one port). An adapter runs them all with
//! [`repository_contract!`](crate::repository_contract) in a test of its own, given an
//! expression that opens an empty repository each time it is evaluated.
//!
//! Each case panics where the adapter breaks the port. The feature `contract` compiles this
//! module, and only the adapters' dev-dependencies enable it.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::{Duration, SystemTime};

use core_model::schema::discovery::reachable::v1::Reachable;
use core_model::schema::inventory::aggregate_port::v1::AggregatePort;
use core_model::schema::inventory::bridge_port::v1::BridgePort;
use core_model::schema::inventory::component::v1::Component;
use core_model::schema::inventory::correction::v1::{Correction, correction::Action};
use core_model::schema::inventory::interface::v1::Interface;
use core_model::schema::inventory::spanning_tree::v1::SpanningTree;
use core_model::schema::inventory::vlan::v1::Vlan;
use core_model::schema::topology::correction::v1::{
    Correction as LinkCorrection, End as LinkEnd, Port as LinkPort,
    correction::Action as LinkAction,
};
use core_model::schema::topology::neighbor::v1::Neighbor;
use core_model::topology::{
    End, EndDevice, Link, Location, Loop, Move, Place, Placeholder, Port, PortHint, PortRef, State,
    Topology,
};
use core_model::{
    AddressRange, AddressSeen, Aggregate, Alias, Batch, Conflict, Credential, Device, DeviceId,
    Identifier, Kind, Merge, Name, Observation, Resolved, Scope, Secret, Source,
};
use prost::Message;
use zeroize::Zeroizing;

use crate::{
    Changes, Clock, CredentialEntry, CredentialKind, CredentialStore, Credentials, DeriveScope,
    Derived, DeviceFilter, Keyring, KeyringError, LinkFilter, LocationFilter, ObservationQuery,
    Page, Repository, Role, SealError, SealedCredential, Sealer, StoreError, Stored, Token,
    TokenChange, TokenHash, Tokens,
};

/// Expands to one `#[test]` for each case of the contract. `$fresh` is evaluated once per case
/// and must give something that dereferences to an empty repository. A case missing from the
/// list fails `tests/contract_cases.rs` of this crate.
///
/// An adapter that prunes adds `clocked:`, a closure that takes a [`SetClock`] and gives an empty
/// repository that takes the time from it, and `prune:`, a closure that prunes what it is given by
/// a retention, which runs the cases of pruning too. Pruning, and with it the end of a subject, is
/// a method of the adapter, not of the port (API-subject-data-ends-after-absence §8, §34). The
/// memory adapter keeps nothing beyond its process, so it has no pruning, keeps no last answer, and
/// runs none of them.
#[macro_export]
macro_rules! repository_contract {
    ($fresh:expr) => {
        $crate::repository_contract!(@cases $fresh;
            an_append_marks_its_scope_and_derives_nothing,
            a_derivation_replaces_the_results_and_removes_the_mark,
            a_payload_of_an_unknown_kind_comes_back_unchanged,
            a_field_the_schema_lacks_comes_back_unchanged,
            an_unchanged_state_is_not_stored_again,
            a_query_returns_only_its_scope,
            derived_results_replace_only_their_derive_scope,
            devices_come_in_pages_with_the_total,
            a_device_comes_back_with_every_field,
            the_derivation_reads_every_observation_of_its_scope,
            a_failed_derivation_leaves_the_results_and_the_mark,
            an_append_while_a_derivation_runs_leaves_its_scope_marked,
            a_panicking_derivation_leaves_the_repository_usable,
            the_derivation_reads_the_results_last_committed,
            a_failed_unit_of_work_leaves_the_earlier_results_as_they_were,
            a_device_is_found_by_its_identifier_or_an_alias,
            a_complete_list_that_differs_is_stored_whole,
            an_unchanged_complete_list_is_not_stored_again,
            a_complete_list_with_no_entries_is_stored,
            two_interleaved_runs_of_one_key_keep_the_lists_in_force,
            an_incomplete_list_sent_again_unchanged_stores_nothing,
            a_list_with_one_incomplete_entry_is_stored_whole_or_not_at_all,
            a_topology_comes_back_with_every_field,
            links_are_listed_by_scope_and_by_an_end,
            locations_and_moves_are_stored_and_listed,
            a_list_of_two_protocols_is_stored_whole,
            an_end_without_a_scope_matches_in_every_scope,
            a_device_without_a_scope_matches_in_every_scope,
            scopes_are_kept_by_name,
        );
    };
    ($fresh:expr, clocked: $clocked:expr, prune: $prune:expr) => {
        $crate::repository_contract!($fresh);
        $crate::repository_contract!(@pruning $clocked, $prune;
            pruning_keeps_the_lists_in_force,
            pruning_keeps_a_merge_by_hand_that_waits_for_its_other_side,
            a_batch_that_shows_an_answer_sets_the_last_answer_also_where_it_stores_nothing,
            failures_show_an_answer_only_beside_an_answer_of_their_subject,
            a_prune_past_the_retention_after_the_last_answer_ends_the_subject,
            a_correction_by_hand_alone_outlasts_the_prune_and_marks_nothing,
            a_link_set_by_hand_alone_outlasts_the_prune_and_marks_nothing,
            a_correction_by_hand_shows_no_answer_of_the_subject_it_is_stored_under,
        );
    };
    (@cases $fresh:expr; $($case:ident),* $(,)?) => {
        $(
            #[test]
            fn $case() {
                let fresh = $fresh;
                $crate::contract::$case(&*fresh);
            }
        )*
    };
    (@pruning $clocked:expr, $prune:expr; $($case:ident),* $(,)?) => {
        $(
            #[test]
            fn $case() {
                let clock = ::std::sync::Arc::new($crate::contract::SetClock::default());
                let shared: ::std::sync::Arc<dyn $crate::Clock> = clock.clone();
                let fresh = ($clocked)(shared);
                let prune = $prune;
                $crate::contract::$case(&*fresh, &clock, &|retention| prune(&*fresh, retention));
            }
        )*
    };
}

/// Expands to one `#[test]` for each case of the contract that reads the repository's clock.
/// `$fresh` is a closure that takes a [`SetClock`] and gives something that dereferences to an
/// empty repository that takes the time from it.
#[macro_export]
macro_rules! clock_contract {
    ($fresh:expr) => {
        $crate::clock_contract!(@cases $fresh;
            a_latest_location_is_stamped_when_first_left,
        );
    };
    (@cases $fresh:expr; $($case:ident),* $(,)?) => {
        $(
            #[test]
            fn $case() {
                let clock = ::std::sync::Arc::new($crate::contract::SetClock::default());
                let shared: ::std::sync::Arc<dyn $crate::Clock> = clock.clone();
                let fresh = ($fresh)(shared);
                $crate::contract::$case(&*fresh, &clock);
            }
        )*
    };
}

/// A clock a case of the contract sets by hand, in milliseconds since the Unix epoch.
#[derive(Debug, Default)]
pub struct SetClock(AtomicI64);

impl SetClock {
    /// Sets the time it reads.
    pub fn set(&self, ms: i64) {
        self.0.store(ms, Ordering::SeqCst);
    }
}

impl Clock for SetClock {
    fn now(&self) -> SystemTime {
        let ms = u64::try_from(self.0.load(Ordering::SeqCst)).expect("a time after the epoch");
        SystemTime::UNIX_EPOCH + Duration::from_millis(ms)
    }
}

/// Expands to one `#[test]` for each case of the contract of the token port. `$fresh` is evaluated
/// once per case and must give something that dereferences to an empty store of tokens.
#[macro_export]
macro_rules! tokens_contract {
    ($fresh:expr) => {
        $crate::repository_contract!(@cases $fresh;
            a_token_is_kept_by_its_hash,
            a_revoked_token_is_kept_until_deleted,
            the_last_unrevoked_administrator_token_is_neither_revoked_nor_deleted,
        );
    };
}

type Results = Result<Vec<(DeriveScope, Derived)>, StoreError>;

/// A derivation that fails.
fn fail(_: &str, _: &dyn Stored) -> Results {
    Err(StoreError("the derivation failed".into()))
}

/// A derivation that panics.
fn panics(_: &str, _: &dyn Stored) -> Results {
    panic!("the derivation panicked, as this contract case wants")
}

/// A derivation that replaces the inventory of `lab` with the devices of the identifiers.
fn lab_devices(ids: &'static [&'static str]) -> impl Fn(&str, &dyn Stored) -> Results {
    move |_: &str, _: &dyn Stored| {
        Ok(vec![(
            inventory("lab"),
            Derived {
                devices: ids.iter().map(|id| device(id, "lab")).collect(),
                ..Derived::default()
            },
        )])
    }
}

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

fn reachable(id: &str, address: &str) -> Observation {
    let payload = Reachable {
        address: address.into(),
    }
    .encode_to_vec();
    observation(id, Kind::of("discovery.reachable", 1), payload)
}

fn batch(observations: Vec<Observation>) -> Batch {
    Batch { observations }
}

fn all(repository: &dyn Repository) -> Vec<String> {
    repository
        .observations(&ObservationQuery::default())
        .unwrap()
        .into_iter()
        .map(|o| o.id)
        .collect()
}

/// An address resolved to the MAC address of the first interface of [`device`], on the evidence.
fn resolved(address: &str, evidence: &[&str]) -> Resolved {
    Resolved {
        address: address.into(),
        mac: "00:00:5e:00:53:01".into(),
        evidence: evidence.iter().map(|&e| e.to_owned()).collect(),
    }
}

fn vlan(number: u32, name: &str, status: &str) -> Vlan {
    Vlan {
        vlan: number,
        name: name.into(),
        status: status.into(),
    }
}

/// A trunk with two tagged VLANs, and a port that sets nothing but its number.
fn bridge_ports() -> Vec<BridgePort> {
    vec![
        BridgePort {
            bridge_port: 1,
            interface_index: 1,
            tagged: vec![20, 30],
            untagged: vec![10],
            native_vlan: 10,
            state: "forwarding".into(),
        },
        BridgePort {
            bridge_port: 2,
            ..BridgePort::default()
        },
    ]
}

/// Two aggregates: one of two ports with a partner system, and one of a port without.
fn aggregates() -> Vec<Aggregate> {
    let port = |interface_index: u32, aggregate_index: u32, partner: &str| AggregatePort {
        interface_index,
        aggregate_index,
        partner_system: partner.into(),
    };
    vec![
        Aggregate {
            index: 100,
            ports: vec![
                port(1, 100, "00:00:5e:00:53:01"),
                port(2, 100, "00:00:5e:00:53:01"),
            ],
        },
        Aggregate {
            index: 101,
            ports: vec![port(3, 101, "")],
        },
    ]
}

/// A spanning tree with every field set.
fn spanning_tree() -> SpanningTree {
    SpanningTree {
        version: "rapid".into(),
        priority: 32_768,
        root_priority: 4_096,
        root_mac: "00:00:5e:00:53:01".into(),
        root_cost: 4,
        root_port: 3,
        root_interface_index: 103,
    }
}

/// A device of the given identifier and scope with every field set, each list with more than one
/// item where order could be lost, and a merge with and one without the identifier that decided
/// it. An adapter's own tests may store it too.
#[must_use]
pub fn device(id: &str, scope: &str) -> Device {
    let serial = Identifier::of("serial", id);
    let address = Identifier::of("address", "192.0.2.10");
    let elsewhere = Identifier::of("address", "192.0.2.11");
    Device {
        id: DeviceId(id.into()),
        aliases: vec![
            Alias {
                id: DeviceId(format!("{id}-was")),
                first_seen_ms: 1_500,
                evidence: vec!["o9".into(), "o10".into()],
            },
            Alias {
                id: DeviceId(format!("{id}-before")),
                first_seen_ms: 2_000,
                evidence: Vec::new(),
            },
        ],
        first_seen_ms: 1_000,
        scope: scope.into(),
        identifiers: vec![address.clone(), serial.clone()],
        vendor: "9".into(),
        model: "WS-C2960X-48".into(),
        device_type: "switch".into(),
        serial_numbers: vec![id.into(), format!("{id}-2")],
        firmware: vec!["15.2(7)E8".into(), "15.2(7)E9".into()],
        components: vec![
            Component {
                name: "Unit 1".into(),
                class: "chassis".into(),
                model: "WS-C2960X-48".into(),
                serial_number: id.into(),
                firmware: "15.2(7)E8".into(),
            },
            Component {
                name: "Slot 2".into(),
                class: "module".into(),
                ..Component::default()
            },
        ],
        interfaces: vec![
            Interface {
                index: 1,
                name: "Gi1/0/1".into(),
                r#type: 6,
                mac: "00:00:5e:00:53:01".into(),
                speed_bps: 1_000_000_000,
                admin_state: "up".into(),
                oper_state: "down".into(),
                description: String::new(),
            },
            Interface {
                index: 2,
                ..Interface::default()
            },
        ],
        vlans: vec![vlan(10, "alpha", "permanent"), vlan(4_094, "", "inactive")],
        bridge_ports: bridge_ports(),
        aggregates: aggregates(),
        spanning_tree: Some(spanning_tree()),
        addresses: vec!["192.0.2.10".into(), "198.51.100.1".into()],
        resolved: vec![
            resolved("192.0.2.40", &["o4", "o5"]),
            resolved("2001:db8::40", &[]),
        ],
        address_history: vec![
            AddressSeen {
                address: "192.0.2.11".into(),
                first_seen_ms: -1,
                last_seen_ms: 1_766_000_000_000,
            },
            AddressSeen {
                address: "192.0.2.10".into(),
                first_seen_ms: 1_766_000_000_001,
                last_seen_ms: 1_766_400_000_000,
            },
        ],
        evidence: vec!["o1".into(), "o2".into()],
        merges: vec![
            Merge {
                by: Some(serial.clone()),
                held: vec![address.clone()],
                joined: vec![elsewhere.clone()],
                evidence: vec!["o1".into()],
                by_hand: false,
            },
            Merge {
                by: None,
                held: vec![serial.clone()],
                joined: vec![Identifier::of("serial", "other")],
                evidence: vec!["o2".into()],
                by_hand: true,
            },
        ],
        conflicts: vec![Conflict {
            identifier: elsewhere,
            other: DeviceId(format!("{id}~2")),
            evidence: vec!["o1".into(), "o3".into()],
        }],
    }
}

fn inventory(scope: &str) -> DeriveScope {
    DeriveScope {
        module: "inventory".into(),
        scope: scope.into(),
    }
}

fn device_ids(repository: &dyn Repository) -> Vec<String> {
    repository
        .devices(&DeviceFilter::default(), Page::default())
        .unwrap()
        .items
        .into_iter()
        .map(|d| d.id.0)
        .collect()
}

/// Stores a batch in `lab`, then derives `lab` by a derivation that returns the given results.
fn derive_into(repository: &dyn Repository, id: &str, results: Vec<(DeriveScope, Derived)>) {
    let derive = move |_: &str, _: &dyn Stored| Ok(results.clone());
    let mut unique = reachable(id, "192.0.2.10");
    unique.subject = vec![Identifier::of("address", id)];
    repository.append(&batch(vec![unique])).unwrap();
    assert!(repository.derive("lab", &derive).unwrap());
}

/// Stores a new observation in `lab`, which marks it.
fn mark_lab(repository: &dyn Repository, id: &str) {
    let mut unique = reachable(id, "192.0.2.10");
    unique.subject = vec![Identifier::of("address", id)];
    let changes = repository.append(&batch(vec![unique])).unwrap();
    assert_eq!(changes.stored, [id]);
}

// Verifies: API-subject-data-ends-after-absence
/// An append stores its batch, marks the scopes it stored in, each once, and leaves the results as
/// they were; an append that stores nothing marks no scope.
pub fn an_append_marks_its_scope_and_derives_nothing(repository: &dyn Repository) {
    assert!(repository.marked().unwrap().is_empty());
    let mut office = reachable("o1", "192.0.2.10");
    office.scope = "office".into();
    repository.append(&batch(vec![office])).unwrap();
    assert_eq!(repository.marked().unwrap(), ["office"]);
    assert!(repository.derive("office", &lab_devices(&["a"])).unwrap());
    assert!(repository.marked().unwrap().is_empty());

    let changes = repository
        .append(&batch(vec![
            reachable("o2", "192.0.2.10"),
            reachable("o3", "192.0.2.11"),
        ]))
        .unwrap();
    assert_eq!(changes.stored, ["o2", "o3"]);
    assert_eq!(changes.scopes, ["lab"]);
    assert_eq!(repository.marked().unwrap(), ["lab"]);
    assert_eq!(
        device_ids(repository),
        ["a"],
        "the results are as they were"
    );
    assert_eq!(all(repository), ["o1", "o2", "o3"]);

    assert!(repository.derive("lab", &lab_devices(&["b"])).unwrap());
    let unchanged = repository
        .append(&batch(vec![reachable("o4", "192.0.2.11")]))
        .unwrap();
    assert_eq!(unchanged, Changes::default());
    assert!(repository.marked().unwrap().is_empty(), "nothing stored");
    let empty = repository.append(&batch(Vec::new())).unwrap();
    assert_eq!(empty, Changes::default());
    assert!(repository.marked().unwrap().is_empty(), "an empty batch");
}

// Verifies: API-subject-data-ends-after-absence
/// A derivation of a marked scope replaces its results and removes its mark; a scope not marked
/// calls no derivation and keeps its results.
pub fn a_derivation_replaces_the_results_and_removes_the_mark(repository: &dyn Repository) {
    let called = std::cell::Cell::new(0);
    let counted = |scope: &str, stored: &dyn Stored| {
        called.set(called.get() + 1);
        lab_devices(&["b"])(scope, stored)
    };
    assert!(!repository.derive("lab", &counted).unwrap());
    assert_eq!(called.get(), 0, "an unmarked scope calls no derivation");

    derive_into(
        repository,
        "o1",
        vec![(
            inventory("lab"),
            Derived {
                devices: vec![device("a", "lab")],
                ..Derived::default()
            },
        )],
    );
    mark_lab(repository, "o2");
    assert!(repository.derive("lab", &counted).unwrap());
    assert_eq!(called.get(), 1);
    assert_eq!(device_ids(repository), ["b"]);
    assert!(repository.marked().unwrap().is_empty());

    assert!(!repository.derive("lab", &counted).unwrap());
    assert_eq!(called.get(), 1, "the mark is gone");
    assert_eq!(device_ids(repository), ["b"]);
}

// Verifies: ARC-protobuf-schemas
/// A payload of a kind no schema describes is stored and returned byte for byte.
pub fn a_payload_of_an_unknown_kind_comes_back_unchanged(repository: &dyn Repository) {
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
/// A field the schema of a known kind lacks, as a later collector might send it, is kept.
pub fn a_field_the_schema_lacks_comes_back_unchanged(repository: &dyn Repository) {
    let mut payload = Reachable {
        address: "192.0.2.10".into(),
    }
    .encode_to_vec();
    payload.extend_from_slice(&[0x7a, 0x03, b'n', b'e', b'w']); // field 15, which v1 lacks
    let known = observation("o1", Kind::of("discovery.reachable", 1), payload.clone());
    repository.append(&batch(vec![known])).unwrap();
    let stored = repository
        .observations(&ObservationQuery::default())
        .unwrap();
    assert_eq!(stored[0].payload, payload);
}

/// An observation of the same subject, kind, and payload as the last stored one is not stored,
/// and the change list of its batch is empty.
pub fn an_unchanged_state_is_not_stored_again(repository: &dyn Repository) {
    let first = repository
        .append(&batch(vec![reachable("o1", "192.0.2.10")]))
        .unwrap();
    assert_eq!(first.stored, ["o1"]);
    let same = repository
        .append(&batch(vec![reachable("o2", "192.0.2.10")]))
        .unwrap();
    assert_eq!(same, Changes::default());
    assert_eq!(all(repository), ["o1"]);
    let changed = repository
        .append(&batch(vec![reachable("o3", "192.0.2.11")]))
        .unwrap();
    assert_eq!(changed.stored, ["o3"]);
    assert_eq!(changed.scopes, ["lab"]);
    assert_eq!(all(repository), ["o1", "o3"]);
}

/// A query by scope returns that scope's observations of every kind, in the order stored.
pub fn a_query_returns_only_its_scope(repository: &dyn Repository) {
    let mut other_scope = reachable("o2", "192.0.2.10");
    other_scope.scope = "office".into();
    let other_kind = observation(
        "o3",
        Kind::of("vendor.unknown", 1),
        reachable("o3", "192.0.2.10").payload,
    );
    let wanted = reachable("o1", "192.0.2.10");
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

// Verifies: API-subject-data-ends-after-absence
/// New results of a derive scope replace its earlier ones and leave the other scopes untouched.
pub fn derived_results_replace_only_their_derive_scope(repository: &dyn Repository) {
    let derived = |devices| Derived {
        devices,
        ..Derived::default()
    };
    derive_into(
        repository,
        "o1",
        vec![(
            inventory("lab"),
            derived(vec![device("a", "lab"), device("b", "lab")]),
        )],
    );
    derive_into(
        repository,
        "o2",
        vec![(inventory("office"), derived(vec![device("c", "office")]))],
    );
    derive_into(
        repository,
        "o3",
        vec![(inventory("lab"), derived(vec![device("d", "lab")]))],
    );
    assert_eq!(device_ids(repository), ["c", "d"]);
    let lab = DeviceFilter {
        scope: Some("lab".into()),
        ..DeviceFilter::default()
    };
    let listed = repository.devices(&lab, Page::default()).unwrap();
    assert_eq!(listed.items, [device("d", "lab")]);
}

/// Devices are listed by their identifier, one page at a time, with the size of the whole list.
pub fn devices_come_in_pages_with_the_total(repository: &dyn Repository) {
    let devices = [3, 0, 4, 1, 2]
        .iter()
        .map(|n| device(&format!("d{n}"), "lab"))
        .collect();
    derive_into(
        repository,
        "o1",
        vec![(
            inventory("lab"),
            Derived {
                devices,
                ..Derived::default()
            },
        )],
    );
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

/// A derived device comes back as it was derived, every field and the order of every list, and
/// so does a device of an identifier and a scope alone.
pub fn a_device_comes_back_with_every_field(repository: &dyn Repository) {
    let full = device("a", "lab");
    let bare = Device {
        id: DeviceId("b".into()),
        scope: "lab".into(),
        ..Device::default()
    };
    derive_into(
        repository,
        "o1",
        vec![(
            inventory("lab"),
            Derived {
                devices: vec![bare.clone(), full.clone()],
                ..Derived::default()
            },
        )],
    );
    let listed = repository
        .devices(&DeviceFilter::default(), Page::default())
        .unwrap();
    assert_eq!(listed.items, [full, bare]);
}

// Verifies: API-subject-data-ends-after-absence
/// The derivation is given the marked scope and reads every observation stored of it, those of
/// each append since the last derivation included.
pub fn the_derivation_reads_every_observation_of_its_scope(repository: &dyn Repository) {
    for (id, address) in [("o1", "192.0.2.10"), ("o2", "192.0.2.11")] {
        repository
            .append(&batch(vec![reachable(id, address)]))
            .unwrap();
    }
    let mut office = reachable("o3", "192.0.2.10");
    office.scope = "office".into();
    repository.append(&batch(vec![office])).unwrap();
    let derive = |scope: &str, stored: &dyn Stored| {
        assert_eq!(scope, "lab");
        let query = ObservationQuery {
            scope: Some("lab".into()),
        };
        let ids: Vec<_> = stored
            .observations(&query)?
            .into_iter()
            .map(|o| o.id)
            .collect();
        assert_eq!(ids, ["o1", "o2"]);
        lab_devices(&["a"])(scope, stored)
    };
    assert!(repository.derive("lab", &derive).unwrap());
    assert_eq!(device_ids(repository), ["a"]);
    assert_eq!(repository.marked().unwrap(), ["office"]);
}

// Verifies: API-subject-data-ends-after-absence
/// A derivation that fails leaves the results and the mark as they were, and what the append
/// stored stays stored; the next derivation of the scope then replaces them.
pub fn a_failed_derivation_leaves_the_results_and_the_mark(repository: &dyn Repository) {
    derive_into(
        repository,
        "o1",
        vec![(
            inventory("lab"),
            Derived {
                devices: vec![device("a", "lab")],
                ..Derived::default()
            },
        )],
    );
    mark_lab(repository, "o2");
    let error = repository.derive("lab", &fail).unwrap_err();
    assert_eq!(error, StoreError("the derivation failed".into()));
    assert_eq!(all(repository), ["o1", "o2"]);
    assert_eq!(device_ids(repository), ["a"]);
    assert_eq!(repository.marked().unwrap(), ["lab"]);

    assert!(repository.derive("lab", &lab_devices(&["b"])).unwrap());
    assert_eq!(device_ids(repository), ["b"]);
    assert!(repository.marked().unwrap().is_empty());
}

// Verifies: API-subject-data-ends-after-absence
/// An append that commits while a derivation of its scope runs leaves its scope marked after it:
/// the adapter holds the mark from reading it to the commit of the derivation. The append runs on
/// a second thread while the derivation waits for it; an adapter that holds the mark makes the
/// append wait for the commit, and one that does not lets it commit first, and loses its mark.
pub fn an_append_while_a_derivation_runs_leaves_its_scope_marked(repository: &dyn Repository) {
    mark_lab(repository, "o1");
    let (appended, waited) = std::sync::mpsc::channel();
    std::thread::scope(|threads| {
        let derive = |_: &str, _: &dyn Stored| {
            let appended = appended.clone();
            threads.spawn(move || {
                mark_lab(repository, "o2");
                appended.send(()).unwrap();
            });
            // An adapter that holds the mark keeps the append waiting past this.
            let _ = waited.recv_timeout(Duration::from_millis(200));
            Ok(Vec::new())
        };
        assert!(repository.derive("lab", &derive).unwrap());
    });
    assert_eq!(all(repository), ["o1", "o2"]);
    assert_eq!(repository.marked().unwrap(), ["lab"]);
}

// Verifies: API-subject-data-ends-after-absence
/// A derivation that panics leaves the results and the mark as they were and the repository
/// usable: one bad derivation does not fail every later call, and the next one replaces them.
pub fn a_panicking_derivation_leaves_the_repository_usable(repository: &dyn Repository) {
    derive_into(
        repository,
        "o1",
        vec![(
            inventory("lab"),
            Derived {
                devices: vec![device("a", "lab")],
                ..Derived::default()
            },
        )],
    );
    mark_lab(repository, "o2");
    let unwound = catch_unwind(AssertUnwindSafe(|| repository.derive("lab", &panics)));
    assert!(unwound.is_err(), "the panic reaches the caller");
    assert_eq!(all(repository), ["o1", "o2"]);
    assert_eq!(device_ids(repository), ["a"]);
    assert_eq!(repository.marked().unwrap(), ["lab"]);

    mark_lab(repository, "o3");
    assert!(repository.derive("lab", &lab_devices(&["b"])).unwrap());
    assert_eq!(device_ids(repository), ["b"]);
    assert!(repository.marked().unwrap().is_empty());
}

/// The results a derivation of `lab` reads back for each derive scope, in the order of `targets`.
fn earlier_of(repository: &dyn Repository, targets: Vec<DeriveScope>) -> Vec<Derived> {
    let read = std::cell::RefCell::new(Vec::new());
    let derive = |_: &str, stored: &dyn Stored| -> Results {
        for target in &targets {
            read.borrow_mut().push(stored.derived(target)?);
        }
        Ok(Vec::new())
    };
    mark_lab(repository, &format!("read-{}", all(repository).len()));
    assert!(repository.derive("lab", &derive).unwrap());
    read.into_inner()
}

// Verifies: API-subject-data-ends-after-absence
/// A derivation reads the results the same module last committed for the same derive scope, every
/// field and the order of its devices, and nothing for a derive scope without results.
pub fn the_derivation_reads_the_results_last_committed(repository: &dyn Repository) {
    let other_module = DeriveScope {
        module: "topology".into(),
        scope: "lab".into(),
    };
    let lab = |devices| Derived {
        devices,
        ..Derived::default()
    };
    derive_into(
        repository,
        "o1",
        vec![
            (
                inventory("lab"),
                lab(vec![device("b", "lab"), device("a", "lab")]),
            ),
            (inventory("office"), lab(vec![device("c", "office")])),
            (other_module.clone(), lab(vec![device("t", "lab")])),
        ],
    );
    derive_into(
        repository,
        "o2",
        vec![(
            inventory("lab"),
            lab(vec![device("z", "lab"), device("y", "lab")]),
        )],
    );
    let read = earlier_of(
        repository,
        vec![inventory("lab"), other_module, inventory("nowhere")],
    );
    assert_eq!(
        read,
        [
            lab(vec![device("z", "lab"), device("y", "lab")]),
            lab(vec![device("t", "lab")]),
            Derived::default(),
        ]
    );
}

// Verifies: API-subject-data-ends-after-absence
/// A unit of work that fails, or whose derivation panics, leaves the earlier results as they were
/// for the next derivation.
pub fn a_failed_unit_of_work_leaves_the_earlier_results_as_they_were(repository: &dyn Repository) {
    let committed = Derived {
        devices: vec![device("a", "lab")],
        ..Derived::default()
    };
    derive_into(
        repository,
        "o1",
        vec![(inventory("lab"), committed.clone())],
    );
    mark_lab(repository, "o2");
    let fails_after_reading = |_: &str, stored: &dyn Stored| -> Results {
        stored.derived(&inventory("lab"))?;
        Err(StoreError("the derivation failed".into()))
    };
    assert!(repository.derive("lab", &fails_after_reading).is_err());
    let unwound = catch_unwind(AssertUnwindSafe(|| repository.derive("lab", &panics)));
    assert!(unwound.is_err(), "the panic reaches the caller");
    assert_eq!(earlier_of(repository, vec![inventory("lab")]), [committed]);
}

// Verifies: API-neighbours-end-at-their-endpoint G-5 Q-3
/// A filter by an identifier finds the one device of that identifier, or the one that holds it as
/// an alias, and nothing for an identifier no device has had.
pub fn a_device_is_found_by_its_identifier_or_an_alias(repository: &dyn Repository) {
    let devices = vec![device("a", "lab"), device("b", "lab")];
    derive_into(
        repository,
        "o1",
        vec![(
            inventory("lab"),
            Derived {
                devices,
                ..Derived::default()
            },
        )],
    );
    let found = |id: &str| {
        let filter = DeviceFilter {
            id: Some(DeviceId(id.into())),
            ..DeviceFilter::default()
        };
        let page = repository.devices(&filter, Page::default()).unwrap();
        assert_eq!(page.total, page.items.len());
        page.items.into_iter().map(|d| d.id.0).collect::<Vec<_>>()
    };
    assert_eq!(found("a"), ["a"]);
    assert_eq!(found("b-was"), ["b"]);
    assert_eq!(found("a-before"), ["a"]);
    assert!(found("c").is_empty());
    let elsewhere = DeviceFilter {
        scope: Some("office".into()),
        id: Some(DeviceId("a-was".into())),
    };
    assert_eq!(
        repository
            .devices(&elsewhere, Page::default())
            .unwrap()
            .total,
        0
    );
}

/// One entry of a complete list of components of the subject at `192.0.2.10`, sent in `run`; an
/// empty `serial` gives the complete list with no entries, one observation of an empty payload.
fn listed(id: &str, run: &str, serial: &str) -> Observation {
    let payload = if serial.is_empty() {
        Vec::new()
    } else {
        Component {
            name: format!("Unit {serial}"),
            class: "chassis".into(),
            serial_number: serial.into(),
            ..Component::default()
        }
        .encode_to_vec()
    };
    Observation {
        source: Some(Source {
            run: run.into(),
            ..Source::default()
        }),
        complete: true,
        ..observation(id, Kind::of("inventory.component", 1), payload)
    }
}

// Verifies: G-17
/// A complete list that differs from the last complete list of its key is stored whole, also where
/// each of its entries equals one stored before.
pub fn a_complete_list_that_differs_is_stored_whole(repository: &dyn Repository) {
    let first = vec![listed("o1", "r1", "X"), listed("o2", "r1", "M")];
    let stored = repository.append(&batch(first)).unwrap();
    assert_eq!(stored.stored, ["o1", "o2"]);
    let shorter = repository
        .append(&batch(vec![listed("o3", "r2", "M")]))
        .unwrap();
    assert_eq!(shorter.stored, ["o3"]);
    assert_eq!(shorter.scopes, ["lab"]);
    let longer = vec![listed("o4", "r3", "M"), listed("o5", "r3", "X")];
    let stored = repository.append(&batch(longer)).unwrap();
    assert_eq!(stored.stored, ["o4", "o5"]);
}

// Verifies: G-17
/// A complete list equal to the last complete list of its key, in any order, is not stored, and
/// the change list of its batch is empty; after an incomplete entry of that key it is stored again.
pub fn an_unchanged_complete_list_is_not_stored_again(repository: &dyn Repository) {
    let first = vec![listed("o1", "r1", "X"), listed("o2", "r1", "M")];
    repository.append(&batch(first)).unwrap();
    let same = vec![listed("o3", "r2", "M"), listed("o4", "r2", "X")];
    let unchanged = repository.append(&batch(same)).unwrap();
    assert_eq!(unchanged, Changes::default());
    assert_eq!(all(repository), ["o1", "o2"]);

    let added = Observation {
        complete: false,
        ..listed("o5", "r3", "N")
    };
    let stored = repository.append(&batch(vec![added])).unwrap();
    assert_eq!(stored.stored, ["o5"]);
    let same = vec![listed("o6", "r4", "X"), listed("o7", "r4", "M")];
    let stored = repository.append(&batch(same)).unwrap();
    assert_eq!(stored.stored, ["o6", "o7"]);
}

// Verifies: G-17
/// A complete list with no entries after a stored complete list is stored, and the derivation
/// reads it as one complete observation of an empty payload; the same empty list again is not.
pub fn a_complete_list_with_no_entries_is_stored(repository: &dyn Repository) {
    let first = vec![listed("o1", "r1", "X"), listed("o2", "r1", "M")];
    repository.append(&batch(first)).unwrap();
    let derive = |_: &str, stored: &dyn Stored| {
        let last = stored.observations(&ObservationQuery::default())?.pop();
        let last = last.expect("the empty list is stored");
        assert_eq!(last.id, "o3");
        assert!(last.complete);
        assert!(last.payload.is_empty());
        Ok(Vec::new())
    };
    let empty = repository
        .append(&batch(vec![listed("o3", "r2", "")]))
        .unwrap();
    assert_eq!(empty.stored, ["o3"]);
    assert!(repository.derive("lab", &derive).unwrap());
    let again = repository
        .append(&batch(vec![listed("o4", "r3", "")]))
        .unwrap();
    assert_eq!(again, Changes::default());
}

/// The same entry as [`listed`], in a list not read to its end.
fn unlisted(id: &str, run: &str, serial: &str) -> Observation {
    Observation {
        complete: false,
        ..listed(id, run, serial)
    }
}

/// The observations stored in force, each list keyed by the repository's key: scope, subject,
/// and kind (API-subject-data-ends-after-absence §28, §29).
fn in_force(repository: &dyn Repository) -> Vec<String> {
    let stored = repository
        .observations(&ObservationQuery::default())
        .unwrap();
    core_model::lists::in_force(stored, |o| {
        let mut subject: Vec<_> = o.subject.iter().map(|i| (&i.kind, &i.value)).collect();
        subject.sort();
        let subject: Vec<_> = subject
            .into_iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        (
            (
                o.scope.clone(),
                subject,
                o.kind.clone().map(|k| (k.name, k.version)),
            ),
            o,
        )
    })
    .into_iter()
    .map(|o| o.id)
    .collect()
}

// Verifies: API-subject-data-ends-after-absence
/// Two runs of one key whose complete lists interleave in one batch take their places by their
/// first entries. The later list, equal to the earlier in another order, is not stored; of two
/// that differ, only the later is stored, as the earlier is not in force after the batch.
pub fn two_interleaved_runs_of_one_key_keep_the_lists_in_force(repository: &dyn Repository) {
    repository
        .append(&batch(vec![listed("o1", "r0", "X")]))
        .unwrap();
    let interleaved = vec![
        listed("o2", "r1", "A"),
        listed("o3", "r2", "M"),
        listed("o4", "r1", "M"),
        listed("o5", "r2", "A"),
    ];
    let stored = repository.append(&batch(interleaved)).unwrap();
    assert_eq!(stored.stored, ["o2", "o4"]);
    assert_eq!(in_force(repository), ["o2", "o4"]);

    let differing = vec![
        listed("o6", "r3", "Y"),
        listed("o7", "r4", "Z"),
        listed("o8", "r3", "M"),
    ];
    let stored = repository.append(&batch(differing)).unwrap();
    assert_eq!(stored.stored, ["o7"]);
    assert_eq!(in_force(repository), ["o7"]);
}

// Verifies: API-subject-data-ends-after-absence
/// An incomplete list sent again unchanged after the last complete list of its key stores
/// nothing, nor does an incomplete entry equal to an entry of that complete list; a new entry is
/// stored alone.
pub fn an_incomplete_list_sent_again_unchanged_stores_nothing(repository: &dyn Repository) {
    repository
        .append(&batch(vec![listed("o1", "r1", "X")]))
        .unwrap();
    let cut = vec![unlisted("o2", "r2", "N"), unlisted("o3", "r2", "P")];
    let stored = repository.append(&batch(cut)).unwrap();
    assert_eq!(stored.stored, ["o2", "o3"]);
    let again = vec![unlisted("o4", "r3", "N"), unlisted("o5", "r3", "P")];
    assert_eq!(
        repository.append(&batch(again)).unwrap(),
        Changes::default()
    );
    let known = vec![unlisted("o6", "r4", "X"), unlisted("o7", "r4", "Q")];
    let stored = repository.append(&batch(known)).unwrap();
    assert_eq!(stored.stored, ["o7"]);
    assert_eq!(in_force(repository), ["o1", "o2", "o3", "o7"]);
}

// Verifies: API-subject-data-ends-after-absence
/// A list with a complete and an incomplete entry is incomplete. It is stored whole where it adds
/// an entry, so that it stays incomplete, and not at all where it adds none.
pub fn a_list_with_one_incomplete_entry_is_stored_whole_or_not_at_all(repository: &dyn Repository) {
    repository
        .append(&batch(vec![listed("o1", "r1", "X")]))
        .unwrap();
    repository
        .append(&batch(vec![unlisted("o2", "r2", "N")]))
        .unwrap();
    let mixed = vec![listed("o3", "r3", "Y"), unlisted("o4", "r3", "N")];
    let stored = repository.append(&batch(mixed)).unwrap();
    assert_eq!(stored.stored, ["o3", "o4"]);
    assert_eq!(in_force(repository), ["o1", "o2", "o3", "o4"]);
    let known = vec![listed("o5", "r4", "Y"), unlisted("o6", "r4", "X")];
    assert_eq!(
        repository.append(&batch(known)).unwrap(),
        Changes::default()
    );
}

/// The time a case of pruning sets its clock to first, in milliseconds since the Unix epoch.
const T0: i64 = 1_766_400_000_000;

/// A day, in milliseconds as the clock of a case takes it.
const DAY_MS: i64 = 86_400_000;

/// A day, as a prune takes a retention.
const DAY: Duration = Duration::from_secs(86_400);

/// Derives `scope` by a derivation that returns no result, which removes its mark.
fn unmark(repository: &dyn Repository, scope: &str) {
    let nothing = |_: &str, _: &dyn Stored| Ok(Vec::new());
    repository.derive(scope, &nothing).unwrap();
}

/// The failure list of one query of `address` in `run`, under the address alone: a complete list
/// of one `collect.failure/1`, whose payload the repository does not read.
fn failure_of(id: &str, run: &str, address: &str) -> Observation {
    let (name, version) = core_model::kinds::FAILURE;
    Observation {
        source: Some(Source {
            run: run.into(),
            ..Source::default()
        }),
        subject: vec![Identifier::of("address", address)],
        complete: true,
        ..observation(id, Kind::of(name, version), Vec::new())
    }
}

// Verifies: API-subject-data-ends-after-absence
/// A prune within the retention after the last answer of each subject keeps the lists in force of
/// each key, however old: the last complete list whole, an incomplete entry stored after it, every
/// list of a key with no complete list, and the later of two complete lists interleaved in one
/// batch, of which the repository stored the later alone. Each subject answers again a day after
/// its lists, in entries unchanged, which store nothing; the prune a day later, at a retention of
/// a day, finds the lists older than the retention, keeps them, and marks no scope.
pub fn pruning_keeps_the_lists_in_force(
    repository: &dyn Repository,
    clock: &SetClock,
    prune: &dyn Fn(Duration) -> Result<usize, StoreError>,
) {
    let kept = |subject: &str, mut observation: Observation| {
        observation.subject = vec![Identifier::of("address", subject)];
        observation
    };
    clock.set(T0);
    let lists = vec![
        listed("o1", "r1", "X"),
        kept("192.0.2.20", listed("o2", "r1", "A")),
    ];
    repository.append(&batch(lists)).unwrap();
    let lists = vec![
        listed("o3", "r2", "X"),
        listed("o4", "r2", "M"),
        kept("192.0.2.20", listed("o5", "r2", "B")),
        kept("192.0.2.20", listed("o6", "r3", "C")),
        kept("192.0.2.20", listed("o7", "r2", "D")),
    ];
    repository.append(&batch(lists)).unwrap();
    repository
        .append(&batch(vec![unlisted("o8", "r4", "N")]))
        .unwrap();
    for cut in [
        kept("192.0.2.30", unlisted("o9", "r5", "P")),
        kept("192.0.2.30", unlisted("o10", "r6", "Q")),
    ] {
        repository.append(&batch(vec![cut])).unwrap();
    }
    let before = in_force(repository);
    assert_eq!(before, ["o3", "o4", "o6", "o8", "o9", "o10"]);
    clock.set(T0 + DAY_MS);
    let again = vec![
        unlisted("a1", "r7", "X"),
        kept("192.0.2.20", listed("a2", "r7", "C")),
        kept("192.0.2.30", unlisted("a3", "r7", "P")),
    ];
    assert_eq!(
        repository.append(&batch(again)).unwrap(),
        Changes::default()
    );
    unmark(repository, "lab");
    clock.set(T0 + 2 * DAY_MS);
    let pruned = prune(DAY).unwrap();
    assert_eq!(in_force(repository), before);
    assert_eq!(all(repository), before, "{pruned} pruned");
    assert!(repository.marked().unwrap().is_empty(), "{pruned} pruned");
}

/// The merge by hand `c1` of the address `192.0.2.10` with `192.0.2.99`, stored as the REST
/// adapter stores a correction: one observation of `inventory.correction/1`, a complete list of
/// one, whose subject holds the identifiers of both sides, the side that sorts first first.
fn merge_by_hand() -> Observation {
    let id = "c1";
    let held = Identifier::of("address", "192.0.2.10");
    let other = Identifier::of("address", "192.0.2.99");
    let payload = Correction {
        action: Action::Merge.into(),
        first: vec![held.clone()],
        second: vec![other.clone()],
        ..Correction::default()
    };
    let (name, version) = core_model::kinds::CORRECTION;
    Observation {
        source: Some(Source {
            adapter: "rest".into(),
            run: id.into(),
            ..Source::default()
        }),
        subject: vec![held, other],
        complete: true,
        ..observation(id, Kind::of(name, version), payload.encode_to_vec())
    }
}

// Verifies: API-subject-data-ends-after-absence
/// A merge by hand whose other side nothing holds yet outlasts pruning past the retention: it is
/// the latest state of its subject and kind (API-subject-data-ends-after-absence §8), so the
/// derivation reads it
/// once a sighting of the other side is stored. The side it holds answers again, unchanged,
/// within the retention, so that its subject does not end.
pub fn pruning_keeps_a_merge_by_hand_that_waits_for_its_other_side(
    repository: &dyn Repository,
    clock: &SetClock,
    prune: &dyn Fn(Duration) -> Result<usize, StoreError>,
) {
    clock.set(T0);
    let held = reachable("o1", "192.0.2.10");
    let merge = merge_by_hand();
    repository
        .append(&batch(vec![held, merge.clone()]))
        .unwrap();
    clock.set(T0 + 2 * DAY_MS);
    let again = repository
        .append(&batch(vec![reachable("a1", "192.0.2.10")]))
        .unwrap();
    assert_eq!(again, Changes::default());
    let pruned = prune(DAY).unwrap();
    let mut other = reachable("o2", "192.0.2.99");
    other.subject = vec![Identifier::of("address", "192.0.2.99")];
    repository.append(&batch(vec![other])).unwrap();
    let derive = |_: &str, stored: &dyn Stored| {
        let read = stored.observations(&ObservationQuery::default())?;
        let ids: Vec<_> = read.iter().map(|o| o.id.as_str()).collect();
        assert_eq!(ids, ["o1", "c1", "o2"], "{pruned} pruned");
        assert_eq!(read[1].kind, merge.kind);
        assert_eq!(read[1].payload, merge.payload);
        Ok(Vec::new())
    };
    assert!(repository.derive("lab", &derive).unwrap());
}

// Verifies: API-subject-data-ends-after-absence
/// A batch that holds an answer of a subject sets the subject's last answer to the batch's stamp,
/// also where it stores nothing, as its state is unchanged: a prune at exactly the retention after
/// that stamp keeps the subject, and one a millisecond later ends it, though its observation is
/// older than the retention at both.
pub fn a_batch_that_shows_an_answer_sets_the_last_answer_also_where_it_stores_nothing(
    repository: &dyn Repository,
    clock: &SetClock,
    prune: &dyn Fn(Duration) -> Result<usize, StoreError>,
) {
    clock.set(T0);
    repository
        .append(&batch(vec![reachable("o1", "192.0.2.10")]))
        .unwrap();
    unmark(repository, "lab");
    clock.set(T0 + 10 * DAY_MS);
    let again = repository
        .append(&batch(vec![reachable("o2", "192.0.2.10")]))
        .unwrap();
    assert_eq!(again, Changes::default());

    clock.set(T0 + 15 * DAY_MS);
    prune(5 * DAY).unwrap();
    assert_eq!(
        all(repository),
        ["o1"],
        "the last answer is older than the batch"
    );
    assert!(repository.marked().unwrap().is_empty());
    clock.set(T0 + 15 * DAY_MS + 1);
    prune(5 * DAY).unwrap();
    assert!(
        all(repository).is_empty(),
        "the last answer is later than the batch"
    );
    assert_eq!(repository.marked().unwrap(), ["lab"]);
}

// Verifies: API-subject-data-ends-after-absence
/// A batch that holds the failures of a subject alone leaves its last answer as it was, so the
/// subject ends by its earlier answer, its failure list with it. A failure list beside an answer
/// whose subject holds every identifier of the list's subject, as a query that answered sends it,
/// moves the last answer of the list's subject, also where the batch stores nothing.
pub fn failures_show_an_answer_only_beside_an_answer_of_their_subject(
    repository: &dyn Repository,
    clock: &SetClock,
    prune: &dyn Fn(Duration) -> Result<usize, StoreError>,
) {
    let answered = |id: &str| Observation {
        subject: vec![
            Identifier::of("address", "192.0.2.11"),
            Identifier::of("engine", "engine-1"),
        ],
        ..reachable(id, "192.0.2.11")
    };
    clock.set(T0);
    let first = vec![
        reachable("o1", "192.0.2.10"),
        answered("o2"),
        failure_of("f1", "r1", "192.0.2.11"),
    ];
    repository.append(&batch(first)).unwrap();
    clock.set(T0 + 10 * DAY_MS);
    let second = vec![
        failure_of("f2", "r2", "192.0.2.10"),
        answered("o3"),
        failure_of("f3", "r2", "192.0.2.11"),
    ];
    let stored = repository.append(&batch(second)).unwrap();
    assert_eq!(stored.stored, ["f2"]);
    unmark(repository, "lab");

    clock.set(T0 + 15 * DAY_MS);
    prune(5 * DAY).unwrap();
    assert_eq!(all(repository), ["o2", "f1"]);
    assert_eq!(repository.marked().unwrap(), ["lab"]);
}

// Verifies: API-subject-data-ends-after-absence
/// A prune past the retention after a subject's last answer deletes every observation of the
/// subject in its scope, of every kind, and marks that scope alone; the same subject in another
/// scope, which answered within the retention, stays. Its last answer goes too: a failure list of
/// it stored after the end counts from its own stamp, and outlasts a prune past the retention
/// after the last answer that went.
pub fn a_prune_past_the_retention_after_the_last_answer_ends_the_subject(
    repository: &dyn Repository,
    clock: &SetClock,
    prune: &dyn Fn(Duration) -> Result<usize, StoreError>,
) {
    let office = |id: &str| Observation {
        scope: "office".into(),
        ..reachable(id, "192.0.2.10")
    };
    clock.set(T0);
    let lab = vec![
        reachable("o1", "192.0.2.10"),
        listed("o2", "r1", "X"),
        listed("o3", "r1", "M"),
        office("o4"),
    ];
    repository.append(&batch(lab)).unwrap();
    clock.set(T0 + 3 * DAY_MS);
    let again = repository.append(&batch(vec![office("o5")])).unwrap();
    assert_eq!(again, Changes::default());
    unmark(repository, "lab");
    unmark(repository, "office");

    clock.set(T0 + 5 * DAY_MS + 1);
    let pruned = prune(5 * DAY).unwrap();
    assert_eq!(all(repository), ["o4"], "{pruned} pruned");
    assert_eq!(repository.marked().unwrap(), ["lab"]);
    unmark(repository, "lab");

    clock.set(T0 + 6 * DAY_MS);
    let failed = vec![failure_of("f1", "r2", "192.0.2.10")];
    assert_eq!(repository.append(&batch(failed)).unwrap().stored, ["f1"]);
    unmark(repository, "lab");
    clock.set(T0 + 8 * DAY_MS);
    prune(5 * DAY).unwrap();
    assert_eq!(all(repository), ["o4", "f1"]);
    assert!(repository.marked().unwrap().is_empty());
}

// Verifies: API-subject-data-ends-after-absence
/// A correction by hand stored longer ago than the retention, the only observation of its
/// subject, outlasts the prune, and the prune marks no scope: a subject of corrections by hand
/// alone has no end.
pub fn a_correction_by_hand_alone_outlasts_the_prune_and_marks_nothing(
    repository: &dyn Repository,
    clock: &SetClock,
    prune: &dyn Fn(Duration) -> Result<usize, StoreError>,
) {
    clock.set(T0);
    repository.append(&batch(vec![merge_by_hand()])).unwrap();
    unmark(repository, "lab");
    clock.set(T0 + 100 * DAY_MS);
    prune(5 * DAY).unwrap();
    assert_eq!(all(repository), ["c1"]);
    assert!(repository.marked().unwrap().is_empty());
}

/// The link `l1` set by hand between interface 1 of `device-a` and interface 2 of `device-b`,
/// stored as the REST adapter stores it: one observation of `topology.correction/1`, a complete
/// list of one, whose subject holds both ends, each as its device and its interface.
fn link_by_hand() -> Observation {
    let id = "l1";
    let end = |device: &str, interface: u32| LinkEnd {
        device: device.into(),
        port: Some(LinkPort {
            interface,
            ..LinkPort::default()
        }),
        ..LinkEnd::default()
    };
    let payload = LinkCorrection {
        action: LinkAction::Set.into(),
        first: Some(end("device-a", 1)),
        second: Some(end("device-b", 2)),
    };
    let (name, version) = core_model::kinds::LINK_CORRECTION;
    Observation {
        source: Some(Source {
            adapter: "rest".into(),
            run: id.into(),
            ..Source::default()
        }),
        subject: vec![
            Identifier::of("device", "device-a"),
            Identifier::of("interface", "1"),
            Identifier::of("device", "device-b"),
            Identifier::of("interface", "2"),
        ],
        complete: true,
        ..observation(id, Kind::of(name, version), payload.encode_to_vec())
    }
}

// Verifies: API-subject-data-ends-after-absence ARC-hand-set-links-are-corrections
/// A link set by hand is a correction by hand: stored longer ago than the retention, the only
/// observation of its subject, it outlasts the prune, and the prune marks no scope. It is stored
/// as a correction by hand, which no end deletes.
pub fn a_link_set_by_hand_alone_outlasts_the_prune_and_marks_nothing(
    repository: &dyn Repository,
    clock: &SetClock,
    prune: &dyn Fn(Duration) -> Result<usize, StoreError>,
) {
    clock.set(T0);
    repository.append(&batch(vec![link_by_hand()])).unwrap();
    unmark(repository, "lab");
    clock.set(T0 + 100 * DAY_MS);
    let pruned = prune(5 * DAY).unwrap();
    assert_eq!(all(repository), ["l1"], "{pruned} pruned");
    assert!(repository.marked().unwrap().is_empty());
}

// Verifies: API-subject-data-ends-after-absence ARC-hand-set-links-are-corrections
/// A correction by hand shows no answer, also under the key of a subject that answered: a merge
/// and a link set by hand, each stored within the retention under the subject of o1, leave its
/// last answer as it was. The prune past the retention after that answer ends o1 alone.
pub fn a_correction_by_hand_shows_no_answer_of_the_subject_it_is_stored_under(
    repository: &dyn Repository,
    clock: &SetClock,
    prune: &dyn Fn(Duration) -> Result<usize, StoreError>,
) {
    let under_o1 = |by_hand: Observation| Observation {
        subject: vec![Identifier::of("address", "192.0.2.10")],
        ..by_hand
    };
    clock.set(T0);
    let o1 = reachable("o1", "192.0.2.10");
    repository.append(&batch(vec![o1])).unwrap();
    clock.set(T0 + 3 * DAY_MS);
    let merge = under_o1(merge_by_hand());
    repository.append(&batch(vec![merge])).unwrap();
    let link = under_o1(link_by_hand());
    repository.append(&batch(vec![link])).unwrap();
    unmark(repository, "lab");
    clock.set(T0 + 5 * DAY_MS + 1);
    let pruned = prune(5 * DAY).unwrap();
    assert_eq!(all(repository), ["c1", "l1"], "{pruned} pruned");
    assert_eq!(repository.marked().unwrap(), ["lab"]);
}

fn topology_of(scope: &str) -> DeriveScope {
    DeriveScope {
        module: "topology".into(),
        scope: scope.into(),
    }
}

fn known(id: &str) -> EndDevice {
    EndDevice::Known(DeviceId(id.into()))
}

fn at(device: EndDevice, interface: Option<u32>, name: &str) -> End {
    End {
        device,
        port: PortRef {
            interface,
            name: name.into(),
        },
    }
}

/// A topology of devices whose identifiers start with `prefix`, with every field set: a confirmed
/// link with a port hint, a one-sided link to a placeholder at a port of no interface, a link in
/// each other state, one set by hand among them, a placeholder, a shared and a plain port, and a
/// loop hint. It holds no location and no move, which [`moves`] gives. An adapter's own tests may
/// store it too.
#[must_use]
pub fn topology(prefix: &str) -> Topology {
    let a = || known(&format!("{prefix}a"));
    let b = || known(&format!("{prefix}b"));
    let placeholder = || EndDevice::Placeholder(format!("chassis-id:{prefix}p"));
    let link = |ends, state, evidence: &[&str]| Link {
        ends,
        state,
        evidence: evidence.iter().map(|&e| e.into()).collect(),
        port_hints: Vec::new(),
    };
    let mut confirmed = link(
        [at(a(), Some(1), "ge1"), at(b(), Some(2), "ge2")],
        State::Confirmed,
        &["o1", "o2"],
    );
    confirmed.port_hints = vec![
        PortHint {
            device: DeviceId(format!("{prefix}b")),
            name: "port 2".into(),
        },
        PortHint {
            device: DeviceId(format!("{prefix}a")),
            name: "port 1".into(),
        },
    ];
    Topology {
        links: vec![
            confirmed,
            link(
                [at(a(), Some(2), "ge2"), at(placeholder(), None, "Gi0/1")],
                State::OneSided,
                &["o3"],
            ),
            link(
                [at(b(), Some(1), "ge1"), at(a(), Some(3), "ge3")],
                State::Conflict,
                &["o4"],
            ),
            link(
                [at(b(), Some(3), "ge3"), at(a(), Some(4), "ge4")],
                State::Stale,
                &[],
            ),
            link(
                [at(a(), Some(5), "ge5"), at(placeholder(), None, "Gi0/2")],
                State::ByHand,
                &["o5", "o6"],
            ),
        ],
        placeholders: vec![Placeholder {
            id: format!("chassis-id:{prefix}p"),
            identifiers: vec![
                Identifier::of("chassis-id", &format!("{prefix}p")),
                Identifier::of("address", "192.0.2.99"),
            ],
        }],
        ports: vec![
            Port {
                device: DeviceId(format!("{prefix}a")),
                port: PortRef {
                    interface: Some(1),
                    name: "ge1".into(),
                },
                description: "uplink".into(),
                shared: true,
            },
            Port {
                device: DeviceId(format!("{prefix}b")),
                port: PortRef {
                    interface: None,
                    name: "port 7".into(),
                },
                description: String::new(),
                shared: false,
            },
        ],
        loops: vec![Loop {
            device: DeviceId(format!("{prefix}a")),
            ports: [
                PortRef {
                    interface: Some(5),
                    name: "ge5".into(),
                },
                PortRef {
                    interface: None,
                    name: "ge6".into(),
                },
            ],
            evidence: vec!["o5".into(), "o6".into()],
        }],
        ..Topology::default()
    }
}

fn links_of(repository: &dyn Repository, filter: &LinkFilter, page: Page) -> (Vec<Link>, usize) {
    let listed = repository.links(filter, page).unwrap();
    (
        listed.items.into_iter().map(|scoped| scoped.link).collect(),
        listed.total,
    )
}

/// The scope of each link the filter lists, in order.
fn scopes_of(repository: &dyn Repository, filter: &LinkFilter) -> Vec<String> {
    let listed = repository.links(filter, Page::default()).unwrap();
    listed
        .items
        .into_iter()
        .map(|scoped| scoped.scope)
        .collect()
}

// Verifies: ARC-topology-derives-after-the-inventory API-subject-data-ends-after-absence
// Verifies: ARC-hand-set-links-are-corrections
/// A derived topology comes back as it was derived, every field and the order of every list, read
/// by the next derivation and listed by the port; a derivation that replaces it leaves only its
/// own links listed.
pub fn a_topology_comes_back_with_every_field(repository: &dyn Repository) {
    let full = topology("");
    let derived = Derived {
        devices: vec![device("a", "lab")],
        topology: full.clone(),
    };
    derive_into(
        repository,
        "o1",
        vec![(topology_of("lab"), derived.clone())],
    );
    assert_eq!(earlier_of(repository, vec![topology_of("lab")]), [derived]);
    let all = LinkFilter::default();
    assert_eq!(
        links_of(repository, &all, Page::default()),
        (full.links.clone(), 5)
    );

    let fewer = Topology {
        links: vec![full.links[2].clone()],
        ..Topology::default()
    };
    let replaced = Derived {
        topology: fewer.clone(),
        ..Derived::default()
    };
    derive_into(
        repository,
        "o2",
        vec![(topology_of("lab"), replaced.clone())],
    );
    assert_eq!(earlier_of(repository, vec![topology_of("lab")]), [replaced]);
    assert_eq!(
        links_of(repository, &all, Page::default()),
        (fewer.links, 1)
    );
}

// Verifies: ARC-topology-derives-after-the-inventory
/// Links are listed by their scope, then in the order derived, one page at a time with the size of
/// the whole list; a filter takes a scope and a device or placeholder at either end.
pub fn links_are_listed_by_scope_and_by_an_end(repository: &dyn Repository) {
    let lab = topology("");
    let office = topology("x");
    let derived = |topology| Derived {
        topology,
        ..Derived::default()
    };
    derive_into(
        repository,
        "o1",
        vec![
            (topology_of("office"), derived(office.clone())),
            (topology_of("lab"), derived(lab.clone())),
        ],
    );
    let every: Vec<Link> = [lab.links.clone(), office.links.clone()].concat();
    let all = LinkFilter::default();
    assert_eq!(
        links_of(repository, &all, Page::default()),
        (every.clone(), 10)
    );
    let page = Page {
        offset: 3,
        limit: 2,
    };
    assert_eq!(links_of(repository, &all, page), (every[3..5].to_vec(), 10));

    let in_office = LinkFilter {
        scope: Some("office".into()),
        ..LinkFilter::default()
    };
    assert_eq!(
        links_of(repository, &in_office, Page::default()),
        (office.links.clone(), 5)
    );
    let at_b = LinkFilter {
        end: Some(known("b")),
        ..LinkFilter::default()
    };
    assert_eq!(
        scopes_of(repository, &all),
        [["lab"; 5], ["office"; 5]].concat()
    );
    assert_eq!(
        links_of(repository, &at_b, Page::default()),
        (
            vec![
                lab.links[0].clone(),
                lab.links[2].clone(),
                lab.links[3].clone()
            ],
            3
        )
    );
    assert_eq!(scopes_of(repository, &at_b), ["lab"; 3]);
    let at_placeholder = LinkFilter {
        scope: Some("office".into()),
        end: Some(EndDevice::Placeholder("chassis-id:xp".into())),
    };
    assert_eq!(
        links_of(repository, &at_placeholder, Page::default()),
        (vec![office.links[1].clone(), office.links[4].clone()], 2)
    );
    let elsewhere = LinkFilter {
        scope: Some("lab".into()),
        end: Some(known("xa")),
    };
    assert_eq!(
        links_of(repository, &elsewhere, Page::default()),
        (Vec::new(), 0)
    );
}

/// The place of an endpoint at the interface `ge<interface>` of the switch.
fn place(switch: &str, interface: u32, vlan: Option<u32>, addresses: &[&str]) -> Place {
    Place {
        switch: DeviceId(switch.into()),
        port: PortRef {
            interface: Some(interface),
            name: format!("ge{interface}"),
        },
        vlan,
        addresses: addresses.iter().map(|&a| a.into()).collect(),
    }
}

/// A latest location of the device at the place, placed or left, with no stamp.
fn location_at(device: &str, place: Place, placed: bool) -> Location {
    Location {
        device: DeviceId(device.into()),
        place,
        first_seen_ms: 1_000,
        evidence: vec!["o7".into(), "o8".into()],
        placed,
        left_ms: None,
    }
}

/// The latest locations and moves of the endpoints `<prefix>e` and `<prefix>f` at the switch
/// `<prefix>a`, with every field set, each location placed. An adapter's own tests may store
/// them too.
#[must_use]
pub fn moves(prefix: &str) -> Topology {
    let a = format!("{prefix}a");
    let e = format!("{prefix}e");
    let f = format!("{prefix}f");
    let moved = |device: &str, before, after, at_ms| Move {
        device: DeviceId(device.into()),
        before,
        after,
        at_ms,
        evidence: vec!["o9".into(), "o10".into()],
    };
    Topology {
        locations: vec![
            location_at(
                &e,
                place(&a, 6, Some(20), &["192.0.2.41", "2001:db8::41"]),
                true,
            ),
            location_at(&f, place(&a, 3, None, &[]), true),
        ],
        moves: vec![
            moved(
                &e,
                place(&a, 5, Some(10), &[]),
                place(&a, 6, Some(20), &["192.0.2.41"]),
                2_000,
            ),
            moved(&f, place(&a, 2, None, &[]), place(&a, 3, None, &[]), 3_000),
            moved(
                &e,
                place(&a, 6, Some(20), &["192.0.2.41"]),
                place(&a, 6, Some(20), &["192.0.2.41", "2001:db8::41"]),
                4_000,
            ),
        ],
        ..Topology::default()
    }
}

fn locations_of(
    repository: &dyn Repository,
    filter: &LocationFilter,
    page: Page,
) -> Listed<Location> {
    let listed = repository.locations(filter, page).unwrap();
    (
        listed
            .items
            .into_iter()
            .map(|scoped| (scoped.scope, scoped.location))
            .collect(),
        listed.total,
    )
}

fn moves_of(repository: &dyn Repository, filter: &LocationFilter, page: Page) -> Listed<Move> {
    let listed = repository.moves(filter, page).unwrap();
    (
        listed
            .items
            .into_iter()
            .map(|scoped| (scoped.scope, scoped.moved))
            .collect(),
        listed.total,
    )
}

/// Items of a page, each with its scope, and the size of the whole list.
type Listed<T> = (Vec<(String, T)>, usize);

/// Each item with the scope given.
fn in_scope<T: Clone>(scope: &str, items: &[T]) -> Vec<(String, T)> {
    items
        .iter()
        .map(|i| (scope.to_owned(), i.clone()))
        .collect()
}

// Verifies: ARC-moves-kept-by-the-topology G-7
/// Latest locations and moves come back as derived, every field and the order of each list, read
/// by the next derivation; they are listed by their scope, then in the order derived, one page at a
/// time with the size of the whole list, and a filter takes a scope and a device. A derivation
/// that replaces them leaves only its own listed.
pub fn locations_and_moves_are_stored_and_listed(repository: &dyn Repository) {
    let lab = moves("");
    let office = moves("x");
    let derived = |topology| Derived {
        topology,
        ..Derived::default()
    };
    derive_into(
        repository,
        "o1",
        vec![
            (topology_of("office"), derived(office.clone())),
            (topology_of("lab"), derived(lab.clone())),
        ],
    );
    assert_eq!(
        earlier_of(repository, vec![topology_of("lab")]),
        [derived(lab.clone())]
    );
    let both = |filter: &LocationFilter, page: Page| {
        (
            locations_of(repository, filter, page),
            moves_of(repository, filter, page),
        )
    };

    let all = LocationFilter::default();
    let locations = [
        in_scope("lab", &lab.locations),
        in_scope("office", &office.locations),
    ]
    .concat();
    let every_move = [
        in_scope("lab", &lab.moves),
        in_scope("office", &office.moves),
    ]
    .concat();
    assert_eq!(
        both(&all, Page::default()),
        ((locations.clone(), 4), (every_move.clone(), 6))
    );
    let page = Page {
        offset: 1,
        limit: 2,
    };
    assert_eq!(
        both(&all, page),
        (
            (locations[1..3].to_vec(), 4),
            (every_move[1..3].to_vec(), 6)
        )
    );
    let in_office = LocationFilter {
        scope: Some("office".into()),
        ..LocationFilter::default()
    };
    assert_eq!(
        both(&in_office, Page::default()),
        (
            (in_scope("office", &office.locations), 2),
            (in_scope("office", &office.moves), 3)
        )
    );
    let of_e = LocationFilter {
        device: Some(DeviceId("e".into())),
        ..LocationFilter::default()
    };
    let moves_of_e = [lab.moves[0].clone(), lab.moves[2].clone()];
    assert_eq!(
        both(&of_e, Page::default()),
        (
            (in_scope("lab", &lab.locations[..1]), 1),
            (in_scope("lab", &moves_of_e), 2)
        )
    );
    let elsewhere = LocationFilter {
        scope: Some("office".into()),
        device: Some(DeviceId("e".into())),
    };
    assert_eq!(
        both(&elsewhere, Page::default()),
        ((Vec::new(), 0), (Vec::new(), 0))
    );
    a_replacement_lists_only_its_own(repository, &lab);
}

/// A derivation that replaces the latest locations and moves of `lab` with fewer of them leaves
/// only its own listed in `lab`.
fn a_replacement_lists_only_its_own(repository: &dyn Repository, lab: &Topology) {
    let fewer = Topology {
        locations: lab.locations[1..].to_vec(),
        moves: lab.moves[..1].to_vec(),
        ..Topology::default()
    };
    let derived = Derived {
        topology: fewer.clone(),
        ..Derived::default()
    };
    derive_into(repository, "o2", vec![(topology_of("lab"), derived)]);
    let in_lab = LocationFilter {
        scope: Some("lab".into()),
        ..LocationFilter::default()
    };
    assert_eq!(
        locations_of(repository, &in_lab, Page::default()),
        (in_scope("lab", &fewer.locations), 1)
    );
    assert_eq!(
        moves_of(repository, &in_lab, Page::default()),
        (in_scope("lab", &fewer.moves), 1)
    );
}

// Verifies: ARC-moves-kept-by-the-topology G-7
/// A latest location first stored as left takes the time of the repository's clock as its stamp,
/// and keeps it while it is stored as left again; stored as placed, it has none, and stored as
/// left after that, it takes the time anew. The repository reads no stamp from the derivation.
pub fn a_latest_location_is_stamped_when_first_left(repository: &dyn Repository, clock: &SetClock) {
    let t1 = 1_766_400_000_000;
    let t2 = t1 + 3_600_000;
    let here = || place("a", 5, None, &[]);
    let store = |id: &str, location: Location| {
        let derived = Derived {
            topology: Topology {
                locations: vec![location],
                ..Topology::default()
            },
            ..Derived::default()
        };
        derive_into(repository, id, vec![(topology_of("lab"), derived)]);
        let read = earlier_of(repository, vec![topology_of("lab")]);
        let stamps: Vec<Option<i64>> = read[0]
            .topology
            .locations
            .iter()
            .map(|l| l.left_ms)
            .collect();
        let (listed, _) = locations_of(repository, &LocationFilter::default(), Page::default());
        let listed: Vec<Option<i64>> = listed.iter().map(|(_, l)| l.left_ms).collect();
        assert_eq!(stamps, listed);
        stamps
    };
    let left = || location_at("e", here(), false);

    clock.set(t1);
    assert_eq!(store("o1", left()), [Some(t1)]);
    clock.set(t2);
    assert_eq!(store("o2", left()), [Some(t1)]);
    let claims = Location {
        left_ms: Some(t2 + 1),
        ..left()
    };
    assert_eq!(store("o3", claims), [Some(t1)]);
    let placed = Location {
        left_ms: Some(t1),
        ..location_at("e", here(), true)
    };
    assert_eq!(store("o4", placed), [None]);
    assert_eq!(store("o5", left()), [Some(t2)]);
    // The latest location of another device takes no stamp of `e`.
    clock.set(t2 + 1);
    assert_eq!(store("o6", location_at("f", here(), false)), [Some(t2 + 1)]);
}

/// One neighbour of the subject at `192.0.2.10` in a complete list of `run`, reported by
/// `protocol` and named by `chassis`.
fn neighbour(id: &str, run: &str, protocol: &str, chassis: &str) -> Observation {
    let payload = Neighbor {
        protocol: protocol.into(),
        chassis_id: chassis.into(),
        ..Neighbor::default()
    }
    .encode_to_vec();
    Observation {
        source: Some(Source {
            run: run.into(),
            ..Source::default()
        }),
        complete: true,
        ..observation(id, Kind::of("topology.neighbor", 1), payload)
    }
}

// Verifies: ARC-topology-derives-after-the-inventory G-17
/// The neighbours of one subject and run are one complete list of its key, whatever protocol each
/// names: where the entries of one protocol change, the list is stored whole, the unchanged entries
/// of the other protocol with it, and the repository reads no payload to tell them apart.
pub fn a_list_of_two_protocols_is_stored_whole(repository: &dyn Repository) {
    let first = vec![
        neighbour("o1", "r1", "proto-a", "n1"),
        neighbour("o2", "r1", "proto-b", "n2"),
    ];
    repository.append(&batch(first)).unwrap();
    let changed = vec![
        neighbour("o3", "r2", "proto-a", "n3"),
        neighbour("o4", "r2", "proto-b", "n2"),
    ];
    let stored = repository.append(&batch(changed)).unwrap();
    assert_eq!(stored.stored, ["o3", "o4"]);
    let same = vec![
        neighbour("o5", "r3", "proto-b", "n2"),
        neighbour("o6", "r3", "proto-a", "n3"),
    ];
    let unchanged = repository.append(&batch(same)).unwrap();
    assert_eq!(unchanged, Changes::default());
}

// Verifies: API-rest-on-axum-with-tokens
/// Each listed link names the scope it was derived in, and a filter by an end without a scope
/// matches that end in every scope (§11).
pub fn an_end_without_a_scope_matches_in_every_scope(repository: &dyn Repository) {
    let same = topology("");
    let derived = Derived {
        topology: same.clone(),
        ..Derived::default()
    };
    derive_into(
        repository,
        "o1",
        vec![
            (topology_of("office"), derived.clone()),
            (topology_of("lab"), derived),
        ],
    );
    let at_b = LinkFilter {
        end: Some(known("b")),
        ..LinkFilter::default()
    };
    let listed = repository.links(&at_b, Page::default()).unwrap();
    assert_eq!(listed.total, 6);
    let scoped: Vec<(String, Link)> = listed
        .items
        .into_iter()
        .map(|scoped| (scoped.scope, scoped.link))
        .collect();
    let expected: Vec<(String, Link)> = ["lab", "office"]
        .into_iter()
        .flat_map(|scope| [0, 2, 3].map(|i| (scope.to_owned(), same.links[i].clone())))
        .collect();
    assert_eq!(scoped, expected);
}

// Verifies: ARC-moves-kept-by-the-topology G-7
/// A filter by a device without a scope matches its latest locations and moves in every scope, and
/// none of another device; with a scope, it matches those of that scope alone. The device `e` is
/// in `lab` beside `f`, and in `branch` alone, at other times.
pub fn a_device_without_a_scope_matches_in_every_scope(repository: &dyn Repository) {
    let lab = moves("");
    let of_e = |topology: &Topology| Topology {
        locations: vec![topology.locations[0].clone()],
        moves: vec![topology.moves[0].clone(), topology.moves[2].clone()],
        ..Topology::default()
    };
    let mut branch = of_e(&lab);
    branch.locations[0].first_seen_ms = 5_000;
    branch.moves[1].at_ms = 6_000;
    let derived = |topology| Derived {
        topology,
        ..Derived::default()
    };
    derive_into(
        repository,
        "o1",
        vec![
            (topology_of("lab"), derived(lab.clone())),
            (topology_of("branch"), derived(branch.clone())),
        ],
    );
    let both = |scope: Option<&str>| {
        let filter = LocationFilter {
            scope: scope.map(Into::into),
            device: Some(DeviceId("e".into())),
        };
        (
            locations_of(repository, &filter, Page::default()),
            moves_of(repository, &filter, Page::default()),
        )
    };
    let lab_of_e = of_e(&lab);
    assert_eq!(
        both(None),
        (
            (
                [
                    in_scope("branch", &branch.locations),
                    in_scope("lab", &lab_of_e.locations)
                ]
                .concat(),
                2
            ),
            (
                [
                    in_scope("branch", &branch.moves),
                    in_scope("lab", &lab_of_e.moves)
                ]
                .concat(),
                4
            )
        )
    );
    for (scope, topology) in [("lab", &lab_of_e), ("branch", &branch)] {
        assert_eq!(
            both(Some(scope)),
            (
                (in_scope(scope, &topology.locations), 1),
                (in_scope(scope, &topology.moves), 2)
            ),
            "{scope}"
        );
    }
}

fn range(first: &str, last: &str) -> AddressRange {
    AddressRange::new(first.parse().unwrap(), last.parse().unwrap()).unwrap()
}

// Verifies: API-rest-on-axum-with-tokens
/// A scope is stored under its name with every field, listed by name, and replaced by a later
/// definition of the same name.
pub fn scopes_are_kept_by_name(repository: &dyn Repository) {
    assert_eq!(repository.scopes().unwrap(), []);
    let lab = Scope {
        name: Name::new("lab").unwrap(),
        ranges: vec![
            range("192.0.2.0", "192.0.2.255"),
            range("2001:db8::", "2001:db8::ff"),
        ],
        exclusions: vec![range("192.0.2.1", "192.0.2.1")],
        hop_limit: 2,
    };
    let campus = Scope {
        ranges: vec![range("10.0.0.0", "10.0.255.255")],
        ..Scope::named(Name::new("campus").unwrap())
    };
    repository.define_scope(&lab).unwrap();
    repository.define_scope(&campus).unwrap();
    assert_eq!(repository.scopes().unwrap(), [campus.clone(), lab]);

    let smaller = Scope {
        ranges: vec![range("192.0.2.0", "192.0.2.15")],
        ..Scope::named(Name::new("lab").unwrap())
    };
    repository.define_scope(&smaller).unwrap();
    assert_eq!(repository.scopes().unwrap(), [campus, smaller]);
}

/// The name of a token in these cases, which keeps the rule.
fn named(name: &str) -> Name {
    Name::new(name).unwrap()
}

fn token(name: &str, role: Role, byte: u8) -> Token {
    Token {
        name: named(name),
        role,
        hash: TokenHash([byte; 32]),
        revoked: false,
    }
}

// Verifies: API-rest-on-axum-with-tokens
/// A token is kept by the hash of its secret with its name and its role, found by that hash, and
/// listed by name; a second token of the same name or hash is refused (§6, §7).
pub fn a_token_is_kept_by_its_hash(tokens: &dyn Tokens) {
    let admin = token("admin", Role::Administer, 1);
    let reader = token("dashboard", Role::Read, 2);
    assert!(tokens.add_token(&admin).unwrap());
    assert!(tokens.add_token(&reader).unwrap());
    assert_eq!(
        tokens.token(&TokenHash([1; 32])).unwrap(),
        Some(admin.clone())
    );
    assert_eq!(tokens.token(&TokenHash([3; 32])).unwrap(), None);
    assert_eq!(tokens.tokens().unwrap(), [admin.clone(), reader.clone()]);

    assert!(!tokens.add_token(&token("admin", Role::Read, 4)).unwrap());
    assert!(!tokens.add_token(&token("other", Role::Read, 2)).unwrap());
    assert_eq!(tokens.tokens().unwrap(), [admin, reader]);
}

// Verifies: API-rest-on-axum-with-tokens
/// A revoked token stays stored, marked revoked, until it is deleted (§6).
pub fn a_revoked_token_is_kept_until_deleted(tokens: &dyn Tokens) {
    let reader = token("dashboard", Role::Read, 2);
    assert!(tokens.add_token(&reader).unwrap());
    assert_eq!(
        tokens.revoke_token(&named("dashboard")).unwrap(),
        TokenChange::Done
    );
    assert_eq!(
        tokens.revoke_token(&named("nobody")).unwrap(),
        TokenChange::Unknown
    );
    let revoked = Token {
        revoked: true,
        ..reader
    };
    assert_eq!(
        tokens.token(&TokenHash([2; 32])).unwrap(),
        Some(revoked.clone())
    );
    assert_eq!(tokens.tokens().unwrap(), [revoked]);

    assert_eq!(
        tokens.delete_token(&named("dashboard")).unwrap(),
        TokenChange::Done
    );
    assert_eq!(
        tokens.delete_token(&named("dashboard")).unwrap(),
        TokenChange::Unknown
    );
    assert_eq!(tokens.token(&TokenHash([2; 32])).unwrap(), None);
    assert_eq!(tokens.tokens().unwrap(), []);
}

// Verifies: API-rest-on-axum-with-tokens
/// The store refuses to revoke or to delete the last unrevoked administrator token, and decides
/// so in the transaction of the write, so that two administrators who revoke each other at once
/// cannot both succeed (§7).
pub fn the_last_unrevoked_administrator_token_is_neither_revoked_nor_deleted(tokens: &dyn Tokens) {
    let first = token("first", Role::Administer, 1);
    assert!(tokens.add_token(&first).unwrap());
    assert!(tokens.add_token(&token("reader", Role::Read, 2)).unwrap());
    assert_eq!(
        tokens.revoke_token(&named("first")).unwrap(),
        TokenChange::LastAdministrator
    );
    assert_eq!(
        tokens.delete_token(&named("first")).unwrap(),
        TokenChange::LastAdministrator
    );
    assert_eq!(tokens.token(&TokenHash([1; 32])).unwrap(), Some(first));

    assert!(
        tokens
            .add_token(&token("second", Role::Administer, 3))
            .unwrap()
    );
    assert_eq!(
        tokens.revoke_token(&named("first")).unwrap(),
        TokenChange::Done
    );
    assert_eq!(
        tokens.revoke_token(&named("second")).unwrap(),
        TokenChange::LastAdministrator
    );
    // A revoked administrator token is not the last unrevoked one: it may be revoked again and
    // deleted.
    assert_eq!(
        tokens.revoke_token(&named("first")).unwrap(),
        TokenChange::Done
    );
    assert_eq!(
        tokens.delete_token(&named("first")).unwrap(),
        TokenChange::Done
    );
    assert_eq!(
        tokens.delete_token(&named("second")).unwrap(),
        TokenChange::LastAdministrator
    );
    assert_eq!(
        tokens.revoke_token(&named("reader")).unwrap(),
        TokenChange::Done
    );
    assert_eq!(
        tokens.delete_token(&named("reader")).unwrap(),
        TokenChange::Done
    );
    let left: Vec<_> = tokens
        .tokens()
        .unwrap()
        .into_iter()
        .map(|t| t.name)
        .collect();
    assert_eq!(left, ["second"]);
}

/// Expands to one `#[test]` for each case of the contract of the credential store. `$fresh` is
/// evaluated once per case and must give an empty store of credentials, which the case shares with
/// the keyring it opens on it.
#[macro_export]
macro_rules! credentials_contract {
    ($fresh:expr) => {
        $crate::credentials_contract!(@cases $fresh;
            a_credential_is_kept_under_its_name_and_scope,
            a_job_receives_only_the_credentials_of_its_scope,
            the_check_value_is_kept_once,
        );
    };
    (@cases $fresh:expr; $($case:ident),* $(,)?) => {
        $(
            #[test]
            fn $case() {
                $crate::contract::$case(::std::sync::Arc::new($fresh));
            }
        )*
    };
}

/// A sealer for tests, of no strength: a sealed value is its key byte, the associated data by its
/// length, and the plaintext with each byte flipped by the key, so it holds no plaintext in clear.
/// It opens only under its key byte and the same associated data.
#[derive(Debug, Clone, Copy)]
pub struct FakeSealer(pub u8);

impl Sealer for FakeSealer {
    fn seal(&self, plaintext: &[u8], associated: &[u8]) -> Result<Vec<u8>, SealError> {
        let mut sealed = vec![self.0];
        sealed.extend_from_slice(&u32::try_from(associated.len()).unwrap().to_be_bytes());
        sealed.extend_from_slice(associated);
        sealed.extend(plaintext.iter().map(|byte| byte ^ self.0));
        Ok(sealed)
    }

    fn open(&self, sealed: &[u8], associated: &[u8]) -> Result<Zeroizing<Vec<u8>>, SealError> {
        let len = u32::try_from(associated.len()).unwrap().to_be_bytes();
        let prefix = [&[self.0][..], &len, associated].concat();
        let body = sealed
            .strip_prefix(prefix.as_slice())
            .ok_or(SealError::Refused)?;
        Ok(Zeroizing::new(
            body.iter().map(|byte| byte ^ self.0).collect(),
        ))
    }
}

/// An obvious fake community of the tests of credentials.
pub const FAKE_COMMUNITY: &str = "fake-community-a1";

fn community(secret: &str) -> Credential {
    Credential::Community(Secret::new(secret))
}

fn sealed_entry(name: &str, scope: &str, byte: u8) -> SealedCredential {
    SealedCredential {
        entry: CredentialEntry {
            name: name.into(),
            scope: scope.into(),
            kind: CredentialKind::User,
            user: Some(format!("user-{name}")),
        },
        sealed: vec![byte; 3],
    }
}

/// The store as the keyring takes it.
type Store = Arc<dyn CredentialStore>;

fn names(store: &Store, scope: Option<&str>) -> Vec<(String, String)> {
    store
        .sealed(scope)
        .unwrap()
        .into_iter()
        .map(|c| (c.entry.name, c.entry.scope))
        .collect()
}

// Verifies: SEC-credentials-sealed-in-sqlite
/// A store keeps a sealed credential under its unique name with its scope, kind, and user name,
/// lists them by name, of one scope where asked, and replaces and deletes one by its name (§7).
pub fn a_credential_is_kept_under_its_name_and_scope(store: Store) {
    let b = sealed_entry("b-reader", "b", 2);
    let a = sealed_entry("a-reader", "a", 1);
    let mut community = sealed_entry("a-community", "a", 3);
    community.entry.kind = CredentialKind::Community;
    community.entry.user = None;
    for credential in [&b, &a, &community] {
        assert!(store.add_sealed(credential).unwrap());
    }
    assert_eq!(
        store.sealed(None).unwrap(),
        [community.clone(), a.clone(), b.clone()]
    );
    assert_eq!(
        store.sealed(Some("a")).unwrap(),
        [community.clone(), a.clone()]
    );
    assert_eq!(store.sealed(Some("c")).unwrap(), []);

    assert!(!store.add_sealed(&sealed_entry("a-reader", "c", 9)).unwrap());
    let moved = sealed_entry("a-reader", "b", 4);
    assert!(store.replace_sealed(&moved).unwrap());
    assert!(
        !store
            .replace_sealed(&sealed_entry("nobody", "a", 5))
            .unwrap()
    );
    assert_eq!(store.sealed(Some("b")).unwrap(), [moved, b]);

    assert!(store.delete_sealed("a-community").unwrap());
    assert!(!store.delete_sealed("a-community").unwrap());
    assert_eq!(
        names(&store, None),
        [
            ("a-reader".into(), "b".into()),
            ("b-reader".into(), "b".into())
        ]
    );
}

// Verifies: SEC-credentials-sealed-in-sqlite Q-1
/// A job of scope `a` receives only the credentials of `a`, each opened under `a`. A credential
/// whose sealed value was moved to another name or scope does not open there; it is left out and
/// named by its name and scope alone (§6, §8).
pub fn a_job_receives_only_the_credentials_of_its_scope(store: Store) {
    let keyring = Keyring::open(store.clone(), Arc::new(FakeSealer(7)), None).unwrap();
    keyring
        .add_credential("a1", "a", &community(FAKE_COMMUNITY))
        .unwrap();
    keyring
        .add_credential("b1", "b", &community("fake-community-b1"))
        .unwrap();
    let a = keyring.for_scope("a").unwrap();
    let shown: Vec<_> = a
        .credentials
        .iter()
        .map(|c| match c {
            Credential::Community(secret) => secret.expose().to_owned(),
            Credential::User { name, .. } => name.clone(),
        })
        .collect();
    assert_eq!(shown, [FAKE_COMMUNITY]);
    assert!(a.unopened.is_empty());
    assert!(keyring.for_scope("c").unwrap().credentials.is_empty());

    // The sealed value of b1, moved by a write to the database into scope a, and under another
    // name, opens in neither.
    let b1 = store.sealed(Some("b")).unwrap().remove(0);
    let mut moved = b1.clone();
    moved.entry.scope = "a".into();
    assert!(store.replace_sealed(&moved).unwrap());
    let mut renamed = b1;
    renamed.entry.name = "b2".into();
    assert!(store.add_sealed(&renamed).unwrap());
    let a = keyring.for_scope("a").unwrap();
    assert_eq!(a.credentials.len(), 1);
    assert_eq!(a.unopened, [("b1".to_owned(), "a".to_owned())]);
    let b = keyring.for_scope("b").unwrap();
    assert!(b.credentials.is_empty());
    assert_eq!(b.unopened, [("b2".to_owned(), "b".to_owned())]);
}

// Verifies: SEC-credentials-sealed-in-sqlite
/// The store keeps the first check value it is given, sealed by the key the keyring first opened
/// with. A keyring opens again under that key, and refuses another (§9).
pub fn the_check_value_is_kept_once(store: Store) {
    assert!(Keyring::open(store.clone(), Arc::new(FakeSealer(7)), None).is_ok());
    let kept = store.check_value(b"another").unwrap();
    assert_ne!(kept, b"another");
    assert_eq!(store.check_value(b"a third").unwrap(), kept);
    assert!(Keyring::open(store.clone(), Arc::new(FakeSealer(7)), None).is_ok());
    assert_eq!(
        Keyring::open(store.clone(), Arc::new(FakeSealer(8)), None).err(),
        Some(KeyringError::WrongKey)
    );
    assert_eq!(store.check_value(b"another").unwrap(), kept);
}
