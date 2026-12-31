//! The lists of a device through the deriver, fed with generated observations: a complete list of
//! a subject and kind replaces the earlier one of that key, an incomplete one only adds, and a
//! complete list with no entries is one complete observation of its kind with an empty payload.

use core_app::{DeriveInput, Deriver};
use core_model::schema::collect::failure::v1::Failure;
use core_model::schema::inventory::component::v1::Component;
use core_model::schema::inventory::interface::v1::Interface;
use core_model::schema::inventory::system::v1::System;
use core_model::schema::inventory::vlan::v1::Vlan;
use core_model::schema::net::address::v1::Address;
use core_model::{Device, Identifier, Kind, Observation, Source, kinds};
use mod_inventory::Inventory;
use prost::Message;

const ZYXEL: &str = "1.3.6.1.4.1.890.1.15";
const A: &str = "192.0.2.10";

/// The observations of one query of the device at `A`, of engine ID `e1`, in one run.
struct Run {
    run: &'static str,
    at_ms: i64,
    observations: Vec<Observation>,
}

impl Run {
    fn new(run: &'static str, at_ms: i64) -> Self {
        Self {
            run,
            at_ms,
            observations: Vec::new(),
        }
    }

    fn with(mut self, kind: (&str, u32), complete: bool, payload: Vec<u8>) -> Self {
        self.observations.push(Observation {
            id: format!("{}/{}", self.run, self.observations.len()),
            source: Some(Source {
                collector: "c1".into(),
                adapter: "test".into(),
                run: self.run.into(),
            }),
            observed_at_ms: self.at_ms,
            scope: "lab".into(),
            subject: vec![
                Identifier::of("address", A),
                Identifier::of("engine-id", "e1"),
            ],
            kind: Some(Kind::of(kind.0, kind.1)),
            complete,
            payload,
        });
        self
    }

    fn system(self) -> Self {
        let system = System {
            object_id: ZYXEL.into(),
            ..System::default()
        };
        self.with(kinds::SYSTEM, true, system.encode_to_vec())
    }

    fn component(self, complete: bool, class: &str, name: &str, serial: &str) -> Self {
        let component = Component {
            name: name.into(),
            class: class.into(),
            model: format!("model of {name}"),
            serial_number: serial.into(),
            firmware: String::new(),
        };
        self.with(kinds::COMPONENT, complete, component.encode_to_vec())
    }

    /// The units of a stack, one chassis each, as one list.
    fn units(self, complete: bool, serials: &[&str]) -> Self {
        serials.iter().fold(self, |run, serial| {
            run.component(complete, "chassis", &format!("Unit {serial}"), serial)
        })
    }

    fn interfaces(self, complete: bool, indexes: &[u32]) -> Self {
        indexes.iter().fold(self, |run, &index| {
            let interface = Interface {
                index,
                name: format!("port{index}"),
                ..Interface::default()
            };
            run.with(kinds::INTERFACE, complete, interface.encode_to_vec())
        })
    }

    fn addresses(self, complete: bool, addresses: &[&str]) -> Self {
        addresses.iter().fold(self, |run, address| {
            let address = Address {
                address: (*address).into(),
                interface_index: 1,
                prefix_length: 24,
            };
            run.with(kinds::NET_ADDRESS, complete, address.encode_to_vec())
        })
    }

    fn vlans(self, complete: bool, numbers: &[u32]) -> Self {
        numbers.iter().fold(self, |run, &vlan| {
            let vlan = Vlan {
                vlan,
                name: format!("vlan{vlan}"),
                status: "permanent".into(),
            };
            run.with(kinds::VLAN, complete, vlan.encode_to_vec())
        })
    }

    /// A complete list of the kind with no entries.
    fn none(self, kind: (&str, u32)) -> Self {
        self.with(kind, true, Vec::new())
    }

    fn failure(self, step: &str) -> Self {
        let failure = Failure {
            target: A.into(),
            step: step.into(),
            reason: "timeout".into(),
            answered: true,
        };
        self.with(kinds::FAILURE, true, failure.encode_to_vec())
    }
}

/// The one device the runs derive, with the runs fed in the order given.
fn device_of(runs: Vec<Run>) -> Device {
    let observations = runs.into_iter().flat_map(|r| r.observations).collect();
    let mut devices = Inventory
        .derive(&DeriveInput {
            scope: "lab".into(),
            observations,
            ..DeriveInput::default()
        })
        .devices;
    assert_eq!(devices.len(), 1, "{devices:#?}");
    devices.remove(0)
}

