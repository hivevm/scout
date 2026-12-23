//! The lookup of a device among devices derived already, by a set of identifiers.

use core_model::kinds::identifier::{CHASSIS_ID, NAME, SERIAL};
use core_model::{Device, DeviceId, Identifier, Lookup};

fn device(id: &str, identifiers: &[(&str, &str)]) -> Device {
    Device {
        id: DeviceId(id.to_owned()),
        identifiers: identifiers
            .iter()
            .map(|(kind, value)| Identifier::of(kind, value))
            .collect(),
        ..Device::default()
    }
}

fn ids(identifiers: &[(&str, &str)]) -> Vec<Identifier> {
    identifiers
        .iter()
        .map(|(kind, value)| Identifier::of(kind, value))
        .collect()
}

// Verifies: G-5 G-8
#[test]
fn a_weaker_identifier_names_no_device_whose_stronger_one_differs() {
    let devices = [
        device("A", &[(CHASSIS_ID, "X"), (NAME, "a")]),
        device("C", &[(CHASSIS_ID, "Y"), (NAME, "c")]),
    ];
    let lookup = Lookup::new(&devices);
    assert_eq!(lookup.device(&ids(&[(CHASSIS_ID, "Z"), (NAME, "c")])), None);
}

// Verifies: G-5 G-8
#[test]
fn an_identifier_two_devices_hold_names_none() {
    let devices = [
        device("A", &[(CHASSIS_ID, "X"), (NAME, "same")]),
        device("C", &[(CHASSIS_ID, "Y"), (NAME, "same")]),
    ];
    let lookup = Lookup::new(&devices);
    assert_eq!(lookup.index_of(&ids(&[(NAME, "same")])), None);
}

// Verifies: G-5 G-8
#[test]
fn the_strongest_identifier_names_the_device() {
    let devices = [
        device("A", &[(SERIAL, "9:1"), (CHASSIS_ID, "X")]),
        device("C", &[(CHASSIS_ID, "Y"), (NAME, "c")]),
    ];
    let lookup = Lookup::new(&devices);
    let found = lookup.device(&ids(&[(NAME, "c"), (SERIAL, "9:1"), (CHASSIS_ID, "Y")]));
    assert_eq!(found.map(|d| d.id.0.as_str()), Some("A"));
}

// Verifies: G-5 G-8
#[test]
fn a_weaker_identifier_names_a_device_that_holds_none_of_the_stronger_kind() {
    let devices = [device("C", &[(NAME, "c")])];
    let lookup = Lookup::new(&devices);
    assert_eq!(
        lookup.index_of(&ids(&[(CHASSIS_ID, "Z"), (NAME, "c")])),
        Some(0)
    );
}

// Verifies: G-5 G-8
#[test]
fn an_identifier_two_devices_hold_leaves_the_next_weaker_one_to_name_the_device() {
    let devices = [
        device("A", &[(CHASSIS_ID, "X"), (NAME, "a")]),
        device("C", &[(CHASSIS_ID, "X"), (NAME, "c")]),
    ];
    let lookup = Lookup::new(&devices);
    let found = lookup.device(&ids(&[(CHASSIS_ID, "X"), (NAME, "c")]));
    assert_eq!(found.map(|d| d.id.0.as_str()), Some("C"));
}
