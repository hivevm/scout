//! The identity rules of the inventory, through its deriver, fed with generated observations and
//! with the recording of the Zyxel GS1915-26HPv2: the cases I1–I7, which decide when sightings
//! are one device and when two, by serial number, engine ID, and stack, and that a shared
//! virtual router MAC merges none and a split by hand stays; D3, that a failure for wrong
//! credentials keeps the device; R1, what the inventory lists of the recording; weak
//! identifiers; and merges and splits by hand.

use core_app::{DeriveInput, Derived, Deriver};
use core_model::schema::collect::failure::v1::Failure;
use core_model::schema::inventory::component::v1::Component;
use core_model::schema::inventory::correction::v1::{Correction, correction::Action};
use core_model::schema::inventory::interface::v1::Interface;
use core_model::schema::inventory::system::v1::System;
use core_model::schema::net::address::v1::Address;
use core_model::{Conflict, Device, Identifier, Kind, Merge, Observation, Source};
use mod_inventory::Inventory;
use prost::Message;
use std::collections::BTreeSet;

const ZYXEL: &str = "1.3.6.1.4.1.890.1.15";
const OTHER_MODEL: &str = "1.3.6.1.4.1.890.1.16";
const A: &str = "192.0.2.10";
const B: &str = "192.0.2.11";

/// The observations of one query: one subject, one run, one time.
struct Probe {
    run: String,
    at_ms: i64,
    subject: Vec<Identifier>,
    observations: Vec<Observation>,
}

impl Probe {
    fn new(run: &str, at_ms: i64, subject: &[(&str, &str)]) -> Self {
        Self {
            run: run.into(),
            at_ms,
            subject: subject.iter().map(|(k, v)| Identifier::of(k, v)).collect(),
            observations: Vec::new(),
        }
    }

    fn with(mut self, kind: (&str, u32), payload: Vec<u8>) -> Self {
        let subject: Vec<String> = self.subject.iter().map(|i| i.value.clone()).collect();
        self.observations.push(Observation {
            id: format!(
                "{}/{}/{}",
                self.run,
                subject.join("+"),
                self.observations.len()
            ),
            source: Some(Source {
                collector: "c1".into(),
                adapter: "test".into(),
                run: self.run.clone(),
            }),
            observed_at_ms: self.at_ms,
            scope: "lab".into(),
            subject: self.subject.clone(),
            kind: Some(Kind::of(kind.0, kind.1)),
            complete: true,
            payload,
        });
        self
    }

    fn system(self, object_id: &str) -> Self {
        self.system_with(System {
            object_id: object_id.into(),
            ..System::default()
        })
    }

    fn system_with(self, system: System) -> Self {
        self.with(("inventory.system", 1), system.encode_to_vec())
    }

    fn component(self, class: &str, name: &str, serial: &str) -> Self {
        let component = Component {
            name: name.into(),
            class: class.into(),
            model: format!("model of {name}"),
            serial_number: serial.into(),
            firmware: "4.80".into(),
        };
        self.with(("inventory.component", 1), component.encode_to_vec())
    }

    fn chassis(self, serial: &str) -> Self {
        self.component("chassis", &format!("Unit {serial}"), serial)
    }

    fn address(self, address: &str) -> Self {
        let address = Address {
            address: address.into(),
            interface_index: 1,
            prefix_length: 24,
        };
        self.with(("net.address", 1), address.encode_to_vec())
    }

    fn interface(self, index: u32, mac: &str) -> Self {
        let interface = Interface {
            index,
            name: format!("port{index}"),
            r#type: 6,
            mac: mac.into(),
            speed_bps: 1_000_000_000,
            admin_state: "up".into(),
            oper_state: "up".into(),
            description: String::new(),
        };
        self.with(("inventory.interface", 1), interface.encode_to_vec())
    }

    fn reachable(self, address: &str) -> Self {
        let payload = core_model::schema::discovery::reachable::v1::Reachable {
            address: address.into(),
        };
        self.with(("discovery.reachable", 1), payload.encode_to_vec())
    }

    /// The same probe in a later run, `r9`, 10 s later.
    fn again(mut self) -> Self {
        self.run = "r9".into();
        self.at_ms += 10_000;
        for observation in &mut self.observations {
            observation.id = format!("r9/{}", observation.id);
            observation.observed_at_ms += 10_000;
            if let Some(source) = &mut observation.source {
                source.run = "r9".into();
            }
        }
        self
    }
}

fn correction(
    id: &str,
    at_ms: i64,
    action: Action,
    first: &[Identifier],
    second: &[Identifier],
) -> Observation {
    let mut subject = first.to_vec();
    subject.extend_from_slice(second);
    let mut payload = Correction {
        first: first.to_vec(),
        second: second.to_vec(),
        ..Correction::default()
    };
    payload.set_action(action);
    Observation {
        id: id.into(),
        source: Some(Source {
            collector: String::new(),
            adapter: "by-hand".into(),
            run: String::new(),
        }),
        observed_at_ms: at_ms,
        scope: "lab".into(),
        subject,
        kind: Some(Kind::of("inventory.correction", 1)),
        complete: true,
        payload: payload.encode_to_vec(),
    }
}

fn observations(probes: Vec<Probe>, extra: Vec<Observation>) -> Vec<Observation> {
    let mut observations: Vec<Observation> =
        probes.into_iter().flat_map(|p| p.observations).collect();
    observations.extend(extra);
    observations
}

fn derive(probes: Vec<Probe>, extra: Vec<Observation>) -> Vec<Device> {
    derive_all(observations(probes, extra))
}

fn derive_all(observations: Vec<Observation>) -> Vec<Device> {
    Inventory
        .derive(&DeriveInput {
            scope: "lab".into(),
            observations,
            ..DeriveInput::default()
        })
        .devices
}

fn holding<'a>(devices: &'a [Device], serial: &str) -> &'a Device {
    devices
        .iter()
        .find(|d| d.serial_numbers.iter().any(|s| s == serial))
        .unwrap_or_else(|| panic!("no device holds {serial}: {devices:#?}"))
}

fn history(device: &Device) -> Vec<&str> {
    device
        .address_history
        .iter()
        .map(|a| a.address.as_str())
        .collect()
}

/// Which devices there are: each by its ID and the addresses it holds, in order.
fn which(devices: &[Device]) -> Vec<String> {
    let mut which: Vec<String> = devices
        .iter()
        .map(|d| format!("{} at [{}]", d.id.0, d.addresses.join(" ")))
        .collect();
    which.sort();
    which
}

/// A device with serial number S seen at A, then at B.
fn moved() -> Vec<Probe> {
    vec![
        Probe::new("r1", 1_000, &[("address", A)])
            .system(ZYXEL)
            .chassis("S"),
        Probe::new("r2", 2_000, &[("address", B)])
            .system(ZYXEL)
            .chassis("S"),
    ]
}

// Verifies: API-neighbours-end-at-their-endpoint G-5
#[test]
fn i1_a_serial_number_at_a_new_address_is_one_device_with_both_addresses() {
    let devices = derive(moved(), vec![]);
    assert_eq!(devices.len(), 1, "{devices:#?}");
    let device = &devices[0];
    assert_eq!(history(device), [A, B]);
    assert_eq!(device.address_history[0].first_seen_ms, 1_000);
    assert_eq!(device.address_history[1].last_seen_ms, 2_000);
    assert_eq!(device.serial_numbers, ["S"]);
    assert_eq!(device.id.0, "lab/serial=890:S");
}

// Verifies: API-neighbours-end-at-their-endpoint G-5
#[test]
fn i2_another_serial_number_at_the_same_address_is_a_new_device_that_takes_the_address() {
    let devices = derive(
        vec![
            Probe::new("r1", 1_000, &[("address", A)])
                .system(ZYXEL)
                .chassis("S1"),
            Probe::new("r2", 2_000, &[("address", A)])
                .system(ZYXEL)
                .chassis("S2"),
        ],
        vec![],
    );
    assert_eq!(devices.len(), 2, "{devices:#?}");
    let old = holding(&devices, "S1");
    let new = holding(&devices, "S2");
    assert!(old.addresses.is_empty(), "{old:#?}");
    assert_eq!(history(old), [A]);
    assert_eq!(new.addresses, [A]);
    assert!(old.conflicts.is_empty() && new.conflicts.is_empty());
}

// Verifies: API-neighbours-end-at-their-endpoint G-5
#[test]
fn a_later_answer_without_components_stays_with_the_device_at_its_address() {
    // The repository does not store an unchanged component again, so a later run may bring the
    // system answer alone.
    let devices = derive(
        vec![
            Probe::new("r1", 1_000, &[("address", A)])
                .system(ZYXEL)
                .chassis("S1"),
            Probe::new("r2", 2_000, &[("address", A)]).system(ZYXEL),
        ],
        vec![],
    );
    assert_eq!(devices.len(), 1, "{devices:#?}");
    assert_eq!(devices[0].addresses, [A]);
}

// Verifies: API-neighbours-end-at-their-endpoint G-5
#[test]
fn a_device_whose_own_subject_later_brings_a_serial_number_records_no_merge() {
    // The second sighting holds the serial number the first did not, so its sides differ: only
    // its subject, which founded the device, tells it is no other device joining.
    let devices = derive(
        vec![
            Probe::new("r1", 1_000, &[("address", A)]).system(ZYXEL),
            Probe::new("r2", 2_000, &[("address", A)])
                .system(ZYXEL)
                .chassis("S"),
        ],
        vec![],
    );
    assert_eq!(which(&devices), ["lab/serial=890:S at [192.0.2.10]"]);
    assert!(devices[0].merges.is_empty(), "{devices:#?}");
}

// Verifies: API-neighbours-end-at-their-endpoint G-5
#[test]
fn an_address_asked_before_the_epoch_was_last_seen_then() {
    // Times before the epoch are negative, below the default of a time, so that a sighting must
    // start at the time of its first observation, not at the default raised to it.
    let devices = derive(
        vec![
            Probe::new("r1", -2_000, &[("address", A)])
                .system(ZYXEL)
                .chassis("S"),
        ],
        vec![],
    );
    assert_eq!(devices.len(), 1, "{devices:#?}");
    let seen = &devices[0].address_history;
    assert_eq!(history(&devices[0]), [A]);
    assert_eq!(
        (seen[0].first_seen_ms, seen[0].last_seen_ms),
        (-2_000, -2_000)
    );
}

// Verifies: API-neighbours-end-at-their-endpoint G-5 Q-3
#[test]
fn i3_one_engine_id_with_two_serial_numbers_is_two_devices_and_a_conflict_naming_both() {
    let devices = derive(
        vec![
            Probe::new("r1", 1_000, &[("address", A), ("engine-id", "80001f88")])
                .system(ZYXEL)
                .chassis("S1"),
            Probe::new("r1", 1_000, &[("address", B), ("engine-id", "80001f88")])
                .system(ZYXEL)
                .chassis("S2"),
        ],
        vec![],
    );
    assert_eq!(devices.len(), 2, "{devices:#?}");
    let first = holding(&devices, "S1");
    let second = holding(&devices, "S2");
    let engine = Identifier::of("engine-id", "80001f88");
    assert_eq!(first.conflicts.len(), 1, "{first:#?}");
    assert_eq!(first.conflicts[0].identifier, engine);
    assert_eq!(first.conflicts[0].other, second.id);
    assert_eq!(second.conflicts.len(), 1, "{second:#?}");
    assert_eq!(second.conflicts[0].identifier, engine);
    assert_eq!(second.conflicts[0].other, first.id);
    assert_names_the_evidence_of_both(&first.conflicts[0], first, second);
    assert_names_the_evidence_of_both(&second.conflicts[0], first, second);
    assert!(first.merges.is_empty() && second.merges.is_empty());
}

/// Asserts that a conflict names the evidence of both devices: some of each, and none of another.
fn assert_names_the_evidence_of_both(conflict: &Conflict, a: &Device, b: &Device) {
    let of = |d: &Device| -> BTreeSet<String> { d.evidence.iter().cloned().collect() };
    let evidence: BTreeSet<String> = conflict.evidence.iter().cloned().collect();
    assert!(!evidence.is_disjoint(&of(a)), "{conflict:#?} {a:#?}");
    assert!(!evidence.is_disjoint(&of(b)), "{conflict:#?} {b:#?}");
    assert!(
        evidence.is_subset(&of(a).union(&of(b)).cloned().collect()),
        "{conflict:#?}"
    );
}

// Verifies: API-neighbours-end-at-their-endpoint G-5 Q-3
#[test]
fn a_sighting_that_bridges_two_contradicting_devices_joins_the_first_and_both_name_a_conflict() {
    let (engine, mac, c) = ("80001f88", "00:13:49:00:00:01", "192.0.2.12");
    let devices = derive(
        vec![
            Probe::new("r1", 1_000, &[("address", A), ("engine-id", engine)])
                .system(ZYXEL)
                .chassis("S1"),
            Probe::new("r1", 1_001, &[("address", B), ("mac", mac)])
                .system(ZYXEL)
                .chassis("S2"),
            // Shares the engine ID with the first device and the base MAC with the second, and
            // contradicts neither; the two contradict each other once it joins the first.
            Probe::new(
                "r2",
                2_000,
                &[("address", c), ("engine-id", engine), ("mac", mac)],
            )
            .system(ZYXEL),
        ],
        vec![],
    );
    assert_eq!(devices.len(), 2, "{devices:#?}");
    let first = holding(&devices, "S1");
    let second = holding(&devices, "S2");
    assert_eq!(first.addresses, [A, c]);
    assert_eq!(second.addresses, [B]);
    let by: Vec<_> = first.merges.iter().map(|m| m.by.clone()).collect();
    assert_eq!(
        by,
        [Some(Identifier::of("engine-id", engine))],
        "{first:#?}"
    );
    assert!(second.merges.is_empty(), "{second:#?}");
    let shared = Identifier::of("mac", mac);
    for (device, other) in [(first, second), (second, first)] {
        assert_eq!(device.conflicts.len(), 1, "{device:#?}");
        assert_eq!(device.conflicts[0].identifier, shared);
        assert_eq!(device.conflicts[0].other, other.id);
        assert_names_the_evidence_of_both(&device.conflicts[0], first, second);
    }
}