/// The device derived from the runs, whose lists must be the same with the times observed reversed:
/// the order stored decides which list is the latest (API-subject-data-ends-after-absence §28).
fn device(runs: Vec<Run>) -> Device {
    let mut observations: Vec<Observation> =
        runs.iter().flat_map(|r| r.observations.clone()).collect();
    let times: Vec<i64> = observations
        .iter()
        .rev()
        .map(|o| o.observed_at_ms)
        .collect();
    for (observation, at_ms) in observations.iter_mut().zip(times) {
        observation.observed_at_ms = at_ms;
    }
    let reversed = Run {
        run: "",
        at_ms: 0,
        observations,
    };
    let forward = device_of(runs);
    let backward = device_of(vec![reversed]);
    let lists = |d: &Device| {
        (
            d.components.clone(),
            d.interfaces.clone(),
            d.addresses.clone(),
        )
    };
    assert_eq!(
        lists(&backward),
        lists(&forward),
        "the time observed decides no list"
    );
    forward
}

fn names(device: &Device) -> Vec<&str> {
    device.components.iter().map(|c| c.name.as_str()).collect()
}

fn indexes(device: &Device) -> Vec<u32> {
    device.interfaces.iter().map(|i| i.index).collect()
}

fn stack() -> Run {
    Run::new("r1", 1_000)
        .system()
        .units(true, &["S1", "S2", "S3"])
}

// Verifies: API-subject-data-ends-after-absence G-17
#[test]
fn a_complete_list_replaces_the_units_of_a_stack() {
    let replaced = Run::new("r2", 2_000).units(true, &["S1", "S2", "S4"]);
    let device = device(vec![stack(), replaced]);
    assert_eq!(device.serial_numbers, ["S1", "S2", "S4"]);
    assert_eq!(names(&device), ["Unit S1", "Unit S2", "Unit S4"]);
}

// Verifies: API-subject-data-ends-after-absence G-17
#[test]
fn an_incomplete_list_removes_no_unit_of_a_stack() {
    let cut = Run::new("r2", 2_000)
        .units(false, &["S1"])
        .failure("components");
    let device = device(vec![stack(), cut]);
    assert_eq!(device.serial_numbers, ["S1", "S2", "S3"]);
    assert_eq!(names(&device), ["Unit S1", "Unit S2", "Unit S3"]);
}

// Verifies: API-subject-data-ends-after-absence G-17
#[test]
fn a_module_removed_from_a_complete_list_is_gone_and_its_change_is_evidence() {
    let first = Run::new("r1", 1_000)
        .system()
        .units(true, &["S1"])
        .component(true, "module", "Slot 2", "M7");
    let emptied = Run::new("r2", 2_000).units(true, &["S1"]);
    let change = emptied.observations[0].id.clone();
    let device = device(vec![first, emptied]);
    assert_eq!(names(&device), ["Unit S1"]);
    assert!(device.evidence.contains(&change), "{:?}", device.evidence);
}

// Verifies: API-subject-data-ends-after-absence G-17
#[test]
fn a_complete_list_of_interfaces_replaces_the_earlier_one_and_an_incomplete_adds() {
    let first = Run::new("r1", 1_000).system().interfaces(true, &[1, 2, 3]);
    let complete = Run::new("r2", 2_000).interfaces(true, &[1, 2]);
    assert_eq!(indexes(&device(vec![first, complete])), [1, 2]);

    let first = Run::new("r1", 1_000).system().interfaces(true, &[1, 2, 3]);
    let cut = Run::new("r2", 2_000)
        .interfaces(false, &[1])
        .failure("interfaces");
    assert_eq!(indexes(&device(vec![first, cut])), [1, 2, 3]);
}

// Verifies: API-subject-data-ends-after-absence G-17
#[test]
fn a_complete_list_of_addresses_replaces_the_earlier_one_and_an_incomplete_adds() {
    let x = "198.51.100.1";
    let y = "198.51.100.2";
    let listed = |device: &Device| {
        let mut listed: Vec<String> = device.addresses.clone();
        listed.retain(|a| a != A);
        listed
    };
    let first = Run::new("r1", 1_000).system().addresses(true, &[x, y]);
    let complete = Run::new("r2", 2_000).addresses(true, &[y]);
    assert_eq!(listed(&device(vec![first, complete])), [y]);

    let first = Run::new("r1", 1_000).system().addresses(true, &[x, y]);
    let cut = Run::new("r2", 2_000)
        .addresses(false, &[y])
        .failure("addresses");
    assert_eq!(listed(&device(vec![first, cut])), [x, y]);
}