// Verifies: API-neighbours-end-at-their-endpoint G-4 G-5
#[test]
fn i4_a_stack_of_three_units_is_one_device_with_three_serial_numbers() {
    let devices = derive(
        vec![
            Probe::new("r1", 1_000, &[("address", A)])
                .system(ZYXEL)
                .chassis("S1")
                .chassis("S2")
                .chassis("S3")
                .component("module", "SFP 1", "M1"),
        ],
        vec![],
    );
    assert_eq!(devices.len(), 1, "{devices:#?}");
    let device = &devices[0];
    assert_eq!(device.serial_numbers, ["S1", "S2", "S3"]);
    assert_eq!(device.components.len(), 4);
    assert_eq!(device.model, "model of Unit S1");
    assert_eq!(device.firmware, ["4.80"]);
}

// Verifies: API-neighbours-end-at-their-endpoint G-5
#[test]
fn i5_devices_sharing_a_virtual_router_mac_are_not_merged() {
    for mac in [
        "00:00:5e:00:01:07",
        "00:00:5E:00:02:07",
        "0000.0c07.ac01",
        "00:00:0c:9f:f0:01",
        "0005.73a0.0fff",
    ] {
        let devices = derive(
            vec![
                Probe::new("r1", 1_000, &[("address", A), ("mac", mac)]).system(ZYXEL),
                Probe::new("r1", 1_000, &[("address", B), ("mac", mac)]).system(ZYXEL),
            ],
            vec![],
        );
        assert_eq!(devices.len(), 2, "{mac}: {devices:#?}");
        assert!(devices.iter().all(|d| d.conflicts.is_empty()));
    }
}

// Verifies: API-neighbours-end-at-their-endpoint G-5
#[test]
fn a_shared_chassis_id_merges() {
    let chassis = "00:13:49:00:00:01";
    let devices = derive(
        vec![
            Probe::new("r1", 1_000, &[("address", A), ("chassis-id", chassis)]).system(ZYXEL),
            Probe::new("r1", 1_001, &[("address", B), ("chassis-id", chassis)]).system(ZYXEL),
        ],
        vec![],
    );
    assert_eq!(
        which(&devices),
        [format!("lab/chassis-id={chassis} at [{A} {B}]")],
        "{devices:#?}"
    );
    assert!(devices[0].conflicts.is_empty());
}

// Verifies: API-neighbours-end-at-their-endpoint G-5
#[test]
fn a_device_that_took_in_another_is_recognized_by_an_identifier_only_the_other_held() {
    let (c, d) = ("192.0.2.12", "192.0.2.13");
    let (m1, m2) = ("00:13:49:00:00:01", "00:13:49:00:00:02");
    let devices = derive(
        vec![
            Probe::new("r1", 1_000, &[("address", A), ("mac", m1)]).system(ZYXEL),
            Probe::new("r1", 1_001, &[("address", B), ("mac", m2)])
                .system(ZYXEL)
                .chassis("S"),
            Probe::new("r2", 2_000, &[("address", c), ("mac", m1)])
                .system(ZYXEL)
                .chassis("S"),
            Probe::new("r3", 3_000, &[("address", d), ("mac", m2)]).system(ZYXEL),
        ],
        vec![],
    );
    assert_eq!(devices.len(), 1, "{devices:#?}");
    let mut addresses = devices[0].addresses.clone();
    addresses.sort();
    assert_eq!(addresses, [A, B, c, d], "{devices:#?}");
}

// Verifies: API-neighbours-end-at-their-endpoint G-5
#[test]
fn a_virtual_router_mac_as_a_chassis_id_merges_no_two_devices() {
    for mac in [
        "00:00:5e:00:01:07",
        "00:00:5E:00:02:07",
        "0000.0c07.ac01",
        "00:00:0c:9f:f0:01",
        "0005.73a0.0fff",
    ] {
        let devices = derive(
            vec![
                Probe::new("r1", 1_000, &[("address", A), ("chassis-id", mac)]).system(ZYXEL),
                Probe::new("r1", 1_000, &[("address", B), ("chassis-id", mac)]).system(ZYXEL),
            ],
            vec![],
        );
        assert_eq!(
            which(&devices),
            [
                format!("lab/address={A}/object={ZYXEL} at [{A}]"),
                format!("lab/address={B}/object={ZYXEL} at [{B}]"),
            ],
            "{mac}"
        );
        assert!(devices.iter().all(|d| d.conflicts.is_empty()));
    }
}

// Verifies: API-neighbours-end-at-their-endpoint G-5
#[test]
fn a_shared_base_mac_merges() {
    let mac = "00:13:49:00:00:01";
    let devices = derive(
        vec![
            Probe::new("r1", 1_000, &[("address", A), ("mac", mac)]).system(ZYXEL),
            Probe::new("r1", 1_000, &[("address", B), ("mac", mac)]).system(ZYXEL),
        ],
        vec![],
    );
    assert_eq!(devices.len(), 1, "{devices:#?}");
    assert_eq!(devices[0].addresses, [A, B]);
}

// Verifies: API-neighbours-end-at-their-endpoint G-5 Q-3
#[test]
fn a_shared_base_mac_against_two_serial_numbers_is_two_devices_and_a_conflict_on_each() {
    let mac = "00:13:49:00:00:01";
    let devices = derive(
        vec![
            Probe::new("r1", 1_000, &[("address", A), ("mac", mac)])
                .system(ZYXEL)
                .chassis("S1"),
            Probe::new("r1", 1_000, &[("address", B), ("mac", mac)])
                .system(ZYXEL)
                .chassis("S2"),
        ],
        vec![],
    );
    assert_eq!(devices.len(), 2, "{devices:#?}");
    let first = holding(&devices, "S1");
    let second = holding(&devices, "S2");
    assert_eq!(first.addresses, [A]);
    assert_eq!(second.addresses, [B]);
    assert!(first.merges.is_empty() && second.merges.is_empty());
    let shared = Identifier::of("mac", mac);
    for (device, other) in [(first, second), (second, first)] {
        assert_eq!(device.conflicts.len(), 1, "{device:#?}");
        assert_eq!(device.conflicts[0].identifier, shared);
        assert_eq!(device.conflicts[0].other, other.id);
        assert_names_the_evidence_of_both(&device.conflicts[0], first, second);
    }
}

// Verifies: API-neighbours-end-at-their-endpoint G-5 G-13
#[test]
fn i6_devices_split_by_hand_stay_split_when_a_new_run_reports_them_again() {
    let split = correction(
        "split",
        3_000,
        Action::Split,
        &[Identifier::of("address", A)],
        &[Identifier::of("address", B)],
    );
    let mut probes = moved();
    probes.push(
        Probe::new("r3", 4_000, &[("address", A)])
            .system(ZYXEL)
            .chassis("S"),
    );
    probes.push(
        Probe::new("r3", 4_000, &[("address", B)])
            .system(ZYXEL)
            .chassis("S"),
    );
    let devices = derive(probes, vec![split]);
    assert_eq!(devices.len(), 2, "{devices:#?}");
    let mut held: Vec<&Vec<String>> = devices.iter().map(|d| &d.addresses).collect();
    held.sort();
    assert_eq!(held, [&vec![A.to_owned()], &vec![B.to_owned()]]);
    assert!(devices.iter().all(|d| d.merges.is_empty()));
}

// Verifies: API-neighbours-end-at-their-endpoint G-5
#[test]
fn i7_one_engine_id_at_two_addresses_is_one_device() {
    let devices = derive(
        vec![
            Probe::new("r1", 1_000, &[("address", A), ("engine-id", "80001f88")]).system(ZYXEL),
            Probe::new("r1", 1_000, &[("address", B), ("engine-id", "80001f88")]).system(ZYXEL),
        ],
        vec![],
    );
    assert_eq!(devices.len(), 1, "{devices:#?}");
    assert_eq!(devices[0].addresses, [A, B]);
    assert_eq!(devices[0].id.0, "lab/engine-id=80001f88");
}

// Verifies: API-neighbours-end-at-their-endpoint G-3 G-4 G-5
#[test]
fn r1_a_device_without_components_is_known_by_its_engine_id() {
    let devices = derive(
        vec![
            Probe::new("r1", 1_000, &[("address", A), ("engine-id", "80001f88")])
                .system_with(System {
                    name: "access-1".into(),
                    description: "GS1915-26HPv2".into(),
                    object_id: ZYXEL.into(),
                    uptime_centiseconds: 12_345,
                    services: 2,
                    // A source that names neither: the device is listed by its enterprise number,
                    // and the inventory reads no model out of the description.
                    vendor: String::new(),
                    model: String::new(),
                })
                .interface(1, "00:13:49:00:00:02")
                .interface(2, "00:13:49:00:00:03")
                .address(A),
        ],
        vec![],
    );
    assert_eq!(devices.len(), 1, "{devices:#?}");
    let device = &devices[0];
    assert!(device.components.is_empty());
    assert!(device.serial_numbers.is_empty());
    assert!(device.conflicts.is_empty());
    assert_eq!(device.id.0, "lab/engine-id=80001f88");
    assert_eq!(device.vendor, "890");
    assert_eq!(device.model, "");
    assert_eq!(device.device_type, "switch");
    assert_eq!(device.interfaces.len(), 2);
    assert_eq!(
        device.identifiers,
        [
            Identifier::of("address", A),
            Identifier::of("engine-id", "80001f88"),
            Identifier::of("name", "access-1"),
        ]
    );
}

// Verifies: G-3
#[test]
fn a_device_is_listed_with_the_vendor_and_model_its_system_names_and_a_chassis_model_wins() {
    let engine = [("address", A), ("engine-id", "80001f88")];
    let named = |run, at_ms| {
        Probe::new(run, at_ms, &engine).system_with(System {
            object_id: ZYXEL.into(),
            description: "XS-24".into(),
            vendor: "Acme".into(),
            model: "XS-24".into(),
            ..System::default()
        })
    };
    // Without ENTITY-MIB, the system names both.
    let [device] = derive(vec![named("r1", 1_000)], vec![]).try_into().unwrap();
    assert_eq!(
        (device.vendor.as_str(), device.model.as_str()),
        ("Acme", "XS-24")
    );
    // A chassis that names a model wins, in either order of the two reports of the device.
    let chassis = || Probe::new("r2", 2_000, &engine).chassis("S1");
    for probes in [
        vec![named("r1", 1_000), chassis()],
        vec![chassis(), named("r1", 1_000)],
    ] {
        let [device] = derive(probes, vec![]).try_into().unwrap();
        assert_eq!(
            (device.vendor.as_str(), device.model.as_str()),
            ("Acme", "model of Unit S1")
        );
    }
    // A chassis that names no model leaves the model the system names.
    let unnamed = Component {
        class: "chassis".into(),
        serial_number: "S2".into(),
        ..Component::default()
    };
    let unnamed =
        Probe::new("r2", 2_000, &engine).with(("inventory.component", 1), unnamed.encode_to_vec());
    let [device] = derive(vec![named("r1", 1_000), unnamed], vec![])
        .try_into()
        .unwrap();
    assert_eq!(
        (device.vendor.as_str(), device.model.as_str()),
        ("Acme", "XS-24")
    );
}

// Verifies: API-neighbours-end-at-their-endpoint G-5
#[test]
fn a_weak_identifier_alone_merges_no_two_devices() {
    // The same name at two addresses.
    let named = |address| {
        Probe::new("r1", 1_000, &[("address", address)]).system_with(System {
            name: "core".into(),
            object_id: ZYXEL.into(),
            ..System::default()
        })
    };
    assert_eq!(derive(vec![named(A), named(B)], vec![]).len(), 2);
    // Two devices with their own engine IDs at the same address and with the same name.
    let engine = |run, at_ms, id| {
        Probe::new(run, at_ms, &[("address", A), ("engine-id", id)]).system_with(System {
            name: "core".into(),
            object_id: ZYXEL.into(),
            ..System::default()
        })
    };
    let devices = derive(
        vec![engine("r1", 1_000, "e1"), engine("r2", 2_000, "e2")],
        vec![],
    );
    assert_eq!(devices.len(), 2, "{devices:#?}");
    // Another object identifier at the same address.
    let devices = derive(
        vec![
            Probe::new("r1", 1_000, &[("address", A)]).system(ZYXEL),
            Probe::new("r2", 2_000, &[("address", A)]).system(OTHER_MODEL),
        ],
        vec![],
    );
    assert_eq!(devices.len(), 2, "{devices:#?}");
}

// Verifies: API-neighbours-end-at-their-endpoint G-5
#[test]
fn a_device_with_only_an_address_is_recognized_by_address_scope_and_object_identifier() {
    let devices = derive(
        vec![
            Probe::new("r1", 1_000, &[("address", A)]).system(ZYXEL),
            Probe::new("r2", 2_000, &[("address", A)]).system(ZYXEL),
        ],
        vec![],
    );
    assert_eq!(devices.len(), 1, "{devices:#?}");
    assert_eq!(devices[0].id.0, format!("lab/address={A}/object={ZYXEL}"));
    assert!(devices[0].merges.is_empty());
}

// Verifies: API-neighbours-end-at-their-endpoint G-5
#[test]
fn an_object_identifier_with_one_leading_dot_agrees_with_it_without() {
    let devices = derive(
        vec![
            Probe::new("r1", 1_000, &[("address", A)]).system(ZYXEL),
            Probe::new("r2", 2_000, &[("address", A)]).system(&format!(".{ZYXEL}")),
        ],
        vec![],
    );
    assert_eq!(devices.len(), 1, "{devices:#?}");
}

// Verifies: API-neighbours-end-at-their-endpoint G-5
#[test]
fn a_device_first_seen_with_a_leading_dot_is_named_by_the_object_identifier_without_it() {
    // One leading dot goes, as `enterprise` reads it; several stay as they came.
    for (object_id, named) in [
        (format!(".{ZYXEL}"), ZYXEL.to_owned()),
        (format!("..{ZYXEL}"), format!("..{ZYXEL}")),
    ] {
        let devices = derive(
            vec![Probe::new("r1", 1_000, &[("address", A)]).system(&object_id)],
            vec![],
        );
        assert_eq!(devices.len(), 1, "{devices:#?}");
        assert_eq!(devices[0].id.0, format!("lab/address={A}/object={named}"));
    }
}

// Verifies: API-neighbours-end-at-their-endpoint G-5
#[test]
fn an_address_that_answered_becomes_the_device_queried_there() {
    let devices = derive(
        vec![
            Probe::new("r1", 1_000, &[("address", A)]).reachable(A),
            Probe::new("r1", 1_001, &[("address", A), ("engine-id", "80001f88")]).system(ZYXEL),
        ],
        vec![],
    );
    assert_eq!(devices.len(), 1, "{devices:#?}");
    assert_eq!(devices[0].id.0, "lab/engine-id=80001f88");
}

// Verifies: API-neighbours-end-at-their-endpoint Q-3 G-13
#[test]
fn every_merge_lists_its_evidence_and_undoing_it_restores_both_devices() {
    let merged = derive(moved(), vec![]);
    assert_eq!(merged.len(), 1);
    let merge = &merged[0].merges[0];
    assert_eq!(merge.by, Some(Identifier::of("serial", "890:S")));
    assert!(!merge.by_hand);
    let serial = Identifier::of("serial", "890:S");
    assert_eq!(merge.held, [Identifier::of("address", A), serial.clone()]);
    assert_eq!(merge.joined, [Identifier::of("address", B), serial]);
    let evidence: Vec<&str> = merge.evidence.iter().map(String::as_str).collect();
    assert_eq!(
        evidence,
        [
            "r1/192.0.2.10/0",
            "r1/192.0.2.10/1",
            "r2/192.0.2.11/0",
            "r2/192.0.2.11/1"
        ]
    );

    let undo = correction("undo", 3_000, Action::Split, &merge.held, &merge.joined);
    let restored = derive(moved(), vec![undo]);
    assert_eq!(restored.len(), 2, "{restored:#?}");
    let mut held: Vec<Vec<&str>> = restored.iter().map(history).collect();
    held.sort();
    assert_eq!(held, [[A], [B]]);
    assert!(restored.iter().all(|d| d.serial_numbers == ["S"]));
}

// Verifies: API-neighbours-end-at-their-endpoint G-13 Q-3
#[test]
fn a_merge_by_hand_wins_over_a_contradiction() {
    let probes = || {
        vec![
            Probe::new("r1", 1_000, &[("address", A), ("engine-id", "e1")]).system(ZYXEL),
            Probe::new("r1", 1_000, &[("address", B), ("engine-id", "e2")]).system(ZYXEL),
        ]
    };
    assert_eq!(derive(probes(), vec![]).len(), 2);
    let first = [Identifier::of("engine-id", "e1")];
    let second = [Identifier::of("engine-id", "e2")];
    let merge = correction("merge", 2_000, Action::Merge, &first, &second);
    let devices = derive(probes(), vec![merge]);
    assert_eq!(devices.len(), 1, "{devices:#?}");
    let by_hand = devices[0].merges.iter().find(|m| m.by_hand).unwrap();
    assert_eq!(by_hand.evidence, ["merge"]);
    assert!(devices[0].evidence.contains(&"merge".to_owned()));

    // A later split of the same subject replaces the merge.
    let merge = correction("merge", 2_000, Action::Merge, &first, &second);
    let split = correction("split", 3_000, Action::Split, &first, &second);
    assert_eq!(derive(probes(), vec![merge, split]).len(), 2);
}

// Verifies: API-neighbours-end-at-their-endpoint G-5
#[test]
fn a_module_moved_between_two_devices_does_not_merge_them() {
    let devices = derive(
        vec![
            Probe::new("r1", 1_000, &[("address", A)])
                .system(ZYXEL)
                .chassis("S1")
                .component("module", "SFP 1", "M1"),
            Probe::new("r2", 2_000, &[("address", B)])
                .system(ZYXEL)
                .chassis("S2")
                .component("module", "SFP 1", "M1"),
        ],
        vec![],
    );
    assert_eq!(devices.len(), 2, "{devices:#?}");
}

// Verifies: G-5
#[test]
fn a_changed_component_alone_keeps_the_last_system_answer_of_its_subject() {
    // The repository does not store an unchanged system answer again, so a later run may bring
    // the changed chassis alone; its vendor still comes from the earlier answer.
    let devices = derive(
        vec![
            Probe::new("r1", 1_000, &[("address", A)])
                .system(ZYXEL)
                .chassis("S1"),
            Probe::new("r2", 2_000, &[("address", A)]).chassis("S2"),
        ],
        vec![],
    );
    assert_eq!(devices.len(), 2, "{devices:#?}");
    assert_eq!(holding(&devices, "S2").addresses, [A]);
    assert_eq!(holding(&devices, "S2").vendor, "890");
}

// Verifies: API-neighbours-end-at-their-endpoint G-5
#[test]
fn an_address_a_device_lists_recognizes_no_device() {
    // Two switches of one model, without engine IDs, each listing the same address.
    let listing = |address| {
        Probe::new("r1", 1_000, &[("address", address)])
            .system(ZYXEL)
            .address(address)
            .address("198.51.100.1")
    };
    let devices = derive(vec![listing(B), listing(A)], vec![]);
    assert_eq!(devices.len(), 2, "{devices:#?}");
    for device in &devices {
        assert!(device.merges.is_empty(), "{device:#?}");
        assert!(device.addresses.contains(&"198.51.100.1".to_owned()));
        assert!(
            !device
                .identifiers
                .contains(&Identifier::of("address", "198.51.100.1")),
            "{device:#?}"
        );
    }
    let mut ids: Vec<&str> = devices.iter().map(|d| d.id.0.as_str()).collect();
    ids.sort_unstable();
    assert_eq!(
        ids,
        [
            format!("lab/address={A}/object={ZYXEL}"),
            format!("lab/address={B}/object={ZYXEL}")
        ]
    );

    // With engine IDs, the listed address stays with both, run after run.
    let engine = |run, at_ms, address, id| {
        Probe::new(run, at_ms, &[("address", address), ("engine-id", id)])
            .system(ZYXEL)
            .address("198.51.100.1")
    };
    let devices = derive(
        vec![
            engine("r1", 1_000, A, "e1"),
            engine("r1", 1_000, B, "e2"),
            engine("r2", 2_000, B, "e2"),
            engine("r2", 2_001, A, "e1"),
        ],
        vec![],
    );
    assert_eq!(devices.len(), 2, "{devices:#?}");
    assert!(
        devices
            .iter()
            .all(|d| d.addresses.contains(&"198.51.100.1".to_owned())),
        "{devices:#?}"
    );
}

// Verifies: API-neighbours-end-at-their-endpoint G-4 G-16
#[test]
fn a_device_lists_no_unspecified_or_loopback_address_but_keeps_the_address_it_was_asked_at() {
    let mut probe = Probe::new("r1", 1_000, &[("address", "127.0.0.1")]).system(ZYXEL);
    for address in [
        "0.0.0.0",
        "::ffff:0.0.0.0",
        "127.0.0.2",
        "::ffff:127.0.0.2",
        "169.254.0.1",
        "fe80::1",
        "::ffff:192.0.2.11",
    ] {
        probe = probe.address(address);
    }
    let devices = derive(vec![probe], vec![]);
    assert_eq!(devices.len(), 1, "{devices:#?}");
    assert_eq!(
        devices[0].addresses,
        ["127.0.0.1", "169.254.0.1", "::ffff:192.0.2.11", "fe80::1"]
    );
}

// Verifies: API-neighbours-end-at-their-endpoint G-5
#[test]
fn a_device_known_by_weak_identifiers_alone_is_named_by_the_address_asked() {
    let devices = derive(
        vec![
            Probe::new("r1", 1_000, &[("address", B)])
                .system(ZYXEL)
                .address(A),
        ],
        vec![],
    );
    assert_eq!(devices.len(), 1, "{devices:#?}");
    assert_eq!(devices[0].id.0, format!("lab/address={B}/object={ZYXEL}"));
}

// Verifies: API-neighbours-end-at-their-endpoint G-5
#[test]
fn a_device_asked_at_no_address_is_named_by_the_first_identifier_of_its_subject() {
    // The first identifier is the one that sorts first, whichever order the subject is stored in.
    for subject in [
        [("name", "N"), ("name", "M")],
        [("name", "M"), ("name", "N")],
    ] {
        let devices = derive(
            vec![
                Probe::new("r1", 1_000, &subject).system(ZYXEL),
                Probe::new("r1", 1_000, &[("name", "K")]).interface(1, ""),
            ],
            vec![],
        );
        assert_eq!(
            which(&devices),
            [
                "lab/name=K at []".to_owned(),
                format!("lab/name=M/object={ZYXEL} at []"),
            ],
            "{subject:?}"
        );
    }
}

// Verifies: API-neighbours-end-at-their-endpoint G-13
#[test]
fn a_correction_by_hand_matches_the_addresses_a_device_holds() {
    // S1 left A, S2 took A, S3 sits at B.
    let probes = || {
        vec![
            Probe::new("r1", 1_000, &[("address", A)])
                .system(ZYXEL)
                .chassis("S1"),
            Probe::new("r2", 2_000, &[("address", A)])
                .system(ZYXEL)
                .chassis("S2"),
            Probe::new("r2", 2_000, &[("address", B)])
                .system(ZYXEL)
                .chassis("S3"),
        ]
    };
    let merge = correction(
        "merge",
        3_000,
        Action::Merge,
        &[Identifier::of("address", A)],
        &[Identifier::of("address", B)],
    );
    let devices = derive(probes(), vec![merge]);
    assert_eq!(devices.len(), 2, "{devices:#?}");
    assert_eq!(holding(&devices, "S1").serial_numbers, ["S1"]);
    assert_eq!(holding(&devices, "S2").serial_numbers, ["S2", "S3"]);

    // A split of A against B keeps apart what holds A and what holds B, not what once held A.
    let mut probes = probes();
    probes.push(
        Probe::new("r3", 4_000, &[("address", B)])
            .system(ZYXEL)
            .chassis("S1"),
    );
    let split = correction(
        "split",
        3_000,
        Action::Split,
        &[Identifier::of("address", A)],
        &[Identifier::of("address", B)],
    );
    let devices = derive(probes, vec![split]);
    assert_eq!(devices.len(), 3, "{devices:#?}");
    assert_eq!(history(holding(&devices, "S1")), [A, B]);
}

/// Derives the probes with the extra observations, then once more for each merge with a split by
/// hand of its `held` against its `joined`, and asserts which devices each split leaves: `expected`
/// holds one list per merge, in the order of the devices and their merges. A later run that brings
/// every probe again, in the same order, leaves the same devices.
fn assert_each_merge_undoes(
    probes: fn() -> Vec<Probe>,
    extra: fn() -> Vec<Observation>,
    expected: &[&[&str]],
) {
    let merged = derive(probes(), extra());
    let merges: Vec<&core_model::Merge> = merged.iter().flat_map(|d| &d.merges).collect();
    assert_eq!(merges.len(), expected.len(), "{merged:#?}");
    assert_every_merge_has_two_sides(&observations(probes(), extra()));
    for (merge, expected) in merges.into_iter().zip(expected) {
        let undo = || {
            let mut undone = extra();
            undone.push(correction(
                "undo",
                9_000,
                Action::Split,
                &merge.held,
                &merge.joined,
            ));
            undone
        };
        let restored = derive(probes(), undo());
        assert_eq!(
            which(&restored),
            *expected,
            "{merge:#?} undone: {restored:#?}"
        );
        let mut again = probes();
        again.extend(probes().into_iter().map(Probe::again));
        let restored = derive(again, undo());
        assert_eq!(
            which(&restored),
            *expected,
            "{merge:#?} undone, then a later run: {restored:#?}"
        );
    }
}