// Verifies: API-subject-data-ends-after-absence G-17
#[test]
fn a_complete_list_with_no_entries_lists_none_of_the_earlier_entries() {
    let first = Run::new("r1", 1_000)
        .system()
        .units(true, &["S1", "S2"])
        .interfaces(true, &[1, 2])
        .addresses(true, &["198.51.100.1"]);
    let empty = Run::new("r2", 2_000)
        .none(kinds::COMPONENT)
        .none(kinds::INTERFACE)
        .none(kinds::NET_ADDRESS);
    let marker = empty.observations[0].id.clone();
    let device = device(vec![first, empty]);
    assert!(device.components.is_empty(), "{device:#?}");
    assert!(device.serial_numbers.is_empty(), "{device:#?}");
    assert!(device.interfaces.is_empty(), "{device:#?}");
    assert_eq!(device.addresses, [A]);
    assert!(device.evidence.contains(&marker), "{:?}", device.evidence);
}

// Verifies: API-subject-data-ends-after-absence G-17
#[test]
fn a_component_table_read_empty_removes_its_module_and_one_not_read_removes_none() {
    let first = Run::new("r1", 1_000)
        .system()
        .component(true, "module", "Slot 1", "M1");
    let read_empty = Run::new("r2", 2_000).system().none(kinds::COMPONENT);
    assert!(device(vec![first, read_empty]).components.is_empty());

    let first = Run::new("r1", 1_000)
        .system()
        .component(true, "module", "Slot 1", "M1");
    let not_read = Run::new("r2", 2_000).system().failure("components");
    assert_eq!(names(&device(vec![first, not_read])), ["Slot 1"]);
}

// Verifies: API-subject-data-ends-after-absence G-17
#[test]
fn a_complete_list_replaces_only_the_list_of_its_own_subject() {
    // The same device asked at a second address lists a unit the first subject no longer does;
    // the lists are kept apart by subject, so each subject's own list stands.
    let first = stack();
    let mut other_subject = Run::new("r1", 1_500).units(true, &["S9"]);
    for o in &mut other_subject.observations {
        o.subject = vec![
            Identifier::of("address", "192.0.2.20"),
            Identifier::of("engine-id", "e1"),
        ];
    }
    let replaced = Run::new("r2", 2_000).units(true, &["S1"]);
    let device = device(vec![first, other_subject, replaced]);
    assert_eq!(device.serial_numbers, ["S1", "S9"]);
}

// Verifies: API-subject-data-ends-after-absence G-17
#[test]
fn a_complete_list_stored_later_replaces_the_earlier_one_though_observed_earlier() {
    let earlier = Run::new("r2", 500).units(true, &["S1"]);
    let device = device_of(vec![stack(), earlier]);
    assert_eq!(device.serial_numbers, ["S1"]);
}

// Verifies: API-subject-data-ends-after-absence G-17
#[test]
fn a_list_with_one_incomplete_entry_only_adds() {
    let mixed = Run::new("r2", 2_000)
        .units(true, &["S1"])
        .units(false, &["S4"]);
    let device = device(vec![stack(), mixed]);
    assert_eq!(device.serial_numbers, ["S1", "S2", "S3", "S4"]);
}

// Verifies: API-bridge-and-resolution-entries G-11
#[test]
fn a_complete_list_of_vlans_replaces_the_earlier_one_and_an_incomplete_adds() {
    let numbers = |device: &Device| device.vlans.iter().map(|v| v.vlan).collect::<Vec<_>>();
    let first = Run::new("r1", 1_000).system().vlans(true, &[10, 20]);
    let complete = Run::new("r2", 2_000).vlans(true, &[10]);
    let cut = Run::new("r3", 3_000).vlans(false, &[30]).failure("vlans");
    let listed = device(vec![first, complete, cut]);
    assert_eq!(numbers(&listed), [10, 30]);
    assert_eq!(
        listed.vlans[0],
        Vlan {
            vlan: 10,
            name: "vlan10".into(),
            status: "permanent".into(),
        }
    );

    let first = Run::new("r1", 1_000).system().vlans(true, &[10, 20]);
    let complete = Run::new("r2", 2_000).vlans(true, &[10]);
    assert_eq!(numbers(&device(vec![first, complete])), [10]);

    // A complete list with no entries lists none.
    let first = Run::new("r1", 1_000).system().vlans(true, &[10, 20]);
    let empty = Run::new("r2", 2_000).none(kinds::VLAN);
    assert!(device(vec![first, empty]).vlans.is_empty());
}