// Verifies: G-13 Q-3
#[test]
fn undoing_a_merge_by_a_strong_identifier_restores_both_devices() {
    assert_each_merge_undoes(
        moved,
        Vec::new,
        &[&[
            "lab/serial=890:S at [192.0.2.10]",
            "lab/serial=890:S~2 at [192.0.2.11]",
        ]],
    );
}

// Verifies: API-neighbours-end-at-their-endpoint G-13 Q-3
#[test]
fn undoing_the_claim_of_an_address_that_answered_restores_both_devices() {
    assert_each_merge_undoes(
        || {
            vec![
                Probe::new("r1", 1_000, &[("address", A)]).reachable(A),
                Probe::new("r1", 1_001, &[("address", A), ("engine-id", "e1")]).system(ZYXEL),
            ]
        },
        Vec::new,
        &[&[
            "lab/address=192.0.2.10 at []",
            "lab/engine-id=e1 at [192.0.2.10]",
        ]],
    );
}

// Verifies: G-13 Q-3
#[test]
fn undoing_a_merge_into_a_device_with_more_identifiers_restores_both_devices() {
    // Serial S at A, then S with a new engine ID at A: the first holds a subset of the second.
    assert_each_merge_undoes(
        || {
            vec![
                Probe::new("r1", 1_000, &[("address", A)])
                    .system(ZYXEL)
                    .chassis("S"),
                Probe::new("r2", 2_000, &[("address", A), ("engine-id", "e1")])
                    .system(ZYXEL)
                    .chassis("S"),
            ]
        },
        Vec::new,
        &[&["lab/engine-id=e1 at [192.0.2.10]", "lab/serial=890:S at []"]],
    );
}

// Verifies: API-neighbours-end-at-their-endpoint G-13 Q-3
#[test]
fn undoing_the_recognition_of_a_weak_sighting_restores_both_devices() {
    // The engine-ID device at A, then a probe of A that brings no stronger identifier.
    assert_each_merge_undoes(
        || {
            vec![
                Probe::new("r1", 1_000, &[("address", A), ("engine-id", "e1")]).system(ZYXEL),
                Probe::new("r2", 2_000, &[("address", A)]).reachable(A),
            ]
        },
        Vec::new,
        &[&[
            "lab/address=192.0.2.10 at [192.0.2.10]",
            "lab/engine-id=e1 at []",
        ]],
    );
}

// Verifies: API-neighbours-end-at-their-endpoint G-13 Q-3
#[test]
fn undoing_a_merge_of_two_devices_a_sighting_bridges_restores_both_devices() {
    // A device by its MAC at A and one by its serial at B; a sighting at C holds both.
    assert_each_merge_undoes(
        || {
            vec![
                Probe::new("r1", 1_000, &[("address", A), ("mac", "00:13:49:00:00:01")])
                    .system(ZYXEL),
                Probe::new("r1", 1_000, &[("address", B)])
                    .system(ZYXEL)
                    .chassis("S"),
                Probe::new(
                    "r2",
                    2_000,
                    &[("address", "192.0.2.12"), ("mac", "00:13:49:00:00:01")],
                )
                .system(ZYXEL)
                .chassis("S"),
            ]
        },
        Vec::new,
        &[
            &[
                "lab/mac=00:13:49:00:00:01 at [192.0.2.10]",
                "lab/serial=890:S at [192.0.2.11 192.0.2.12]",
            ],
            &[
                "lab/serial=890:S at [192.0.2.10 192.0.2.12]",
                "lab/serial=890:S~2 at [192.0.2.11]",
            ],
        ],
    );
}

// Verifies: API-neighbours-end-at-their-endpoint G-13 Q-3
#[test]
fn undoing_a_merge_by_hand_restores_both_devices() {
    assert_each_merge_undoes(
        || {
            vec![
                Probe::new("r1", 1_000, &[("address", A), ("engine-id", "e1")]).system(ZYXEL),
                Probe::new("r1", 1_000, &[("address", B), ("engine-id", "e2")]).system(ZYXEL),
            ]
        },
        || {
            vec![correction(
                "merge",
                2_000,
                Action::Merge,
                &[Identifier::of("engine-id", "e1")],
                &[Identifier::of("engine-id", "e2")],
            )]
        },
        &[&[
            "lab/engine-id=e1 at [192.0.2.10]",
            "lab/engine-id=e2 at [192.0.2.11]",
        ]],
    );
}

// Verifies: API-neighbours-end-at-their-endpoint G-5 G-13
#[test]
fn an_undone_claim_stays_two_devices_run_after_run() {
    let mut probes = Vec::new();
    for (run, at_ms) in [("r1", 1_000), ("r2", 2_000), ("r3", 3_000)] {
        probes.push(Probe::new(run, at_ms, &[("address", A)]).reachable(A));
        probes
            .push(Probe::new(run, at_ms + 1, &[("address", A), ("engine-id", "e1")]).system(ZYXEL));
    }
    let undo = correction(
        "undo",
        9_000,
        Action::Split,
        &[Identifier::of("address", A)],
        &[
            Identifier::of("address", A),
            Identifier::of("engine-id", "e1"),
        ],
    );
    let devices = derive(probes, vec![undo]);
    let mut ids: Vec<&str> = devices.iter().map(|d| d.id.0.as_str()).collect();
    ids.sort_unstable();
    assert_eq!(
        ids,
        [format!("lab/address={A}"), "lab/engine-id=e1".to_owned()]
    );
}

const FIRST: &str = "192.0.2.1";
const SECOND: &str = "192.0.2.2";
const THIRD_MODEL: &str = "1.3.6.1.4.1.890.1.17";

/// A weak device of `earlier_model` asked at `earlier`, then one of `later_model` asked at
/// `later`; then a device of `THIRD_MODEL` at each address, which holds it now; then a sighting of
/// `ZYXEL` with weak identifiers alone, asked at both, for which clause 9 fails at both. The
/// sighting comes last.
fn weak_at_two_addresses(
    (earlier, earlier_model): (&str, &str),
    (later, later_model): (&str, &str),
) -> Vec<Probe> {
    vec![
        Probe::new("r1", 1_000, &[("address", earlier)]).system(earlier_model),
        Probe::new("r2", 2_000, &[("address", later)]).system(later_model),
        Probe::new("r3", 3_000, &[("address", FIRST)]).system(THIRD_MODEL),
        Probe::new("r3", 3_000, &[("address", SECOND)]).system(THIRD_MODEL),
        Probe::new("r4", 4_000, &[("address", FIRST), ("address", SECOND)]).system(ZYXEL),
    ]
}

// Verifies: API-neighbours-end-at-their-endpoint G-5 Q-3
#[test]
fn a_weak_sighting_at_two_addresses_joins_the_device_founded_last_of_both() {
    let mut probes = weak_at_two_addresses((FIRST, ZYXEL), (SECOND, ZYXEL));
    let devices = derive(probes, vec![]);
    assert_eq!(
        which(&devices),
        [
            format!("lab/address={FIRST}/object={ZYXEL} at []"),
            format!("lab/address={FIRST}/object={THIRD_MODEL} at []"),
            format!("lab/address={SECOND}/object={ZYXEL} at [{FIRST} {SECOND}]"),
            format!("lab/address={SECOND}/object={THIRD_MODEL} at []"),
        ],
        "{devices:#?}"
    );
    probes = weak_at_two_addresses((FIRST, ZYXEL), (SECOND, ZYXEL));
    probes.pop();
    let before = derive(probes, vec![]);
    let earlier = |devices: &[Device]| {
        let id = format!("lab/address={FIRST}/object={ZYXEL}");
        devices.iter().find(|d| d.id.0 == id).cloned()
    };
    assert_eq!(earlier(&devices), earlier(&before), "{devices:#?}");
    assert!(earlier(&before).is_some(), "{before:#?}");
}

// Verifies: API-neighbours-end-at-their-endpoint G-5 Q-3
#[test]
fn a_weak_sighting_at_two_addresses_joins_the_later_device_at_the_first_address() {
    let devices = derive(
        weak_at_two_addresses((SECOND, ZYXEL), (FIRST, ZYXEL)),
        vec![],
    );
    assert_eq!(
        which(&devices),
        [
            format!("lab/address={FIRST}/object={ZYXEL} at [{FIRST} {SECOND}]"),
            format!("lab/address={FIRST}/object={THIRD_MODEL} at []"),
            format!("lab/address={SECOND}/object={ZYXEL} at []"),
            format!("lab/address={SECOND}/object={THIRD_MODEL} at []"),
        ],
        "{devices:#?}"
    );
}

// Verifies: API-neighbours-end-at-their-endpoint G-5 Q-3
#[test]
fn a_weak_sighting_at_two_addresses_skips_the_later_device_whose_object_disagrees() {
    let devices = derive(
        weak_at_two_addresses((FIRST, ZYXEL), (SECOND, OTHER_MODEL)),
        vec![],
    );
    assert_eq!(
        which(&devices),
        [
            format!("lab/address={FIRST}/object={ZYXEL} at [{FIRST} {SECOND}]"),
            format!("lab/address={FIRST}/object={THIRD_MODEL} at []"),
            format!("lab/address={SECOND}/object={OTHER_MODEL} at []"),
            format!("lab/address={SECOND}/object={THIRD_MODEL} at []"),
        ],
        "{devices:#?}"
    );
}

/// Asserts that a split of each merge's `held` against its `joined` could tell the two apart: no
/// side is empty, and the two differ. Each side of a merge by the rules is contained in what the
/// device holds at the moment of the merge, the first time of the observations that gives the
/// merge, so that a split by hand matches it. A merge by hand records the sides of its correction,
/// and a split of the same sides replaces that correction.
fn assert_every_merge_has_two_sides(observations: &[Observation]) {
    let devices = derive_all(observations.to_vec());
    let mut times: Vec<i64> = observations.iter().map(|o| o.observed_at_ms).collect();
    times.sort_unstable();
    times.dedup();
    let same = |a: &core_model::Merge, b: &core_model::Merge| {
        (&a.by, &a.held, &a.joined) == (&b.by, &b.held, &b.joined)
    };
    for merge in devices.iter().flat_map(|d| &d.merges) {
        assert!(
            !merge.held.is_empty() && !merge.joined.is_empty() && merge.held != merge.joined,
            "{devices:#?}"
        );
        if merge.by_hand {
            continue;
        }
        let device = times
            .iter()
            .find_map(|&at| {
                let until: Vec<Observation> = observations
                    .iter()
                    .filter(|o| o.observed_at_ms <= at)
                    .cloned()
                    .collect();
                derive_all(until)
                    .into_iter()
                    .find(|d| d.merges.iter().any(|m| same(m, merge)))
            })
            .unwrap_or_else(|| panic!("{merge:#?} is not in any earlier derivation"));
        for side in [&merge.held, &merge.joined] {
            assert!(
                side.iter().all(|id| device.identifiers.contains(id)),
                "{merge:#?}: a side is not held by {device:#?}"
            );
        }
    }
}

// Verifies: API-neighbours-end-at-their-endpoint G-5 G-13
#[test]
fn an_identified_sighting_claims_no_device_that_lost_its_address() {
    // A switch without engine ID at A, a device of another model at A, then a switch of the first
    // model with an engine ID at A: three devices.
    let observations = observations(
        vec![
            Probe::new("r1", 1_000, &[("address", A)]).system(ZYXEL),
            Probe::new("r2", 2_000, &[("address", A), ("engine-id", "e9")]).system(OTHER_MODEL),
            Probe::new("r3", 3_000, &[("address", A), ("engine-id", "e5")]).system(ZYXEL),
        ],
        vec![],
    );
    let devices = derive_all(observations.clone());
    assert_eq!(
        which(&devices),
        [
            "lab/address=192.0.2.10/object=1.3.6.1.4.1.890.1.15 at []",
            "lab/engine-id=e5 at [192.0.2.10]",
            "lab/engine-id=e9 at []",
        ],
        "{devices:#?}"
    );
    assert_every_merge_has_two_sides(&observations);
}

// Verifies: API-neighbours-end-at-their-endpoint API-subject-data-ends-after-absence G-5 Q-3
#[test]
fn a_contradicting_sighting_is_recognized_as_the_device_known_by_its_address_alone() {
    let engine = "80001f88";
    let after = derive_batches(vec![
        [
            probe(Probe::new("r1", 1_000, &[("address", A)]).reachable(A)),
            probe(
                Probe::new("r1", 1_001, &[("address", B), ("engine-id", engine)])
                    .system(ZYXEL)
                    .chassis("S1"),
            ),
        ]
        .concat(),
        // Shares the engine ID with the device at B, contradicts it by its serial number, and
        // was asked at A, which the device known by its address alone holds.
        probe(
            Probe::new("r2", 2_000, &[("address", A), ("engine-id", engine)])
                .system(ZYXEL)
                .chassis("S2"),
        ),
    ]);
    let devices = &after[1];
    assert_eq!(
        named(devices),
        [
            format!("lab/address={A} aka [] at [{A}]"),
            format!("lab/engine-id={engine} aka [] at [{B}]"),
        ],
        "{devices:#?}"
    );
    let recognized = holding(devices, "S2");
    let other = holding(devices, "S1");
    assert_eq!(recognized.first_seen_ms, 1_000);
    let shared = Identifier::of("engine-id", engine);
    for (device, other) in [(recognized, other), (other, recognized)] {
        assert_eq!(device.conflicts.len(), 1, "{device:#?}");
        assert_eq!(device.conflicts[0].identifier, shared);
        assert_eq!(device.conflicts[0].other, other.id);
        assert_names_the_evidence_of_both(&device.conflicts[0], device, other);
    }
}

// Verifies: G-5 G-13
#[test]
fn a_sighting_that_holds_what_the_device_holds_records_no_merge() {
    // A new subject, the same identifiers: the virtual MAC recognizes nothing.
    let observations = observations(
        vec![
            Probe::new("r1", 1_000, &[("address", A)])
                .system(ZYXEL)
                .chassis("S"),
            Probe::new("r2", 2_000, &[("address", A), ("mac", "00:00:5e:00:01:01")])
                .system(ZYXEL)
                .chassis("S"),
        ],
        vec![],
    );
    let devices = derive_all(observations.clone());
    assert_eq!(which(&devices), ["lab/serial=890:S at [192.0.2.10]"]);
    assert_every_merge_has_two_sides(&observations);
}

/// The split of the one merge the probes give, of its `held` against its `joined`.
fn undo_of(probes: Vec<Probe>) -> Observation {
    let merged = derive(probes, vec![]);
    let [merge] = merged[0].merges.as_slice() else {
        panic!("not one merge: {merged:#?}");
    };
    correction("undo", 9_000, Action::Split, &merge.held, &merge.joined)
}

// Verifies: G-13 Q-3
#[test]
fn an_undone_merge_into_a_device_with_more_identifiers_stays_undone_when_it_moves() {
    // Serial S at A, then S with engine ID e1 at A, the merge undone.
    let probes = || {
        vec![
            Probe::new("r1", 1_000, &[("address", A)])
                .system(ZYXEL)
                .chassis("S"),
            Probe::new("r2", 2_000, &[("address", A), ("engine-id", "e1")])
                .system(ZYXEL)
                .chassis("S"),
        ]
    };
    let undo = undo_of(probes());
    let engine = |run, at_ms, address| {
        Probe::new(run, at_ms, &[("address", address), ("engine-id", "e1")])
            .system(ZYXEL)
            .chassis("S")
    };
    // The second comes again at A.
    let mut later = probes();
    later.push(engine("r3", 3_000, A));
    let devices = derive(later, vec![undo.clone()]);
    assert_eq!(
        which(&devices),
        ["lab/engine-id=e1 at [192.0.2.10]", "lab/serial=890:S at []"],
        "{devices:#?}"
    );
    // It moves to B, and the first comes back at A.
    let mut later = probes();
    later.push(engine("r3", 3_000, B));
    later.push(
        Probe::new("r4", 4_000, &[("address", A)])
            .system(ZYXEL)
            .chassis("S"),
    );
    let devices = derive(later, vec![undo]);
    assert_eq!(
        which(&devices),
        [
            "lab/engine-id=e1 at [192.0.2.11]",
            "lab/serial=890:S at [192.0.2.10]"
        ],
        "{devices:#?}"
    );
}

// Verifies: G-13 Q-3
#[test]
fn an_undone_merge_of_one_serial_at_two_addresses_stays_undone_at_those_addresses() {
    // S at A, then S at B, the merge undone. Nothing but the address tells the two apart, so the
    // undo lasts while each stays at its address.
    let undo = undo_of(moved());
    let mut later = moved();
    later.push(
        Probe::new("r3", 3_000, &[("address", B)])
            .system(ZYXEL)
            .chassis("S"),
    );
    later.push(
        Probe::new("r3", 3_001, &[("address", A)])
            .system(ZYXEL)
            .chassis("S"),
    );
    let devices = derive(later, vec![undo]);
    assert_eq!(
        which(&devices),
        [
            "lab/serial=890:S at [192.0.2.10]",
            "lab/serial=890:S~2 at [192.0.2.11]"
        ],
        "{devices:#?}"
    );
}

// Verifies: G-13 Q-3
#[test]
fn undoing_a_merge_into_a_device_that_lost_its_address_restores_both_devices() {
    // Serial S at A, a device of another model at A, then S at B: the first holds no address when
    // S joins it, so its side names no address.
    assert_each_merge_undoes(
        || {
            vec![
                Probe::new("r1", 1_000, &[("address", A)])
                    .system(ZYXEL)
                    .chassis("S"),
                Probe::new("r2", 2_000, &[("address", A), ("engine-id", "e9")]).system(OTHER_MODEL),
                Probe::new("r3", 3_000, &[("address", B)])
                    .system(ZYXEL)
                    .chassis("S"),
            ]
        },
        Vec::new,
        &[&[
            "lab/engine-id=e9 at [192.0.2.10]",
            "lab/serial=890:S at []",
            "lab/serial=890:S~2 at [192.0.2.11]",
        ]],
    );
}

// Verifies: API-neighbours-end-at-their-endpoint G-13
#[test]
fn two_devices_no_split_tells_apart_are_not_joined_without_a_merge() {
    // S at A and S at B, kept apart by hand; each loses its address to another device. A sighting
    // whose subject names no address, against the subject contract, then holds what both hold.
    let split = correction(
        "split",
        1_500,
        Action::Split,
        &[
            Identifier::of("address", A),
            Identifier::of("serial", "890:S"),
        ],
        &[
            Identifier::of("address", B),
            Identifier::of("serial", "890:S"),
        ],
    );
    let observations = observations(
        vec![
            Probe::new("r1", 1_000, &[("address", A)])
                .system(ZYXEL)
                .chassis("S"),
            Probe::new("r2", 2_000, &[("address", B)])
                .system(ZYXEL)
                .chassis("S"),
            Probe::new("r3", 3_000, &[("address", A), ("engine-id", "e8")]).system(OTHER_MODEL),
            Probe::new("r3", 3_000, &[("address", B), ("engine-id", "e9")]).system(OTHER_MODEL),
            Probe::new("r4", 4_000, &[("serial", "890:S")])
                .system(ZYXEL)
                .chassis("S"),
        ],
        vec![split],
    );
    let devices = derive_all(observations.clone());
    assert_eq!(
        which(&devices),
        [
            "lab/engine-id=e8 at [192.0.2.10]",
            "lab/engine-id=e9 at [192.0.2.11]",
            "lab/serial=890:S at []",
            "lab/serial=890:S~2 at []",
        ],
        "{devices:#?}"
    );
    assert_every_merge_has_two_sides(&observations);
}

// Verifies: API-neighbours-end-at-their-endpoint G-13
#[test]
fn a_device_that_holds_both_sides_of_a_split_counts_for_the_stronger_one() {
    // Engine ID e1 at A, at B, then at C, and a split of {address A, address B} against
    // {engine-id e1}. Once at A and B, the device holds both sides: it counts for the side of the
    // engine ID, the stronger, not for that of the two addresses, the more. So the sighting at C,
    // on the same side, joins it.
    let engine = |run, at_ms, address| {
        Probe::new(run, at_ms, &[("address", address), ("engine-id", "e1")]).system(ZYXEL)
    };
    let split = correction(
        "split",
        9_000,
        Action::Split,
        &[Identifier::of("address", A), Identifier::of("address", B)],
        &[Identifier::of("engine-id", "e1")],
    );
    let devices = derive(
        vec![
            engine("r1", 1_000, A),
            engine("r2", 2_000, B),
            engine("r3", 3_000, "192.0.2.12"),
        ],
        vec![split],
    );
    assert_eq!(
        which(&devices),
        ["lab/engine-id=e1 at [192.0.2.10 192.0.2.11 192.0.2.12]"],
        "{devices:#?}"
    );
}

// Verifies: G-17 Q-3
#[test]
fn d3_a_failure_for_wrong_credentials_keeps_the_device() {
    let failure = Failure {
        target: A.into(),
        step: "system".into(),
        reason: "credentials refused".into(),
        answered: false,
    };
    let first = Probe::new("r1", 1_000, &[("address", A)])
        .system(ZYXEL)
        .chassis("S");
    let failed = Probe::new("r2", 2_000, &[("address", A)])
        .with(("collect.failure", 1), failure.encode_to_vec());
    let devices = derive(vec![first, failed], vec![]);
    assert_eq!(
        which(&devices),
        ["lab/serial=890:S at [192.0.2.10]"],
        "{devices:#?}"
    );
    assert_eq!(devices[0].serial_numbers, ["S"]);
}

/// Derives the observations with the devices derived before, as the core does each batch.
fn derive_after(earlier: &[Device], observations: Vec<Observation>) -> Vec<Device> {
    Inventory
        .derive(&DeriveInput {
            scope: "lab".into(),
            observations,
            earlier: Derived {
                devices: earlier.to_vec(),
                ..Derived::default()
            },
            ..DeriveInput::default()
        })
        .devices
}

/// Derives each batch in turn from every observation so far and the devices of the batch before,
/// from no devices at first, and returns the devices after each batch.
fn derive_batches(batches: Vec<Vec<Observation>>) -> Vec<Vec<Device>> {
    let mut stored = Vec::new();
    let mut after = Vec::new();
    let mut devices = Vec::new();
    for batch in batches {
        stored.extend(batch);
        devices = derive_after(&devices, stored.clone());
        after.push(devices.clone());
    }
    after
}

/// Each device by its identifier, its aliases, and the addresses it holds, in order.
fn named(devices: &[Device]) -> Vec<String> {
    let mut named: Vec<String> = devices
        .iter()
        .map(|d| {
            let aliases: Vec<&str> = d.aliases.iter().map(|a| a.id.0.as_str()).collect();
            format!(
                "{} aka [{}] at [{}]",
                d.id.0,
                aliases.join(" "),
                d.addresses.join(" ")
            )
        })
        .collect();
    named.sort();
    named
}

fn probe(probe: Probe) -> Vec<Observation> {
    probe.observations
}

// Verifies: API-neighbours-end-at-their-endpoint API-subject-data-ends-after-absence Q-3
#[test]
fn a_device_known_by_its_address_keeps_its_identifier_when_it_answers_with_a_serial_number() {
    let after = derive_batches(vec![
        probe(Probe::new("r1", 1_000, &[("address", A)]).reachable(A)),
        probe(
            Probe::new("r2", 2_000, &[("address", A)])
                .system(ZYXEL)
                .chassis("S"),
        ),
    ]);
    assert_eq!(
        named(&after[0]),
        ["lab/address=192.0.2.10 aka [] at [192.0.2.10]"]
    );
    assert_eq!(
        named(&after[1]),
        ["lab/address=192.0.2.10 aka [] at [192.0.2.10]"],
        "{:#?}",
        after[1]
    );
    assert_eq!(after[1][0].serial_numbers, ["S"]);
}

// Verifies: API-neighbours-end-at-their-endpoint API-subject-data-ends-after-absence Q-3
#[test]
fn a_stack_keeps_its_identifier_when_a_unit_with_a_smaller_serial_number_joins_it() {
    let stack = |run, at_ms| {
        Probe::new(run, at_ms, &[("address", A)])
            .system(ZYXEL)
            .chassis("S5")
            .chassis("S7")
    };
    let after = derive_batches(vec![
        probe(stack("r1", 1_000)),
        probe(stack("r2", 2_000).chassis("S2")),
    ]);
    assert_eq!(
        named(&after[0]),
        ["lab/serial=890:S5 aka [] at [192.0.2.10]"]
    );
    assert_eq!(after[1][0].serial_numbers, ["S2", "S5", "S7"]);
    assert_eq!(
        named(&after[1]),
        ["lab/serial=890:S5 aka [] at [192.0.2.10]"],
        "{:#?}",
        after[1]
    );
}

const BASE_MAC: &str = "00:13:49:00:00:01";

/// A device by its MAC at A, then one by its serial number at B, then a sighting at C that holds
/// both, which merges them.
fn bridged() -> Vec<Vec<Observation>> {
    vec![
        probe(Probe::new("r1", 1_000, &[("address", A), ("mac", BASE_MAC)]).system(ZYXEL)),
        probe(
            Probe::new("r2", 2_000, &[("address", B)])
                .system(ZYXEL)
                .chassis("S"),
        ),
        probe(
            Probe::new("r3", 3_000, &[("address", "192.0.2.12"), ("mac", BASE_MAC)])
                .system(ZYXEL)
                .chassis("S"),
        ),
    ]
}

// Verifies: API-neighbours-end-at-their-endpoint API-subject-data-ends-after-absence G-5 Q-3
#[test]
fn two_devices_merged_keep_the_identifier_of_the_one_seen_first_and_the_other_as_an_alias() {
    let after = derive_batches(bridged());
    assert_eq!(
        named(&after[1]),
        [
            "lab/mac=00:13:49:00:00:01 aka [] at [192.0.2.10]",
            "lab/serial=890:S aka [] at [192.0.2.11]",
        ]
    );
    assert_eq!(
        named(&after[2]),
        ["lab/mac=00:13:49:00:00:01 aka [lab/serial=890:S] at [192.0.2.10 192.0.2.11 192.0.2.12]"],
        "{:#?}",
        after[2]
    );
}

// Verifies: API-neighbours-end-at-their-endpoint API-subject-data-ends-after-absence G-13 Q-3
#[test]
fn a_merged_device_split_by_hand_keeps_its_identifier_on_one_side_and_both_stay_apart() {
    let mut batches = bridged();
    batches.push(vec![correction(
        "undo",
        4_000,
        Action::Split,
        &[Identifier::of("mac", BASE_MAC)],
        &[Identifier::of("serial", "890:S")],
    )]);
    // Both are seen again, then the device of the MAC moves to D.
    batches.push(probe(
        Probe::new("r5", 5_000, &[("address", A), ("mac", BASE_MAC)]).system(ZYXEL),
    ));
    batches.push(probe(
        Probe::new("r5", 5_001, &[("address", B)])
            .system(ZYXEL)
            .chassis("S"),
    ));
    batches.push(probe(
        Probe::new("r6", 6_000, &[("address", "192.0.2.13"), ("mac", BASE_MAC)]).system(ZYXEL),
    ));
    let after = derive_batches(batches);
    assert_eq!(
        named(&after[2]),
        ["lab/mac=00:13:49:00:00:01 aka [lab/serial=890:S] at [192.0.2.10 192.0.2.11 192.0.2.12]"],
    );
    // The side of the serial number gets an identifier of its own again: the one it had before
    // the merge, which no other device holds once the split parts them.
    let split = [
        "lab/mac=00:13:49:00:00:01 aka [] at [192.0.2.10]",
        "lab/serial=890:S aka [] at [192.0.2.11 192.0.2.12]",
    ];
    assert_eq!(named(&after[3]), split, "{:#?}", after[3]);
    assert_eq!(named(&after[4]), split, "{:#?}", after[4]);
    assert_eq!(named(&after[5]), split, "{:#?}", after[5]);
    assert_eq!(
        named(&after[6]),
        [
            "lab/mac=00:13:49:00:00:01 aka [] at [192.0.2.10 192.0.2.13]",
            "lab/serial=890:S aka [] at [192.0.2.11 192.0.2.12]",
        ],
        "{:#?}",
        after[6]
    );
}

// Verifies: API-neighbours-end-at-their-endpoint API-subject-data-ends-after-absence
#[test]
fn a_device_keeps_its_identifier_after_the_observations_it_was_founded_on_are_pruned() {
    let founding = probe(Probe::new("r1", 1_000, &[("address", A)]).reachable(A));
    let answer = probe(
        Probe::new("r2", 2_000, &[("address", A)])
            .system(ZYXEL)
            .chassis("S"),
    );
    let after = derive_batches(vec![founding, answer.clone()]);
    let earlier = &after[1];
    assert_eq!(earlier[0].id.0, "lab/address=192.0.2.10");
    // The founding observation is gone; the next batch brings another state of the answer.
    let changed = probe(
        Probe::new("r3", 3_000, &[("address", A)])
            .system(OTHER_MODEL)
            .chassis("S"),
    );
    let mut stored = answer;
    stored.extend(changed);
    let devices = derive_after(earlier, stored);
    assert_eq!(
        named(&devices),
        ["lab/address=192.0.2.10 aka [] at [192.0.2.10]"],
        "{devices:#?}"
    );
}

// Verifies: API-neighbours-end-at-their-endpoint API-subject-data-ends-after-absence
#[test]
fn the_same_observations_derived_twice_from_no_results_give_the_same_identifiers() {
    let mut batches = bridged();
    batches.push(probe(
        Probe::new("r4", 4_000, &[("address", A)])
            .system(ZYXEL)
            .chassis("S")
            .chassis("S1"),
    ));
    batches.push(probe(
        Probe::new("r4", 4_001, &[("address", "192.0.2.14")])
            .system(ZYXEL)
            .chassis("S"),
    ));
    let first = derive_batches(batches.clone());
    let second = derive_batches(batches);
    assert_eq!(first, second);
    let ids =
        |devices: &[Device]| -> Vec<String> { devices.iter().map(|d| d.id.0.clone()).collect() };
    let last = first.last().unwrap();
    let mut unique = ids(last);
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), last.len(), "{last:#?}");
}

/// A device by its MAC at 1,000 ms, one of serial number X at 1,500, one of S at 2,000; the first
/// and the last merge and are split by hand. The split-off device of S was seen after X.
fn split_after_x() -> Vec<Vec<Observation>> {
    let mut batches = vec![
        probe(Probe::new("r1", 1_000, &[("address", A), ("mac", BASE_MAC)]).system(ZYXEL)),
        probe(
            Probe::new("r1", 1_500, &[("address", "192.0.2.13")])
                .system(ZYXEL)
                .chassis("X"),
        ),
    ];
    batches.extend(bridged().into_iter().skip(1));
    batches.push(vec![correction(
        "undo",
        4_000,
        Action::Split,
        &[Identifier::of("mac", BASE_MAC)],
        &[Identifier::of("serial", "890:S")],
    )]);
    batches
}

const SPLIT_AFTER_X: [&str; 3] = [
    "lab/mac=00:13:49:00:00:01 aka [] at [192.0.2.10]",
    "lab/serial=890:S aka [] at [192.0.2.11 192.0.2.12]",
    "lab/serial=890:X aka [] at [192.0.2.13]",
];

// Verifies: API-neighbours-end-at-their-endpoint API-subject-data-ends-after-absence G-5 Q-3
#[test]
fn a_merge_after_a_split_keeps_the_identifier_of_the_device_seen_first() {
    let mut batches = split_after_x();
    // Then one sighting holds both S and X.
    batches.push(probe(
        Probe::new("r5", 5_000, &[("address", "192.0.2.14")])
            .system(ZYXEL)
            .chassis("S")
            .chassis("X"),
    ));
    let after = derive_batches(batches);
    assert_eq!(named(&after[4]), SPLIT_AFTER_X, "{:#?}", after[4]);
    assert_eq!(
        named(&after[5]),
        [
            "lab/mac=00:13:49:00:00:01 aka [] at [192.0.2.10]",
            "lab/serial=890:X aka [lab/serial=890:S] at [192.0.2.11 192.0.2.12 192.0.2.13 192.0.2.14]",
        ],
        "{:#?}",
        after[5]
    );
    let merged = &after[5][1];
    assert_eq!(merged.first_seen_ms, 1_500);
}

// Verifies: API-neighbours-end-at-their-endpoint API-subject-data-ends-after-absence G-13 Q-3
#[test]
fn a_merge_by_hand_after_a_split_keeps_the_identifier_of_the_device_seen_first() {
    let mut batches = split_after_x();
    batches.push(vec![correction(
        "join",
        5_000,
        Action::Merge,
        &[Identifier::of("serial", "890:S")],
        &[Identifier::of("serial", "890:X")],
    )]);
    let after = derive_batches(batches);
    assert_eq!(named(&after[4]), SPLIT_AFTER_X, "{:#?}", after[4]);
    assert_eq!(
        named(&after[5]),
        [
            "lab/mac=00:13:49:00:00:01 aka [] at [192.0.2.10]",
            "lab/serial=890:X aka [lab/serial=890:S] at [192.0.2.11 192.0.2.12 192.0.2.13]",
        ],
        "{:#?}",
        after[5]
    );
}

// Verifies: API-neighbours-end-at-their-endpoint API-subject-data-ends-after-absence G-5 Q-3
#[test]
fn a_device_seen_first_keeps_its_identifier_once_its_first_sighting_is_pruned() {
    let x = |run, at_ms| {
        probe(
            Probe::new(run, at_ms, &[("address", "192.0.2.13")])
                .system(ZYXEL)
                .chassis("X"),
        )
    };
    let s = probe(
        Probe::new("r2", 2_000, &[("address", B)])
            .system(ZYXEL)
            .chassis("S"),
    );
    let after = derive_batches(vec![x("r1", 1_500), s.clone(), x("r3", 3_000)]);
    let earlier = &after[2];
    // Run r1 is pruned: the oldest sighting X still has is the one of 3,000, after S. Another
    // batch is derived, so the results come out with S before X.
    let mut stored = s;
    stored.extend(x("r3", 3_000));
    stored.extend(probe(
        Probe::new("r4", 4_000, &[("address", A), ("mac", BASE_MAC)]).system(ZYXEL),
    ));
    let pruned = derive_after(earlier, stored.clone());
    let first_seen = |devices: &[Device], id: &str| {
        devices
            .iter()
            .find(|d| d.id.0 == id)
            .map(|d| d.first_seen_ms)
    };
    assert_eq!(first_seen(&pruned, "lab/serial=890:X"), Some(1_500));
    assert_eq!(first_seen(&pruned, "lab/serial=890:S"), Some(2_000));
    // Then one sighting holds both S and X.
    stored.extend(probe(
        Probe::new("r5", 5_000, &[("address", "192.0.2.14")])
            .system(ZYXEL)
            .chassis("S")
            .chassis("X"),
    ));
    let merged = derive_after(&pruned, stored);
    assert_eq!(
        named(&merged),
        [
            "lab/mac=00:13:49:00:00:01 aka [] at [192.0.2.10]",
            "lab/serial=890:X aka [lab/serial=890:S] at [192.0.2.11 192.0.2.13 192.0.2.14]",
        ],
        "{merged:#?}"
    );
    assert_eq!(first_seen(&merged, "lab/serial=890:X"), Some(1_500));
}

// Verifies: API-neighbours-end-at-their-endpoint API-subject-data-ends-after-absence Q-3
#[test]
fn a_device_split_off_is_first_seen_at_its_own_earliest_sighting() {
    let after = derive_batches(split_after_x());
    let first_seen = |id: &str| {
        after[4]
            .iter()
            .find(|d| d.id.0 == id)
            .map(|d| d.first_seen_ms)
    };
    assert_eq!(first_seen("lab/mac=00:13:49:00:00:01"), Some(1_000));
    assert_eq!(first_seen("lab/serial=890:S"), Some(2_000));
    assert_eq!(first_seen("lab/serial=890:X"), Some(1_500));
}

/// The split of a MAC against a serial number S, by hand.
fn split_mac_from_serial(at_ms: i64) -> Vec<Observation> {
    vec![correction(
        "undo",
        at_ms,
        Action::Split,
        &[Identifier::of("mac", BASE_MAC)],
        &[Identifier::of("serial", "890:S")],
    )]
}

// Verifies: API-neighbours-end-at-their-endpoint API-subject-data-ends-after-absence G-13 Q-3
#[test]
fn after_a_split_an_alias_goes_with_the_side_whose_evidence_it_came_with() {
    // A device of a MAC at A; a device first known by address B, which then answers with serial
    // number S; a sighting that holds both merges them; the merge is undone by hand.
    let after = derive_batches(vec![
        probe(Probe::new("r1", 1_000, &[("address", A), ("mac", BASE_MAC)]).system(ZYXEL)),
        probe(Probe::new("r2", 2_000, &[("address", B)]).reachable(B)),
        probe(
            Probe::new("r3", 3_000, &[("address", B)])
                .system(ZYXEL)
                .chassis("S"),
        ),
        probe(
            Probe::new("r4", 4_000, &[("address", "192.0.2.12"), ("mac", BASE_MAC)])
                .system(ZYXEL)
                .chassis("S"),
        ),
        split_mac_from_serial(5_000),
    ]);
    assert_eq!(
        named(&after[3]),
        [
            "lab/mac=00:13:49:00:00:01 aka [lab/address=192.0.2.11] at [192.0.2.10 192.0.2.11 192.0.2.12]"
        ],
        "{:#?}",
        after[3]
    );
    // The device at B gets back the identifier it got when first seen; the other keeps none of it.
    assert_eq!(
        named(&after[4]),
        [
            "lab/address=192.0.2.11 aka [] at [192.0.2.11 192.0.2.12]",
            "lab/mac=00:13:49:00:00:01 aka [] at [192.0.2.10]",
        ],
        "{:#?}",
        after[4]
    );
}

// Verifies: API-neighbours-end-at-their-endpoint API-subject-data-ends-after-absence G-13 Q-3
#[test]
fn a_device_merged_twice_and_split_once_keeps_the_alias_of_the_side_that_stays() {
    // The device of the MAC takes S in by a sighting that holds both, then the device of engine ID
    // e1 by another; S is split off by hand.
    let after = derive_batches(vec![
        probe(Probe::new("r1", 1_000, &[("address", A), ("mac", BASE_MAC)]).system(ZYXEL)),
        probe(
            Probe::new("r2", 2_000, &[("address", B)])
                .system(ZYXEL)
                .chassis("S"),
        ),
        probe(
            Probe::new(
                "r3",
                3_000,
                &[("address", "192.0.2.13"), ("engine-id", "e1")],
            )
            .system(ZYXEL),
        ),
        probe(
            Probe::new("r4", 4_000, &[("address", "192.0.2.12"), ("mac", BASE_MAC)])
                .system(ZYXEL)
                .chassis("S"),
        ),
        probe(
            Probe::new(
                "r5",
                5_000,
                &[
                    ("address", "192.0.2.14"),
                    ("engine-id", "e1"),
                    ("mac", BASE_MAC),
                ],
            )
            .system(ZYXEL),
        ),
        split_mac_from_serial(6_000),
    ]);
    assert_eq!(
        named(&after[4]),
        [
            "lab/mac=00:13:49:00:00:01 aka [lab/serial=890:S lab/engine-id=e1] at [192.0.2.10 192.0.2.11 192.0.2.12 192.0.2.13 192.0.2.14]"
        ],
        "{:#?}",
        after[4]
    );
    assert_eq!(
        named(&after[5]),
        [
            "lab/mac=00:13:49:00:00:01 aka [lab/engine-id=e1] at [192.0.2.10 192.0.2.13 192.0.2.14]",
            "lab/serial=890:S aka [] at [192.0.2.11 192.0.2.12]",
        ],
        "{:#?}",
        after[5]
    );
}

// Verifies: API-neighbours-end-at-their-endpoint API-subject-data-ends-after-absence G-13 Q-3
#[test]
fn an_alias_inherited_through_two_merges_goes_back_with_its_side() {
    // S takes in the device of engine ID e1, then the device of the MAC, seen first, takes in S;
    // e1 is split off by hand from S at B.
    let after = derive_batches(vec![
        probe(Probe::new("r1", 1_000, &[("address", A), ("mac", BASE_MAC)]).system(ZYXEL)),
        probe(
            Probe::new("r2", 2_000, &[("address", B)])
                .system(ZYXEL)
                .chassis("S"),
        ),
        probe(
            Probe::new(
                "r3",
                3_000,
                &[("address", "192.0.2.13"), ("engine-id", "e1")],
            )
            .system(ZYXEL),
        ),
        probe(
            Probe::new(
                "r4",
                4_000,
                &[("address", "192.0.2.14"), ("engine-id", "e1")],
            )
            .system(ZYXEL)
            .chassis("S"),
        ),
        probe(
            Probe::new("r5", 5_000, &[("address", "192.0.2.12"), ("mac", BASE_MAC)])
                .system(ZYXEL)
                .chassis("S"),
        ),
        vec![correction(
            "undo",
            6_000,
            Action::Split,
            &[Identifier::of("engine-id", "e1")],
            &[
                Identifier::of("serial", "890:S"),
                Identifier::of("address", B),
            ],
        )],
    ]);
    assert_eq!(
        named(&after[3]),
        [
            "lab/mac=00:13:49:00:00:01 aka [] at [192.0.2.10]",
            "lab/serial=890:S aka [lab/engine-id=e1] at [192.0.2.11 192.0.2.13 192.0.2.14]",
        ],
        "{:#?}",
        after[3]
    );
    assert_eq!(
        named(&after[4]),
        [
            "lab/mac=00:13:49:00:00:01 aka [lab/serial=890:S lab/engine-id=e1] at [192.0.2.10 192.0.2.11 192.0.2.12 192.0.2.13 192.0.2.14]"
        ],
        "{:#?}",
        after[4]
    );
    let split = named(&after[5]);
    assert!(
        split
            .iter()
            .any(|d| d.starts_with("lab/engine-id=e1 aka [] at")),
        "{split:#?}"
    );
    assert!(
        split
            .iter()
            .any(|d| d.starts_with("lab/mac=00:13:49:00:00:01 aka [lab/serial=890:S] at")),
        "{split:#?}"
    );
}

/// A split by hand of the devices of the first identifiers against those of the second, under
/// the subject `inventory.correction/1` gives a correction that names devices only.
fn split_devices(id: &str, at_ms: i64, first: &[&str], second: &[&str]) -> Observation {
    let mut observation = correction(id, at_ms, Action::Split, &[], &[]);
    let mut payload = Correction::decode(observation.payload.as_slice()).unwrap();
    payload.first_devices = first.iter().map(|d| (*d).to_owned()).collect();
    payload.second_devices = second.iter().map(|d| (*d).to_owned()).collect();
    observation.subject = first
        .iter()
        .chain(second)
        .map(|d| Identifier::of("device", d))
        .collect();
    observation.payload = payload.encode_to_vec();
    observation
}

/// A merge by hand of the devices named `first` with those named `second`.
fn merge_devices(id: &str, at_ms: i64, first: &[&str], second: &[&str]) -> Observation {
    let mut observation = split_devices(id, at_ms, first, second);
    let mut payload = Correction::decode(observation.payload.as_slice()).unwrap();
    payload.set_action(Action::Merge);
    observation.payload = payload.encode_to_vec();
    observation
}

// Verifies: API-neighbours-end-at-their-endpoint API-subject-data-ends-after-absence G-13 Q-3
#[test]
fn an_undone_merge_of_one_serial_at_two_addresses_lasts_when_a_device_moves() {
    let serial_at = |run, at_ms, address| {
        probe(
            Probe::new(run, at_ms, &[("address", address)])
                .system(ZYXEL)
                .chassis("S"),
        )
    };
    let c = "192.0.2.12";
    let after = derive_batches(vec![
        // S at A and at B, the merge undone, both seen again.
        serial_at("r1", 1_000, A),
        serial_at("r2", 2_000, B),
        vec![undo_of(moved())],
        [serial_at("r3", 3_000, B), serial_at("r3", 3_001, A)].concat(),
        // The undo, named by the devices the inventory gave both sides.
        vec![split_devices(
            "undo-by-device",
            3_500,
            &["lab/serial=890:S"],
            &["lab/serial=890:S~2"],
        )],
        // Then S answers at a new address; the device at A has moved there.
        serial_at("r4", 4_000, c),
        // Another device takes A, and both are seen again.
        probe(Probe::new("r5", 5_000, &[("address", A)]).system(OTHER_MODEL)),
        [serial_at("r6", 6_000, c), serial_at("r6", 6_001, B)].concat(),
    ]);
    assert_eq!(
        named(&after[3]),
        [
            "lab/serial=890:S aka [] at [192.0.2.10]",
            "lab/serial=890:S~2 aka [] at [192.0.2.11]",
        ],
        "{:#?}",
        after[3]
    );
    let split = [
        "lab/address=192.0.2.10/object=1.3.6.1.4.1.890.1.16 aka [] at [192.0.2.10]",
        "lab/serial=890:S aka [] at [192.0.2.12]",
        "lab/serial=890:S~2 aka [] at [192.0.2.11]",
    ];
    assert_eq!(named(&after[6]), split, "{:#?}", after[6]);
    assert_eq!(named(&after[7]), split, "{:#?}", after[7]);
}

// Verifies: API-neighbours-end-at-their-endpoint API-subject-data-ends-after-absence G-13 Q-3
#[test]
fn a_merge_by_hand_names_devices_by_their_identifiers() {
    let device = |run, at_ms, address, serial| {
        probe(
            Probe::new(run, at_ms, &[("address", address)])
                .system(ZYXEL)
                .chassis(serial),
        )
    };
    let join = merge_devices("join", 3_000, &["lab/serial=890:S"], &["lab/serial=890:T"]);
    let after = derive_batches(vec![
        device("r1", 1_000, A, "S"),
        device("r2", 2_000, B, "T"),
        vec![join],
    ]);
    assert_eq!(
        named(&after[2]),
        ["lab/serial=890:S aka [lab/serial=890:T] at [192.0.2.10 192.0.2.11]"],
        "{:#?}",
        after[2]
    );
}

/// A device known by the engine ID `engine` at `address`, in run `run`.
fn engine_at(run: &str, at_ms: i64, address: &str, engine: &str) -> Vec<Observation> {
    probe(Probe::new(run, at_ms, &[("address", address), ("engine-id", engine)]).system(ZYXEL))
}

fn engines(ids: &[&str]) -> Vec<Identifier> {
    ids.iter().map(|e| Identifier::of("engine-id", e)).collect()
}

/// The merges by hand of each device.
fn merges_by_hand(devices: &[Device]) -> Vec<Vec<Merge>> {
    let by_hand = |d: &Device| d.merges.iter().filter(|m| m.by_hand).cloned().collect();
    devices.iter().map(by_hand).collect()
}

/// The merge by hand of the correction `merge` of `e1` and `e2` with `e3`.
fn merge_of_e1_e2_with_e3() -> Merge {
    Merge {
        by: None,
        held: engines(&["e1", "e2"]),
        joined: engines(&["e3"]),
        evidence: vec!["merge".to_owned()],
        by_hand: true,
    }
}

// Verifies: API-neighbours-end-at-their-endpoint API-subject-data-ends-after-absence G-13 Q-3
#[test]
fn a_merge_by_hand_one_side_of_which_matches_no_device_joins_the_devices_of_the_other() {
    let merge = correction(
        "merge",
        2_000,
        Action::Merge,
        &engines(&["e1", "e2"]),
        &engines(&["e3"]),
    );
    let devices = derive_all(
        [
            engine_at("r1", 1_000, A, "e1"),
            engine_at("r1", 1_000, B, "e2"),
            vec![merge],
        ]
        .concat(),
    );
    assert_eq!(devices.len(), 1, "{devices:#?}");
    let sides = merge_of_e1_e2_with_e3();
    assert_eq!(merges_by_hand(&devices), [vec![sides]], "{devices:#?}");
}

// Verifies: API-neighbours-end-at-their-endpoint API-subject-data-ends-after-absence G-13 Q-3
#[test]
fn a_stored_merge_by_hand_joins_the_device_of_its_other_side_once_it_appears() {
    let merge = correction(
        "merge",
        2_000,
        Action::Merge,
        &engines(&["e1", "e2"]),
        &engines(&["e3"]),
    );
    let c = "192.0.2.12";
    let after = derive_batches(vec![
        [
            engine_at("r1", 1_000, A, "e1"),
            engine_at("r1", 1_000, B, "e2"),
            vec![merge],
        ]
        .concat(),
        engine_at("r3", 3_000, c, "e3"),
    ]);
    assert_eq!(after[0].len(), 1, "{:#?}", after[0]);
    assert_eq!(after[1].len(), 1, "{:#?}", after[1]);
    assert_eq!(after[1][0].id, after[0][0].id);
    assert_eq!(after[1][0].addresses, [A, B, c]);
    let sides = merge_of_e1_e2_with_e3();
    assert_eq!(
        merges_by_hand(&after[1]),
        [vec![sides.clone(), sides]],
        "{:#?}",
        after[1]
    );
}

// Verifies: API-neighbours-end-at-their-endpoint API-subject-data-ends-after-absence G-13 Q-3
#[test]
fn a_merge_by_hand_whose_other_side_names_no_device_joins_the_devices_of_the_first() {
    let mut merge = correction("merge", 2_000, Action::Merge, &engines(&["e1", "e2"]), &[]);
    let mut payload = Correction::decode(merge.payload.as_slice()).unwrap();
    payload.second_devices = vec!["lab/serial=890:X".to_owned()];
    merge.payload = payload.encode_to_vec();
    merge
        .subject
        .push(Identifier::of("device", "lab/serial=890:X"));
    let devices = derive_all(
        [
            engine_at("r1", 1_000, A, "e1"),
            engine_at("r1", 1_000, B, "e2"),
            vec![merge],
        ]
        .concat(),
    );
    assert_eq!(devices.len(), 1, "{devices:#?}");
    assert_eq!(devices[0].addresses, [A, B]);
}

// Verifies: API-neighbours-end-at-their-endpoint API-subject-data-ends-after-absence G-13 Q-3
#[test]
fn a_merge_by_hand_of_one_device_with_none_leaves_it_until_the_other_appears() {
    let merge = correction(
        "merge",
        2_000,
        Action::Merge,
        &engines(&["e1"]),
        &engines(&["e3"]),
    );
    let without = derive_batches(vec![engine_at("r1", 1_000, A, "e1")]);
    let after = derive_batches(vec![
        [engine_at("r1", 1_000, A, "e1"), vec![merge]].concat(),
        engine_at("r3", 3_000, B, "e3"),
    ]);
    assert_eq!(after[0], without[0]);
    assert_eq!(merges_by_hand(&after[0]), [vec![]]);
    assert_eq!(after[1].len(), 1, "{:#?}", after[1]);
    assert_eq!(after[1][0].addresses, [A, B]);
}

// Verifies: API-neighbours-end-at-their-endpoint API-subject-data-ends-after-absence G-13 Q-3
#[test]
fn a_merge_by_hand_names_a_device_by_an_alias() {
    let device = |run, at_ms, address, serial| {
        probe(
            Probe::new(run, at_ms, &[("address", address)])
                .system(ZYXEL)
                .chassis(serial),
        )
    };
    let c = "192.0.2.12";
    let after = derive_batches(vec![
        [device("r1", 1_000, A, "S"), device("r1", 1_001, B, "T")].concat(),
        vec![merge_devices(
            "join",
            2_000,
            &["lab/serial=890:S"],
            &["lab/serial=890:T"],
        )],
        device("r3", 3_000, c, "U"),
        // This merge names the device of S and T by its alias T, not by its identifier S.
        vec![merge_devices(
            "join-alias",
            4_000,
            &["lab/serial=890:T"],
            &["lab/serial=890:U"],
        )],
    ]);
    assert_eq!(
        named(&after[2]),
        [
            format!("lab/serial=890:S aka [lab/serial=890:T] at [{A} {B}]"),
            format!("lab/serial=890:U aka [] at [{c}]"),
        ],
        "{:#?}",
        after[2]
    );
    assert_eq!(
        named(&after[3]),
        [format!(
            "lab/serial=890:S aka [lab/serial=890:T lab/serial=890:U] at [{A} {B} {c}]"
        )],
        "{:#?}",
        after[3]
    );
}

// Verifies: G-8
#[test]
fn an_interface_keeps_the_description_the_device_lists() {
    let described = Interface {
        index: 22,
        name: "eth21".into(),
        description: "Camera".into(),
        ..Interface::default()
    };
    let probe = Probe::new("r1", 1_000, &[("address", A)])
        .system(ZYXEL)
        .chassis("S")
        .with(("inventory.interface", 1), described.encode_to_vec());
    let devices = derive(vec![probe], vec![]);
    assert_eq!(devices.len(), 1, "{devices:#?}");
    assert_eq!(devices[0].interfaces, [described]);
}

/// The recording by SNMPv2c of the Zyxel GS1915-26HPv2.
const V2C: &str = include_str!("../../simulator/recorded/zyxel-gs1915-26hpv2.v2c.hex");

/// The recording by SNMPv3 of the Zyxel GS1915-26HPv2.
const V3: &str = include_str!("../../simulator/recorded/zyxel-gs1915-26hpv2.v3.hex");

/// The observations of a recording of the Zyxel GS1915-26HPv2, as `simulator record` wrote them,
/// anonymized, in the order stored: each line that is no comment is one envelope in hex.
fn recorded_zyxel(recording: &str) -> Vec<Observation> {
    recording
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| {
            let bytes: Vec<u8> = (0..line.len())
                .step_by(2)
                .map(|i| u8::from_str_radix(&line[i..i + 2], 16).unwrap())
                .collect();
            Observation::decode(bytes.as_slice()).unwrap()
        })
        .collect()
}

/// The switch among the devices derived from a recording, by the identifier the inventory gives
/// it; the others are the devices learned per MAC from its forwarding table.
fn recorded_switch(recording: &str) -> Device {
    let devices = derive_all(recorded_zyxel(recording));
    devices
        .iter()
        .find(|d| d.id.0 == "lab/engine-id=8000037a03020000000001")
        .unwrap_or_else(|| panic!("the switch: {devices:#?}"))
        .clone()
}

/// R1 from a recording: the switch answers no ENTITY-MIB, so it has no component and no serial
/// number, and it is known by its engine ID; its system names its vendor and model. Gives the
/// device for what its recording adds.
fn recorded_device_is_known_by_its_engine_id(recording: &str) -> Device {
    let device = &recorded_switch(recording);
    assert!(device.components.is_empty());
    assert!(device.serial_numbers.is_empty());
    assert!(device.conflicts.is_empty());
    assert_eq!(device.id.0, "lab/engine-id=8000037a03020000000001");
    assert_eq!(device.device_type, "switch");
    assert_eq!(device.vendor, "Zyxel");
    assert_eq!(device.model, "GS1915-26HPv2");
    assert_eq!(
        device.identifiers,
        [
            Identifier::of("address", "192.0.2.1"),
            Identifier::of("engine-id", "8000037a03020000000001"),
            Identifier::of("name", "switch-1"),
        ]
    );
    assert!(device.addresses.iter().any(|a| a == "192.0.2.1"));
    assert_eq!(device.interfaces.len(), 30);
    device.clone()
}

// Verifies: API-neighbours-end-at-their-endpoint G-3 G-4 G-5 Q-6
/// R1 from the recording by v2c.
#[test]
fn r1_the_recorded_device_without_components_is_known_by_its_engine_id() {
    let device = recorded_device_is_known_by_its_engine_id(V2C);
    assert!(
        !device.addresses.iter().any(|a| a == "0.0.0.0"),
        "{device:#?}"
    );
}

// Verifies: G-3 G-4 G-5 Q-6
/// R1 from the recording by v3: the result R1 gives the recording by v2c. Anonymized recordings
/// cannot show that both are of one device.
#[test]
fn r1_the_recording_by_v3_gives_the_result_of_v2c() {
    recorded_device_is_known_by_its_engine_id(V3);
}

// Verifies: G-3 G-5
#[test]
fn an_identifier_with_one_leading_dot_prefixes_the_serial_with_the_number_its_vendor_was_named_by()
{
    let devices = derive(
        vec![
            Probe::new("r1", 1_000, &[("address", A)])
                .system_with(System {
                    object_id: format!(".{ZYXEL}"),
                    vendor: "Zyxel".into(),
                    ..System::default()
                })
                .chassis("S"),
        ],
        vec![],
    );
    assert_eq!(devices.len(), 1, "{devices:#?}");
    assert_eq!(devices[0].vendor, "Zyxel");
    assert_eq!(devices[0].id.0, "lab/serial=890:S");

    // Without a vendor of its own, the inventory names the vendor by the same number.
    let devices = derive(
        vec![
            Probe::new("r1", 1_000, &[("address", A)])
                .system(&format!(".{ZYXEL}"))
                .chassis("S"),
        ],
        vec![],
    );
    assert_eq!(devices.len(), 1, "{devices:#?}");
    assert_eq!(devices[0].vendor, "890");
    assert_eq!(devices[0].id.0, "lab/serial=890:S");
}

// Verifies: G-3 G-5
#[test]
fn leading_zeros_in_the_enterprise_arc_are_dropped_from_the_vendor_and_the_serial_prefix() {
    let devices = derive(
        vec![
            Probe::new("r1", 1_000, &[("address", A)])
                .system("1.3.6.1.4.1.0890.1.15")
                .chassis("S"),
        ],
        vec![],
    );
    assert_eq!(devices.len(), 1, "{devices:#?}");
    assert_eq!(devices[0].vendor, "890");
    assert_eq!(devices[0].id.0, "lab/serial=890:S");
}

/// A device of the engine ID e9 at a fourth address in run `run`, which stays while the others
/// leave, so that no derivation here reads no observation at all.
fn stays(run: &str, at_ms: i64) -> Vec<Observation> {
    engine_at(run, at_ms, "192.0.2.13", "e9")
}

// Verifies: API-subject-data-ends-after-absence API-neighbours-end-at-their-endpoint G-5
/// The device of e1, which merged the device of S as an alias, leaves the devices at the first
/// derivation without a stored observation of it, as when its subjects ended. Back with e1 alone,
/// it has the identifier it had, the time first seen of its return, and no alias (clause 37).
#[test]
fn a_device_that_left_comes_back_with_its_identifier_a_new_time_first_seen_and_no_alias() {
    let serial = probe(
        Probe::new("r2", 2_000, &[("address", B)])
            .system(ZYXEL)
            .chassis("S"),
    );
    let bridge = probe(
        Probe::new("r3", 3_000, &[("address", A), ("engine-id", "e1")])
            .system(ZYXEL)
            .chassis("S"),
    );
    let after = derive_batches(vec![
        [engine_at("r1", 1_000, A, "e1"), stays("r1", 1_000)].concat(),
        serial,
        bridge,
    ]);
    let merged = after[2].iter().find(|d| d.id.0 == "lab/engine-id=e1");
    let merged = merged.unwrap_or_else(|| panic!("no device of e1: {:#?}", after[2]));
    assert_eq!(merged.first_seen_ms, 1_000);
    assert_eq!(merged.aliases.len(), 1, "{merged:#?}");

    let left = derive_after(&after[2], stays("r1", 1_000));
    assert_eq!(which(&left), ["lab/engine-id=e9 at [192.0.2.13]"]);
    let back = derive_after(
        &left,
        [stays("r1", 1_000), engine_at("r9", 9_000, A, "e1")].concat(),
    );
    assert_eq!(
        named(&back),
        [
            "lab/engine-id=e1 aka [] at [192.0.2.10]",
            "lab/engine-id=e9 aka [] at [192.0.2.13]",
        ],
        "{back:#?}"
    );
    let returned = back.iter().find(|d| d.id.0 == "lab/engine-id=e1").unwrap();
    assert_eq!(returned.first_seen_ms, 9_000, "{returned:#?}");
}

// Verifies: API-subject-data-ends-after-absence API-neighbours-end-at-their-endpoint G-5
/// The device founded by the serial number S keeps that identifier when it answers with e1 and S.
/// It leaves; back with e1 and S, it takes its identifier as a new device does: the engine ID, with
/// the time first seen of its return and no alias (clause 37).
#[test]
fn a_device_named_by_a_serial_number_that_comes_back_with_an_engine_id_is_named_by_the_engine_id() {
    let at = |run: &str, at_ms: i64, subject: &[(&str, &str)]| {
        probe(Probe::new(run, at_ms, subject).system(ZYXEL).chassis("S"))
    };
    let after = derive_batches(vec![
        [at("r1", 1_000, &[("address", A)]), stays("r1", 1_000)].concat(),
        at("r2", 2_000, &[("address", A), ("engine-id", "e1")]),
    ]);
    assert_eq!(
        which(&after[1]),
        [
            "lab/engine-id=e9 at [192.0.2.13]",
            "lab/serial=890:S at [192.0.2.10]",
        ]
    );

    let left = derive_after(&after[1], stays("r1", 1_000));
    assert_eq!(which(&left), ["lab/engine-id=e9 at [192.0.2.13]"]);
    let back = derive_after(
        &left,
        [
            stays("r1", 1_000),
            at("r9", 9_000, &[("address", A), ("engine-id", "e1")]),
        ]
        .concat(),
    );
    assert_eq!(
        named(&back),
        [
            "lab/engine-id=e1 aka [] at [192.0.2.10]",
            "lab/engine-id=e9 aka [] at [192.0.2.13]",
        ],
        "{back:#?}"
    );
    let returned = back.iter().find(|d| d.id.0 == "lab/engine-id=e1").unwrap();
    assert_eq!(returned.first_seen_ms, 9_000, "{returned:#?}");
}

// Verifies: API-subject-data-ends-after-absence API-neighbours-end-at-their-endpoint G-13
/// A merge by hand of e1 with e3 joins both devices. The subject of e3 ends: the merge waits, and
/// the device of e1 stands alone. When e3 answers again, the first derivation joins it (clause 38).
#[test]
fn a_merge_by_hand_of_identifiers_waits_for_a_side_that_left_and_joins_it_on_its_return() {
    let merge = correction(
        "merge",
        2_000,
        Action::Merge,
        &engines(&["e1"]),
        &engines(&["e3"]),
    );
    let c = "192.0.2.12";
    let after = derive_batches(vec![
        [
            engine_at("r1", 1_000, A, "e1"),
            engine_at("r1", 1_000, c, "e3"),
            vec![merge.clone()],
        ]
        .concat(),
    ]);
    assert_eq!(which(&after[0]), [format!("lab/engine-id=e1 at [{A} {c}]")]);

    let kept = [engine_at("r1", 1_000, A, "e1"), vec![merge]].concat();
    let waiting = derive_after(&after[0], kept.clone());
    assert_eq!(which(&waiting), [format!("lab/engine-id=e1 at [{A}]")]);
    let back = derive_after(&waiting, [kept, engine_at("r9", 9_000, c, "e3")].concat());
    assert_eq!(
        which(&back),
        [format!("lab/engine-id=e1 at [{A} {c}]")],
        "{back:#?}"
    );
    assert_eq!(
        merges_by_hand(&back)[0].len(),
        1,
        "the merge by hand joins it: {back:#?}"
    );
}

/// The device of serial number `serial` at `address`, in run `run`.
fn serial_at(run: &str, at_ms: i64, address: &str, serial: &str) -> Vec<Observation> {
    probe(
        Probe::new(run, at_ms, &[("address", address)])
            .system(ZYXEL)
            .chassis(serial),
    )
}

// Verifies: API-subject-data-ends-after-absence API-neighbours-end-at-their-endpoint G-13
/// A merge by hand of the devices of S and T joins them. Both subjects end, and both devices
/// leave. When both answer again, the merge joins them at the latest in the second derivation
/// (clause 38).
#[test]
fn a_merge_by_hand_of_devices_joins_both_at_the_latest_in_the_second_derivation_after_return() {
    let join = merge_devices("join", 3_000, &["lab/serial=890:S"], &["lab/serial=890:T"]);
    let after = derive_batches(vec![
        [
            serial_at("r1", 1_000, A, "S"),
            serial_at("r2", 2_000, B, "T"),
            stays("r1", 1_000),
        ]
        .concat(),
        vec![join.clone()],
    ]);
    let joined = format!("lab/serial=890:S aka [lab/serial=890:T] at [{A} {B}]");
    let other = "lab/engine-id=e9 aka [] at [192.0.2.13]";
    assert_eq!(named(&after[1]), [other.to_owned(), joined.clone()]);

    let left = derive_after(&after[1], [stays("r1", 1_000), vec![join.clone()]].concat());
    assert_eq!(named(&left), [other]);
    let returned = [
        stays("r1", 1_000),
        vec![join],
        serial_at("r9", 9_000, A, "S"),
        serial_at("r9", 9_001, B, "T"),
    ]
    .concat();
    let first = derive_after(&left, returned.clone());
    let second = derive_after(&first, returned);
    assert_eq!(named(&second), [other.to_owned(), joined], "{first:#?}");
}

// Verifies: API-subject-data-ends-after-absence API-neighbours-end-at-their-endpoint G-13
/// S answers at A and at B, and a split by hand of address A from address B keeps two devices.
/// The subject of B ends, and its device leaves. When S answers at B again, the split keeps the
/// two sides apart in the first derivation (clause 38).
#[test]
fn a_split_by_hand_of_identifiers_keeps_apart_a_side_that_left_on_its_return() {
    let split = correction(
        "split",
        3_000,
        Action::Split,
        &[Identifier::of("address", A)],
        &[Identifier::of("address", B)],
    );
    let after = derive_batches(vec![
        serial_at("r1", 1_000, A, "S"),
        [serial_at("r2", 2_000, B, "S"), vec![split.clone()]].concat(),
    ]);
    let apart = |devices: &[Device]| {
        let mut held: Vec<Vec<String>> = devices.iter().map(|d| d.addresses.clone()).collect();
        held.sort();
        held
    };
    assert_eq!(apart(&after[1]), [vec![A], vec![B]], "{:#?}", after[1]);

    let kept = [serial_at("r1", 1_000, A, "S"), vec![split]].concat();
    let left = derive_after(&after[1], kept.clone());
    assert_eq!(apart(&left), [vec![A]], "{left:#?}");
    let back = derive_after(&left, [kept, serial_at("r9", 9_000, B, "S")].concat());
    assert_eq!(apart(&back), [vec![A], vec![B]], "{back:#?}");
}
