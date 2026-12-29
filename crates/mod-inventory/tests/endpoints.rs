//! The endpoints of the inventory, through its deriver: a MAC address that a forwarding or a
//! resolution entry names and no device holds founds a device of its own, known by its
//! `learned-mac`, and each device lists the addresses resolved to its MAC addresses
//! (API-endpoints-joined-by-one-device). A queried device continues the endpoint from the
//! earlier
//! results once it answers (API-endpoints-joined-by-one-device). The MAC addresses are those
//! of RFC 7042 for documentation, and the multicast, broadcast, and virtual router addresses that
//! name no device.

use core_app::{DeriveInput, Derived, Deriver};
use core_model::schema::discovery::reachable::v1::Reachable;
use core_model::schema::inventory::component::v1::Component;
use core_model::schema::inventory::correction::v1::{Correction, correction::Action};
use core_model::schema::inventory::interface::v1::Interface;
use core_model::schema::inventory::system::v1::System;
use core_model::schema::net::resolution::v1::Resolution;
use core_model::schema::topology::forwarding::v1::Forwarding;
use core_model::{Device, Identifier, Kind, Observation, Source};
use mod_inventory::Inventory;
use prost::Message;

const SWITCH: &str = "192.0.2.10";
const OTHER_SWITCH: &str = "192.0.2.11";

/// An observation of the switch at the address in the run, at the time, with the payload.
fn of_switch(
    switch: &str,
    (id, run, at_ms): (&str, &str, i64),
    kind: (&str, u32),
    payload: Vec<u8>,
) -> Observation {
    Observation {
        id: id.into(),
        source: Some(Source {
            collector: "c1".into(),
            adapter: "test".into(),
            run: run.into(),
        }),
        observed_at_ms: at_ms,
        scope: "lab".into(),
        subject: vec![Identifier::of("address", switch)],
        kind: Some(Kind::of(kind.0, kind.1)),
        complete: true,
        payload,
    }
}

/// The query of the switch in a run: it answered, and its forwarding table, read to its end, holds
/// a learned entry of each MAC address given, at bridge port 1.
fn query(run: &str, at_ms: i64, macs: &[&str]) -> Vec<Observation> {
    query_of(SWITCH, run, at_ms, macs)
}

/// The query of the switch at the address, as [`query`] makes it.
fn query_of(switch: &str, run: &str, at_ms: i64, macs: &[&str]) -> Vec<Observation> {
    let reachable = Reachable {
        address: switch.into(),
    };
    let mut observations = vec![of_switch(
        switch,
        (&format!("{run}/{switch}/reachable"), run, at_ms),
        ("discovery.reachable", 1),
        reachable.encode_to_vec(),
    )];
    for (n, mac) in macs.iter().enumerate() {
        let entry = Forwarding {
            mac: (*mac).into(),
            interface_index: 1,
            bridge_port: 1,
            vlan: 0,
            status: "learned".into(),
        };
        let id = if switch == SWITCH {
            format!("{run}/forwarding/{n}")
        } else {
            format!("{run}/{switch}/forwarding/{n}")
        };
        observations.push(of_switch(
            switch,
            (&id, run, at_ms),
            ("topology.forwarding", 1),
            entry.encode_to_vec(),
        ));
    }
    observations
}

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

/// The devices known by a `learned-mac`, each by its identifier, its identifiers, and its evidence.
fn endpoints(devices: &[Device]) -> Vec<(String, Vec<Identifier>, Vec<String>)> {
    devices
        .iter()
        .filter(|d| d.identifiers.iter().any(|i| i.kind == "learned-mac"))
        .map(|d| (d.id.0.clone(), d.identifiers.clone(), d.evidence.clone()))
        .collect()
}

fn learned_mac(mac: &str) -> Vec<Identifier> {
    vec![Identifier::of("learned-mac", mac)]
}

// Verifies: API-endpoints-joined-by-one-device G-5
#[test]
fn a_learned_mac_address_no_device_holds_founds_an_endpoint() {
    let devices = derive_after(&[], query("r1", 1_000, &["00:00:5e:00:53:01"]));
    assert_eq!(
        endpoints(&devices),
        [(
            "lab/learned-mac=00:00:5e:00:53:01".into(),
            learned_mac("00:00:5e:00:53:01"),
            vec!["r1/forwarding/0".into()],
        )],
        "{devices:#?}"
    );
    let endpoint = devices
        .iter()
        .find(|d| d.id.0 == "lab/learned-mac=00:00:5e:00:53:01")
        .unwrap();
    assert_eq!(endpoint.first_seen_ms, 1_000);
    assert!(endpoint.addresses.is_empty(), "{endpoint:#?}");
    // The switch stays a device of its own.
    assert_eq!(devices.len(), 2, "{devices:#?}");
}

// Verifies: API-endpoints-joined-by-one-device G-5
#[test]
fn the_same_learned_mac_address_in_a_later_run_stays_one_endpoint() {
    let first = query("r1", 1_000, &["00:00:5e:00:53:01"]);
    let earlier = derive_after(&[], first.clone());
    // The second run's table, read to its end, holds the entry again and one more: it replaces the
    // first run's list.
    let second = query("r2", 2_000, &["00:00:5e:00:53:01", "00:00:5e:00:53:02"]);
    let stored: Vec<Observation> = first.into_iter().chain(second.clone()).collect();
    let devices = derive_after(&earlier, stored);
    let ids = |devices: &[Device]| -> Vec<String> {
        endpoints(devices).into_iter().map(|(id, ..)| id).collect()
    };
    assert_eq!(
        ids(&devices),
        [
            "lab/learned-mac=00:00:5e:00:53:01",
            "lab/learned-mac=00:00:5e:00:53:02",
        ],
        "{devices:#?}"
    );
    let endpoint = &devices
        .iter()
        .find(|d| d.id.0 == "lab/learned-mac=00:00:5e:00:53:01")
        .unwrap();
    assert_eq!(endpoint.evidence, ["r2/forwarding/0"], "{endpoint:#?}");
    assert_eq!(endpoint.first_seen_ms, 1_000, "{endpoint:#?}");
    // With the first run's observations pruned, the endpoint still keeps its identifier.
    let pruned = derive_after(&devices, second);
    assert_eq!(ids(&pruned), ids(&devices), "{pruned:#?}");

    // Another switch learns the MAC address in a later run, while the first switch's list stays in
    // force: the two sightings are one endpoint, on the evidence of both.
    let first = query("r1", 1_000, &["00:00:5e:00:53:01"]);
    let other = query_of(OTHER_SWITCH, "r2", 2_000, &["00:00:5e:00:53:01"]);
    let both = derive_after(&[], first.into_iter().chain(other).collect());
    assert_eq!(
        endpoints(&both),
        [(
            "lab/learned-mac=00:00:5e:00:53:01".into(),
            learned_mac("00:00:5e:00:53:01"),
            vec![
                "r1/forwarding/0".into(),
                "r2/192.0.2.11/forwarding/0".into(),
            ],
        )],
        "{both:#?}"
    );
}

// Verifies: API-endpoints-joined-by-one-device G-5
#[test]
fn a_group_or_virtual_router_mac_address_founds_no_endpoint() {
    let named_none = [
        "01:00:5e:00:00:01",
        "ff:ff:ff:ff:ff:ff",
        "00:00:5e:00:01:01",
        "00:00:00:00:00:00",
        "",
    ];
    let devices = derive_after(&[], query("r1", 1_000, &named_none));
    assert_eq!(endpoints(&devices), [], "{devices:#?}");
    assert_eq!(devices.len(), 1, "{devices:#?}");
}

// Verifies: API-endpoints-joined-by-one-device G-5
#[test]
fn the_endpoints_of_the_same_entries_get_the_same_identifiers() {
    let observations = query("r1", 1_000, &["00:00:5e:00:53:02", "00:00:5e:00:53:01"]);
    let once = derive_after(&[], observations.clone());
    let twice = derive_after(&[], observations);
    assert_eq!(endpoints(&once), endpoints(&twice));
    assert_eq!(endpoints(&once).len(), 2, "{once:#?}");
}

const ZYXEL: &str = "1.3.6.1.4.1.890.1.15";

/// The observations of one query of a device: one subject, one run, one time.
struct Asked {
    run: String,
    at_ms: i64,
    subject: Vec<Identifier>,
    observations: Vec<Observation>,
}

impl Asked {
    /// The query of the device at the address, under that address and the other identifiers
    /// given: it answered.
    fn at(address: &str, (run, at_ms): (&str, i64), others: &[(&str, &str)]) -> Self {
        let mut subject = vec![Identifier::of("address", address)];
        subject.extend(
            others
                .iter()
                .map(|(kind, value)| Identifier::of(kind, value)),
        );
        let asked = Self {
            run: run.into(),
            at_ms,
            subject,
            observations: Vec::new(),
        };
        let reachable = Reachable {
            address: address.into(),
        };
        asked.with(("discovery.reachable", 1), reachable.encode_to_vec())
    }

    fn with(mut self, kind: (&str, u32), payload: Vec<u8>) -> Self {
        self.observations.push(Observation {
            id: format!(
                "{}/{}/{}",
                self.run,
                self.subject[0].value,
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

    /// Its interface of the index, with the MAC address.
    fn interface(self, index: u32, mac: &str) -> Self {
        let interface = Interface {
            index,
            name: format!("port{index}"),
            mac: mac.into(),
            ..Interface::default()
        };
        self.with(("inventory.interface", 1), interface.encode_to_vec())
    }

    /// An entry of its own forwarding table of the status given.
    fn forwarding(self, mac: &str, status: &str) -> Self {
        let entry = Forwarding {
            mac: mac.into(),
            interface_index: 0,
            bridge_port: 0,
            vlan: 0,
            status: status.into(),
        };
        self.with(("topology.forwarding", 1), entry.encode_to_vec())
    }

    /// An entry of its own resolution table, of the address to the MAC address, of the type.
    fn resolution(self, address: &str, mac: &str, kind: &str) -> Self {
        let entry = Resolution {
            address: address.into(),
            mac: mac.into(),
            interface_index: 1,
            r#type: kind.into(),
        };
        self.with(("net.resolution", 1), entry.encode_to_vec())
    }

    /// Its system answer of a Zyxel, and its chassis of the serial number.
    fn serial(self, serial: &str) -> Self {
        let system = System {
            object_id: ZYXEL.into(),
            ..System::default()
        };
        let chassis = Component {
            name: format!("Unit {serial}"),
            class: "chassis".into(),
            serial_number: serial.into(),
            ..Component::default()
        };
        self.with(("inventory.system", 1), system.encode_to_vec())
            .with(("inventory.component", 1), chassis.encode_to_vec())
    }
}

/// A split by hand of what holds the first identifiers from what holds the second.
fn split(id: &str, at_ms: i64, first: &[Identifier], second: &[Identifier]) -> Observation {
    let mut payload = Correction {
        first: first.to_vec(),
        second: second.to_vec(),
        ..Correction::default()
    };
    payload.set_action(Action::Split);
    Observation {
        id: id.into(),
        source: Some(Source {
            collector: String::new(),
            adapter: "by-hand".into(),
            run: String::new(),
        }),
        observed_at_ms: at_ms,
        scope: "lab".into(),
        subject: first.iter().chain(second).cloned().collect(),
        kind: Some(Kind::of("inventory.correction", 1)),
        complete: true,
        payload: payload.encode_to_vec(),
    }
}

/// Derives each batch in turn from every observation so far and the devices of the batch before,
/// and returns the devices after each batch.
fn derive_batches(batches: Vec<Vec<Observation>>) -> Vec<Vec<Device>> {
    let mut stored = Vec::new();
    let mut devices = Vec::new();
    let mut after = Vec::new();
    for batch in batches {
        stored.extend(batch);
        devices = derive_after(&devices, stored.clone());
        after.push(devices.clone());
    }
    after
}

/// The device that holds the identifier.
fn holding<'a>(devices: &'a [Device], kind: &str, value: &str) -> &'a Device {
    devices
        .iter()
        .find(|d| d.identifiers.contains(&Identifier::of(kind, value)))
        .unwrap_or_else(|| panic!("no device holds {kind}={value}: {devices:#?}"))
}

// Verifies: API-endpoints-joined-by-one-device G-5
#[test]
fn a_mac_address_a_device_holds_as_its_own_founds_no_endpoint() {
    let mac = "00:00:5e:00:53:10";
    let holders = [
        (
            "an interface",
            Asked::at(SWITCH, ("r1", 1_500), &[]).interface(2, mac),
        ),
        (
            "a base MAC address",
            Asked::at(SWITCH, ("r1", 1_500), &[("mac", mac)]),
        ),
        (
            "a chassis ID",
            Asked::at(SWITCH, ("r1", 1_500), &[("chassis-id", mac)]),
        ),
        (
            "a self entry",
            Asked::at(SWITCH, ("r1", 1_500), &[]).forwarding(mac, "self"),
        ),
    ];
    for (way, holder) in holders {
        // The other switch learned it earlier in the same run.
        let learned = query_of(OTHER_SWITCH, "r1", 1_000, &[mac]);
        let devices = derive_after(
            &[],
            learned.into_iter().chain(holder.observations).collect(),
        );
        assert_eq!(endpoints(&devices), [], "{way}: {devices:#?}");
        assert_eq!(devices.len(), 2, "{way}: {devices:#?}");
    }
    // A device queried in an earlier run holds it when the other switch learns it later.
    let holder = Asked::at(SWITCH, ("r1", 1_000), &[]).interface(2, mac);
    let learned = query_of(OTHER_SWITCH, "r2", 2_000, &[mac]);
    let devices = derive_after(
        &[],
        holder.observations.into_iter().chain(learned).collect(),
    );
    assert_eq!(endpoints(&devices), [], "{devices:#?}");
    assert_eq!(devices.len(), 2, "{devices:#?}");
}

// Verifies: API-endpoints-joined-by-one-device G-5
#[test]
fn a_mac_address_two_devices_hold_as_their_own_names_neither() {
    let mac = "00:00:5e:00:53:11";
    let first = Asked::at("192.0.2.30", ("r1", 1_000), &[]).interface(1, mac);
    let second = Asked::at("192.0.2.31", ("r1", 1_000), &[]).interface(1, mac);
    let learned = query_of(OTHER_SWITCH, "r1", 1_000, &[mac]);
    let observations: Vec<Observation> = first
        .observations
        .into_iter()
        .chain(second.observations)
        .chain(learned)
        .collect();
    let devices = derive_after(&[], observations);
    assert_eq!(endpoints(&devices), [], "{devices:#?}");
    assert_eq!(devices.len(), 3, "{devices:#?}");
}

/// The endpoint of `00:00:5e:00:53:12`, then the query at `192.0.2.20` of a device of the serial
/// number `S1` that lists that MAC address at its interface 2.
fn an_endpoint_then_its_query() -> Vec<Vec<Observation>> {
    let mac = "00:00:5e:00:53:12";
    let queried = Asked::at("192.0.2.20", ("r2", 2_000), &[])
        .serial("S1")
        .interface(2, mac);
    vec![query("r1", 1_000, &[mac]), queried.observations]
}

// Verifies: API-endpoints-joined-by-one-device G-5
#[test]
fn an_endpoint_that_answers_with_its_mac_address_keeps_its_identifier() {
    let after = derive_batches(an_endpoint_then_its_query());
    let endpoint = holding(&after[0], "learned-mac", "00:00:5e:00:53:12");
    assert_eq!(endpoint.id.0, "lab/learned-mac=00:00:5e:00:53:12");
    let devices = &after[1];
    assert_eq!(devices.len(), 2, "{devices:#?}");
    let device = holding(devices, "serial", "890:S1");
    assert_eq!(
        device.id.0, "lab/learned-mac=00:00:5e:00:53:12",
        "{device:#?}"
    );
    assert!(
        device
            .identifiers
            .contains(&Identifier::of("learned-mac", "00:00:5e:00:53:12")),
        "{device:#?}"
    );
    assert_eq!(device.first_seen_ms, 1_000, "{device:#?}");
    // The join names the two sides a split by hand undoes it by.
    let merge = device.merges.first().expect("a merge");
    assert_eq!(
        merge.by,
        Some(Identifier::of("learned-mac", "00:00:5e:00:53:12"))
    );
    assert_eq!(merge.held, learned_mac("00:00:5e:00:53:12"));
    assert_eq!(merge.joined, [Identifier::of("serial", "890:S1")]);
}

// Verifies: API-endpoints-joined-by-one-device G-5 G-13
#[test]
fn an_endpoint_split_by_hand_from_a_device_stays_apart() {
    let mut batches = an_endpoint_then_its_query();
    batches[1].push(split(
        "x1",
        2_500,
        &learned_mac("00:00:5e:00:53:12"),
        &[Identifier::of("serial", "890:S1")],
    ));
    let after = derive_batches(batches);
    let devices = &after[1];
    assert_eq!(devices.len(), 3, "{devices:#?}");
    let endpoint = holding(devices, "learned-mac", "00:00:5e:00:53:12");
    assert_eq!(endpoint.id.0, "lab/learned-mac=00:00:5e:00:53:12");
    assert!(endpoint.serial_numbers.is_empty(), "{endpoint:#?}");
    let device = holding(devices, "serial", "890:S1");
    assert_eq!(device.id.0, "lab/serial=890:S1", "{device:#?}");
}

// Verifies: API-endpoints-joined-by-one-device G-5
#[test]
fn a_second_device_that_lists_a_continued_endpoints_mac_address_stays_apart() {
    let mut batches = an_endpoint_then_its_query();
    let second = Asked::at("192.0.2.21", ("r3", 3_000), &[])
        .serial("S2")
        .interface(2, "00:00:5e:00:53:12");
    batches.push(second.observations);
    let after = derive_batches(batches);
    let devices = &after[2];
    assert_eq!(devices.len(), 3, "{devices:#?}");
    let continued = holding(devices, "serial", "890:S1");
    assert_eq!(continued.id.0, "lab/learned-mac=00:00:5e:00:53:12");
    let second = holding(devices, "serial", "890:S2");
    assert_eq!(second.id.0, "lab/serial=890:S2", "{second:#?}");
    assert!(
        !second.identifiers.iter().any(|i| i.kind == "learned-mac"),
        "{second:#?}"
    );
}

// Verifies: API-endpoints-joined-by-one-device G-5
#[test]
fn a_continued_endpoint_queried_again_stays_one_device() {
    let mut batches = an_endpoint_then_its_query();
    let again = Asked::at("192.0.2.20", ("r3", 3_000), &[])
        .serial("S1")
        .interface(2, "00:00:5e:00:53:12");
    batches.push(again.observations);
    let after = derive_batches(batches);
    let devices = &after[2];
    assert_eq!(devices.len(), 2, "{devices:#?}");
    let device = holding(devices, "serial", "890:S1");
    assert_eq!(
        device.id.0, "lab/learned-mac=00:00:5e:00:53:12",
        "{device:#?}"
    );
    assert!(
        device
            .identifiers
            .contains(&Identifier::of("learned-mac", "00:00:5e:00:53:12")),
        "{device:#?}"
    );
    let merge = device.merges.first().expect("a merge");
    assert_eq!(merge.held, learned_mac("00:00:5e:00:53:12"));
    assert_eq!(merge.joined, [Identifier::of("serial", "890:S1")]);
}

/// The query of the switch in the run, at the time, holding the MAC address by its interface 2
/// or, if `by_self`, by a `self` entry of its forwarding table.
fn holder_of(mac: &str, (run, at_ms): (&str, i64), by_self: bool) -> Vec<Observation> {
    let asked = Asked::at(SWITCH, (run, at_ms), &[]);
    let asked = if by_self {
        asked.forwarding(mac, "self")
    } else {
        asked.interface(2, mac)
    };
    asked.observations
}

// Verifies: API-endpoints-joined-by-one-device G-5
#[test]
fn a_mac_address_a_device_holds_stays_its_own_when_the_device_alone_is_queried_again() {
    let mac = "00:00:5e:00:53:13";
    for by_self in [false, true] {
        // The other switch learned it earlier in the run of the holder, and only the holder is
        // queried again in a later run: the other switch's list stays in force.
        let learned_first = vec![
            query_of(OTHER_SWITCH, "r1", 1_000, &[mac]),
            holder_of(mac, ("r1", 1_500), by_self),
            holder_of(mac, ("r2", 2_000), by_self),
        ];
        // The holder was queried before the other switch learned it, and again after.
        let held_first = vec![
            holder_of(mac, ("r1", 1_000), by_self),
            query_of(OTHER_SWITCH, "r2", 2_000, &[mac]),
            holder_of(mac, ("r3", 3_000), by_self),
        ];
        for (order, batches) in [("learned first", learned_first), ("held first", held_first)] {
            // Once both are stored, no endpoint appears.
            for (n, devices) in derive_batches(batches).iter().enumerate().skip(1) {
                assert_eq!(
                    endpoints(devices),
                    [],
                    "{order}, self {by_self}, batch {n}: {devices:#?}"
                );
            }
        }
    }
}

// Verifies: API-endpoints-joined-by-one-device G-5
#[test]
fn a_mac_address_a_device_no_longer_lists_founds_an_endpoint() {
    let (mac, other) = ("00:00:5e:00:53:16", "00:00:5e:00:53:17");
    for by_self in [false, true] {
        // The device lists the MAC address in r1 and another one in its place in r2. Another
        // switch learns the first in r3: no list in force lists it as the device's own.
        let after = derive_batches(vec![
            holder_of(mac, ("r1", 1_000), by_self),
            holder_of(other, ("r2", 2_000), by_self),
            query_of(OTHER_SWITCH, "r3", 3_000, &[mac]),
        ]);
        let devices = &after[2];
        let endpoint = holding(devices, "learned-mac", mac);
        assert_eq!(
            endpoint.id.0,
            format!("lab/learned-mac={mac}"),
            "self {by_self}: {devices:#?}"
        );
    }
}

// Verifies: API-endpoints-joined-by-one-device G-5
#[test]
fn a_mac_address_another_device_lists_is_not_held_by_a_device_that_no_longer_lists_it() {
    let (mac, other) = ("00:00:5e:00:53:18", "00:00:5e:00:53:19");
    // The device at the switch's address lists the MAC address in r1 and no longer in r2, when
    // another switch learns it. A second device lists it in r3. The second device's list does not
    // make the first device's sighting of r1 hold it again, so the endpoint of r2 stays founded,
    // and the second device joins it.
    let second = Asked::at("192.0.2.21", ("r3", 3_000), &[])
        .serial("S2")
        .interface(2, mac);
    let after = derive_batches(vec![
        holder_of(mac, ("r1", 1_000), false),
        holder_of(other, ("r2", 2_000), false)
            .into_iter()
            .chain(query_of(OTHER_SWITCH, "r2", 2_000, &[mac]))
            .collect(),
        second.observations,
    ]);
    let devices = &after[2];
    let device = holding(devices, "serial", "890:S2");
    assert_eq!(
        device.id.0,
        format!("lab/learned-mac={mac}"),
        "{devices:#?}"
    );
}

// Verifies: API-endpoints-joined-by-one-device G-5
#[test]
fn a_query_whose_interfaces_name_two_endpoints_joins_neither() {
    let (first, second) = ("00:00:5e:00:53:14", "00:00:5e:00:53:15");
    let queried = Asked::at("192.0.2.20", ("r2", 2_000), &[])
        .serial("S1")
        .interface(1, first)
        .interface(2, second);
    let after = derive_batches(vec![
        query("r1", 1_000, &[first, second]),
        queried.observations,
    ]);
    let devices = &after[1];
    // The switch, the two endpoints, and the queried device.
    assert_eq!(devices.len(), 4, "{devices:#?}");
    for mac in [first, second] {
        let endpoint = holding(devices, "learned-mac", mac);
        assert_eq!(endpoint.identifiers, learned_mac(mac), "{endpoint:#?}");
    }
    let device = holding(devices, "serial", "890:S1");
    assert_eq!(device.id.0, "lab/serial=890:S1", "{device:#?}");
}

/// The MAC address of the endpoint the queried devices of clause 11 list.
const KEPT: &str = "00:00:5e:00:53:12";

/// The switch's list of the run at the time, changed against run 1: it learned [`KEPT`] again,
/// and `00:00:5e:00:53:20` beside it, so it is stored anew and the list of run 1 leaves force.
fn changed_list(run: &str, at_ms: i64) -> Vec<Observation> {
    query(run, at_ms, &[KEPT, "00:00:5e:00:53:20"])
}

/// The query at the address of a device of the serial number in the run, at the time, whose
/// interfaces list the MAC addresses given, from interface 1 on.
fn device_listing(
    address: &str,
    run: (&str, i64),
    serial: &str,
    macs: &[&str],
) -> Vec<Observation> {
    (1..)
        .zip(macs)
        .fold(
            Asked::at(address, run, &[]).serial(serial),
            |asked, (index, mac)| asked.interface(index, mac),
        )
        .observations
}

/// The endpoint of [`KEPT`] in run 1, then in run 2, in one batch, the switch's changed list and
/// the first query of the device of the serial number `S1` that lists [`KEPT`], the device stored
/// first or last, then run 3 with both again. Returns the devices after each run.
fn an_endpoint_whose_device_answers_in_a_new_list(device_first: bool) -> Vec<Vec<Device>> {
    let run = |name: &str, at_ms: i64| -> Vec<Observation> {
        let switch = changed_list(name, at_ms);
        let device = device_listing("192.0.2.20", (name, at_ms + 100), "S1", &[KEPT]);
        if device_first {
            device.into_iter().chain(switch).collect()
        } else {
            switch.into_iter().chain(device).collect()
        }
    };
    derive_batches(vec![
        query("r1", 1_000, &[KEPT]),
        run("r2", 2_000),
        run("r3", 3_000),
    ])
}

/// Asserts that the device of the serial number `S1` holds the endpoint's identifier and first
/// time, and that no endpoint of [`KEPT`] stands beside it.
fn assert_continued(devices: &[Device]) {
    let device = holding(devices, "serial", "890:S1");
    assert_eq!(
        device.id.0,
        format!("lab/learned-mac={KEPT}"),
        "{devices:#?}"
    );
    assert_eq!(device.first_seen_ms, 1_000, "{device:#?}");
    assert!(device.aliases.is_empty(), "{device:#?}");
    // The switch, its second endpoint, and the device.
    assert_eq!(devices.len(), 3, "{devices:#?}");
}

// Verifies: API-endpoints-joined-by-one-device G-5
#[test]
fn an_endpoint_whose_device_answers_after_its_switch_in_a_new_list_keeps_its_identifier() {
    let after = an_endpoint_whose_device_answers_in_a_new_list(false);
    let endpoint = holding(&after[0], "learned-mac", KEPT);
    assert_eq!(endpoint.id.0, format!("lab/learned-mac={KEPT}"));
    assert_continued(&after[1]);
    // The device's next query, with the switch's list of that run, keeps it.
    assert_continued(&after[2]);
}

// Verifies: API-endpoints-joined-by-one-device G-5
#[test]
fn an_endpoint_whose_device_answers_before_its_switch_in_a_new_list_keeps_its_identifier() {
    let after = an_endpoint_whose_device_answers_in_a_new_list(true);
    assert_continued(&after[1]);
    assert_continued(&after[2]);
}

// Verifies: API-endpoints-joined-by-one-device G-5
#[test]
fn a_device_known_before_it_lists_an_endpoints_mac_address_does_not_continue_it() {
    // The device answers in run 2 without the interface, and lists it in run 3, the run of the
    // switch's changed list.
    let without = Asked::at("192.0.2.20", ("r2", 2_000), &[])
        .serial("S1")
        .observations;
    let with = device_listing("192.0.2.20", ("r3", 3_100), "S1", &[KEPT]);
    let third: Vec<Observation> = changed_list("r3", 3_000).into_iter().chain(with).collect();
    let after = derive_batches(vec![
        query("r1", 1_000, &[KEPT]),
        without.clone(),
        third.clone(),
    ]);
    let devices = &after[2];
    let device = holding(devices, "serial", "890:S1");
    assert_eq!(device.id.0, "lab/serial=890:S1", "{devices:#?}");
    assert!(device.aliases.is_empty(), "{device:#?}");
    // Derived together, the two reports are of a device founded in that derivation, which counts
    // as not known before: it continues the endpoint.
    let after = derive_batches(vec![
        query("r1", 1_000, &[KEPT]),
        without.into_iter().chain(third).collect(),
    ]);
    assert_continued(&after[1]);
}

// Verifies: API-endpoints-joined-by-one-device G-5
#[test]
fn a_query_whose_interfaces_name_two_earlier_endpoints_continues_neither() {
    let (first, second) = ("00:00:5e:00:53:14", "00:00:5e:00:53:15");
    let changed = query("r2", 2_000, &[first, second, "00:00:5e:00:53:20"]);
    let device = device_listing("192.0.2.20", ("r2", 2_100), "S1", &[first, second]);
    let after = derive_batches(vec![
        query("r1", 1_000, &[first, second]),
        changed.into_iter().chain(device).collect(),
    ]);
    let devices = &after[1];
    let device = holding(devices, "serial", "890:S1");
    assert_eq!(device.id.0, "lab/serial=890:S1", "{devices:#?}");
    assert!(device.aliases.is_empty(), "{device:#?}");

    // The device is asked at two addresses, and each report lists one of the two MAC addresses:
    // its two reports name two earlier endpoints, so it continues neither.
    let changed = query("r2", 2_000, &[first, second, "00:00:5e:00:53:20"]);
    let at_one = device_listing("192.0.2.20", ("r2", 2_100), "S1", &[first]);
    let at_other = device_listing("192.0.2.21", ("r2", 2_200), "S1", &[second]);
    let after = derive_batches(vec![
        query("r1", 1_000, &[first, second]),
        changed.into_iter().chain(at_one).chain(at_other).collect(),
    ]);
    let devices = &after[1];
    let device = holding(devices, "serial", "890:S1");
    assert_eq!(device.id.0, "lab/serial=890:S1", "{devices:#?}");
    assert!(device.aliases.is_empty(), "{device:#?}");

    // The first MAC address is held by two earlier devices as their `learned-mac`, the endpoint
    // and the device of `S9`, whose later query names it in its subject; the second by its
    // endpoint alone. Two earlier devices hold a MAC address of the query's interfaces.
    let known = Asked::at("192.0.2.30", ("r1", 1_000), &[])
        .serial("S9")
        .observations;
    let naming = Asked::at("192.0.2.30", ("r2", 2_000), &[("learned-mac", first)])
        .serial("S9")
        .observations;
    let changed = query("r3", 3_000, &[first, second, "00:00:5e:00:53:20"]);
    let device = device_listing("192.0.2.20", ("r3", 3_100), "S1", &[first, second]);
    let after = derive_batches(vec![
        query("r1", 1_000, &[first, second])
            .into_iter()
            .chain(known)
            .collect(),
        naming,
        changed.into_iter().chain(device).collect(),
    ]);
    let holders = after[1]
        .iter()
        .filter(|d| {
            d.identifiers
                .contains(&Identifier::of("learned-mac", first))
        })
        .count();
    assert_eq!(holders, 2, "{:#?}", after[1]);
    let devices = &after[2];
    let device = holding(devices, "serial", "890:S1");
    assert_eq!(device.id.0, "lab/serial=890:S1", "{devices:#?}");
    assert!(device.aliases.is_empty(), "{device:#?}");
}

// Verifies: API-endpoints-joined-by-one-device G-5 G-13
#[test]
fn an_endpoint_split_by_hand_from_its_device_is_not_continued_in_a_later_run() {
    let mut first = query("r1", 1_000, &[KEPT]);
    first.push(split(
        "x1",
        1_500,
        &learned_mac(KEPT),
        &[Identifier::of("serial", "890:S1")],
    ));
    let second = changed_list("r2", 2_000)
        .into_iter()
        .chain(device_listing("192.0.2.20", ("r2", 2_100), "S1", &[KEPT]))
        .collect();
    let after = derive_batches(vec![first, second]);
    let devices = &after[1];
    let device = holding(devices, "serial", "890:S1");
    assert_eq!(device.id.0, "lab/serial=890:S1", "{devices:#?}");
    assert!(device.aliases.is_empty(), "{device:#?}");
}

// Verifies: API-endpoints-joined-by-one-device G-5 G-13
#[test]
fn an_endpoint_split_by_hand_from_one_address_of_its_device_is_not_continued_by_another() {
    // The split keeps the endpoint apart from `192.0.2.21`. In run 2 the device of `S1` answers
    // at `192.0.2.20`, where it lists the MAC address, and at `192.0.2.21`, where it lists no
    // interface: the device holds both, so it does not continue the endpoint, in either order.
    for listing_first in [true, false] {
        let mut first = query("r1", 1_000, &[KEPT]);
        first.push(split(
            "x1",
            1_500,
            &learned_mac(KEPT),
            &[Identifier::of("address", "192.0.2.21")],
        ));
        let listing = device_listing("192.0.2.20", ("r2", 2_100), "S1", &[KEPT]);
        let other = Asked::at("192.0.2.21", ("r2", 2_100), &[])
            .serial("S1")
            .observations;
        let (one, two) = if listing_first {
            (listing, other)
        } else {
            (other, listing)
        };
        let second = changed_list("r2", 2_000)
            .into_iter()
            .chain(one)
            .chain(two)
            .collect();
        let after = derive_batches(vec![first, second]);
        let devices = &after[1];
        let device = holding(devices, "serial", "890:S1");
        assert_eq!(
            device.id.0, "lab/serial=890:S1",
            "listing first: {listing_first}: {devices:#?}"
        );
        assert!(device.aliases.is_empty(), "{device:#?}");
    }
}

// Verifies: API-endpoints-joined-by-one-device G-5
#[test]
fn a_second_device_that_lists_a_continued_endpoints_mac_address_in_a_new_list_stays_apart() {
    // The endpoint joins a first device by clause 8 in run 2: the device of `S1`, or one known by
    // its base MAC address, a medium identifier. In run 3 the switch stores a changed list, and
    // the device of `S2` lists the MAC address: the earlier device holds the `learned-mac` beside
    // a strong or medium identifier. Its query is stamped at the time given.
    let base_mac = "00:00:5e:00:53:31";
    let by_base_mac = Asked::at("192.0.2.20", ("r2", 2_000), &[("mac", base_mac)])
        .interface(2, KEPT)
        .observations;
    let firsts = [
        (an_endpoint_then_its_query(), ("serial", "890:S1")),
        (
            vec![query("r1", 1_000, &[KEPT]), by_base_mac],
            ("mac", base_mac),
        ),
    ];
    for (batches, (kind, value)) in firsts {
        // Stamped after the first device's query, and, by a collector whose clock runs behind,
        // before it, so that it is seen first.
        for at_ms in [3_100, 1_900] {
            let mut batches = batches.clone();
            batches.push(
                changed_list("r3", 3_000)
                    .into_iter()
                    .chain(device_listing("192.0.2.21", ("r3", at_ms), "S2", &[KEPT]))
                    .collect(),
            );
            let devices = derive_batches(batches).remove(2);
            let continued = holding(&devices, kind, value);
            assert_eq!(
                continued.id.0,
                format!("lab/learned-mac={KEPT}"),
                "{kind} at {at_ms}: {devices:#?}"
            );
            let second = holding(&devices, "serial", "890:S2");
            assert_eq!(
                second.id.0, "lab/serial=890:S2",
                "{kind} at {at_ms}: {devices:#?}"
            );
            assert!(second.aliases.is_empty(), "{kind} at {at_ms}: {second:#?}");
        }
    }
}

// Verifies: API-endpoints-joined-by-one-device G-5
#[test]
fn two_devices_that_first_answer_in_the_run_of_a_new_list_continue_the_endpoint_once() {
    // The device of `S1` is stamped first, then the one of `S2`, and then the other way round.
    for (first, second) in [("S1", "S2"), ("S2", "S1")] {
        let run: Vec<Observation> = changed_list("r2", 2_000)
            .into_iter()
            .chain(device_listing("192.0.2.20", ("r2", 2_100), first, &[KEPT]))
            .chain(device_listing("192.0.2.21", ("r2", 2_200), second, &[KEPT]))
            .collect();
        let after = derive_batches(vec![query("r1", 1_000, &[KEPT]), run]);
        let devices = &after[1];
        let continued = holding(devices, "serial", &format!("890:{first}"));
        assert_eq!(
            continued.id.0,
            format!("lab/learned-mac={KEPT}"),
            "{devices:#?}"
        );
        let other = holding(devices, "serial", &format!("890:{second}"));
        assert_eq!(
            other.id.0,
            format!("lab/serial=890:{second}"),
            "{devices:#?}"
        );
        assert!(other.aliases.is_empty(), "{other:#?}");
    }
}

/// The endpoint of [`KEPT`] in run 1, a device known by weak identifiers alone at
/// `192.0.2.20` that lists it in run 2, and a second such device at `192.0.2.21` that lists it in
/// run 3, stamped at the time given, while the list of run 1 is in force. Returns the devices
/// after each run.
fn two_weak_devices_list_an_endpoints_mac_address(second_at_ms: i64) -> Vec<Vec<Device>> {
    let first = Asked::at("192.0.2.20", ("r2", 2_000), &[]).interface(2, KEPT);
    let second = Asked::at("192.0.2.21", ("r3", second_at_ms), &[]).interface(2, KEPT);
    derive_batches(vec![
        query("r1", 1_000, &[KEPT]),
        first.observations,
        second.observations,
    ])
}

// Verifies: API-endpoints-joined-by-one-device G-5 Q-3
/// Clause 8 joins only an endpoint that no sighting of a query has joined yet: the first device
/// known by weak identifiers alone that lists the endpoint's MAC address joins it, and a second
/// such device at another address founds a device of its own. The order is the order seen: where
/// a clock that runs behind stamps the second device's sighting before the first's, the second
/// joins the endpoint and the first founds a device of its own.
#[test]
fn a_second_device_known_by_weak_identifiers_alone_founds_its_own_device() {
    // Stamped after the first device's query, and before it.
    for (second_at_ms, joining, apart) in [
        (3_000, "192.0.2.20", "192.0.2.21"),
        (1_900, "192.0.2.21", "192.0.2.20"),
    ] {
        let after = two_weak_devices_list_an_endpoints_mac_address(second_at_ms);
        let joined = holding(&after[1], "address", "192.0.2.20");
        assert_eq!(
            joined.id.0,
            format!("lab/learned-mac={KEPT}"),
            "{:#?}",
            after[1]
        );
        let devices = &after[2];
        // The switch, the endpoint joined by one device, and the other device.
        assert_eq!(devices.len(), 3, "at {second_at_ms}: {devices:#?}");
        let joined = holding(devices, "address", joining);
        assert_eq!(
            joined.id.0,
            format!("lab/learned-mac={KEPT}"),
            "at {second_at_ms}: {devices:#?}"
        );
        assert!(
            !joined
                .identifiers
                .contains(&Identifier::of("address", apart)),
            "at {second_at_ms}: {devices:#?}"
        );
        let other = holding(devices, "address", apart);
        assert_eq!(
            other.id.0,
            format!("lab/address={apart}"),
            "at {second_at_ms}: {devices:#?}"
        );
        assert!(
            !other.identifiers.iter().any(|i| i.kind == "learned-mac"),
            "at {second_at_ms}: {other:#?}"
        );
        assert!(other.aliases.is_empty(), "at {second_at_ms}: {other:#?}");
        assert!(other.merges.is_empty(), "at {second_at_ms}: {other:#?}");
    }
}

// Verifies: API-endpoints-joined-by-one-device G-5
/// Where the earlier results hold both devices as the one endpoint, as clause 8 joined them before
/// this ADR, the next derivation gives the endpoint's identifier to the first device, whose
/// sighting was seen first, and the second founds a device of its own (clause 14 of
/// API-neighbours-end-at-their-endpoint). The earlier results are built from the devices of
/// this ADR, the second device's identifiers and evidence merged into the endpoint.
#[test]
fn two_weak_devices_earlier_held_as_one_endpoint_come_apart_with_the_first_keeping_it() {
    let after = two_weak_devices_list_an_endpoints_mac_address(3_000);
    let mut earlier = after[2].clone();
    let at = |devices: &[Device], address: &str| {
        devices
            .iter()
            .position(|d| d.identifiers.contains(&Identifier::of("address", address)))
            .expect("a device at the address")
    };
    let second = earlier.remove(at(&earlier, "192.0.2.21"));
    let joined = at(&earlier, "192.0.2.20");
    earlier[joined].identifiers.extend(second.identifiers);
    earlier[joined].evidence.extend(second.evidence);
    earlier[joined].evidence.sort();
    let first = Asked::at("192.0.2.20", ("r2", 2_000), &[]).interface(2, KEPT);
    let second = Asked::at("192.0.2.21", ("r3", 3_000), &[]).interface(2, KEPT);
    let observations = query("r1", 1_000, &[KEPT])
        .into_iter()
        .chain(first.observations)
        .chain(second.observations)
        .collect();
    let devices = derive_after(&earlier, observations);
    let joined = holding(&devices, "address", "192.0.2.20");
    assert_eq!(
        joined.id.0,
        format!("lab/learned-mac={KEPT}"),
        "{devices:#?}"
    );
    let second = holding(&devices, "address", "192.0.2.21");
    assert_eq!(second.id.0, "lab/address=192.0.2.21", "{devices:#?}");
    assert!(second.aliases.is_empty(), "{second:#?}");
    // The same devices as a derivation without those earlier results.
    assert_eq!(devices, after[2]);
}

const ROUTER: &str = "192.0.2.1";

/// The query of the router in the run: it answered, and its resolution table, read to its end,
/// holds an entry of each address to each MAC address, of each type given.
fn router(run: (&str, i64), entries: &[(&str, &str, &str)]) -> Vec<Observation> {
    entries
        .iter()
        .fold(
            Asked::at(ROUTER, run, &[]),
            |asked, (address, mac, kind)| asked.resolution(address, mac, kind),
        )
        .observations
}

/// The addresses a device lists as resolved, each with its MAC address and evidence.
fn resolved(device: &Device) -> Vec<(String, String, Vec<String>)> {
    device
        .resolved
        .iter()
        .map(|r| (r.address.clone(), r.mac.clone(), r.evidence.clone()))
        .collect()
}

fn entry(address: &str, mac: &str, evidence: &[&str]) -> (String, String, Vec<String>) {
    let evidence = evidence.iter().map(|&e| e.to_owned()).collect();
    (address.to_owned(), mac.to_owned(), evidence)
}

/// A switch learned `00:00:5e:00:53:30` in r1, and the router resolves `192.0.2.30` and
/// `198.51.100.30`, an address outside the allowed ranges, to it.
fn an_endpoint_and_its_resolution_entries() -> Vec<Observation> {
    let mac = "00:00:5e:00:53:30";
    let mut observations = query("r1", 1_000, &[mac]);
    observations.extend(router(
        ("r1", 1_000),
        &[
            ("192.0.2.30", mac, "dynamic"),
            ("198.51.100.30", mac, "static"),
        ],
    ));
    observations
}

// Verifies: API-endpoints-joined-by-one-device G-10
#[test]
fn a_device_lists_the_addresses_resolved_to_its_mac_address_apart_from_its_own() {
    let mac = "00:00:5e:00:53:30";
    let devices = derive_after(&[], an_endpoint_and_its_resolution_entries());
    let endpoint = holding(&devices, "learned-mac", mac);
    assert_eq!(
        resolved(endpoint),
        [
            entry("192.0.2.30", mac, &["r1/192.0.2.1/1"]),
            entry("198.51.100.30", mac, &["r1/192.0.2.1/2"]),
        ],
        "{endpoint:#?}"
    );
    assert!(endpoint.addresses.is_empty(), "{endpoint:#?}");
    assert_eq!(endpoint.identifiers, learned_mac(mac), "{endpoint:#?}");
    // The switch, the router, and the endpoint.
    assert_eq!(devices.len(), 3, "{devices:#?}");
}

// Verifies: API-endpoints-joined-by-one-device G-10
#[test]
fn a_queried_device_lists_the_addresses_resolved_to_its_interfaces_mac_address() {
    let mac = "00:00:5e:00:53:32";
    let queried = Asked::at("192.0.2.20", ("r1", 1_000), &[]).interface(2, mac);
    let observations: Vec<Observation> = queried
        .observations
        .into_iter()
        .chain(router(("r1", 1_000), &[("192.0.2.32", mac, "dynamic")]))
        .collect();
    let devices = derive_after(&[], observations);
    assert_eq!(endpoints(&devices), [], "{devices:#?}");
    let device = holding(&devices, "address", "192.0.2.20");
    assert_eq!(
        resolved(device),
        [entry("192.0.2.32", mac, &["r1/192.0.2.1/1"])],
        "{device:#?}"
    );
    assert_eq!(device.addresses, ["192.0.2.20"], "{device:#?}");
    // The router lists none: the MAC address is not its own.
    let router = holding(&devices, "address", ROUTER);
    assert_eq!(resolved(router), [], "{router:#?}");
    assert_eq!(devices.len(), 2, "{devices:#?}");
}

// Verifies: API-endpoints-joined-by-one-device G-10 G-13
#[test]
fn an_endpoint_whose_mac_address_a_device_holds_as_its_own_lists_no_resolved_address() {
    let mac = "00:00:5e:00:53:34";
    let queried = Asked::at("192.0.2.20", ("r2", 2_000), &[])
        .serial("S1")
        .interface(2, mac);
    let mut second = queried.observations;
    second.push(split(
        "x1",
        2_500,
        &learned_mac(mac),
        &[Identifier::of("serial", "890:S1")],
    ));
    second.extend(router(("r2", 2_000), &[("192.0.2.34", mac, "dynamic")]));
    let after = derive_batches(vec![query("r1", 1_000, &[mac]), second]);
    let devices = &after[1];
    // The switch, the endpoint, the device, and the router.
    assert_eq!(devices.len(), 4, "{devices:#?}");
    let endpoint = holding(devices, "learned-mac", mac);
    assert_eq!(endpoint.id.0, format!("lab/learned-mac={mac}"));
    assert_eq!(resolved(endpoint), [], "{endpoint:#?}");
    let device = holding(devices, "serial", "890:S1");
    assert_eq!(
        resolved(device),
        [entry("192.0.2.34", mac, &["r2/192.0.2.1/1"])],
        "{device:#?}"
    );
}

// Verifies: API-endpoints-joined-by-one-device G-10
#[test]
fn a_resolved_address_goes_with_its_entry() {
    let mac = "00:00:5e:00:53:30";
    // The router's table of r2, read to its end, holds the entry outside the allowed ranges alone.
    let later = router(("r2", 2_000), &[("198.51.100.30", mac, "static")]);
    // Its table of r3, read to its end, holds no entry.
    let empty = Asked::at(ROUTER, ("r3", 3_000), &[])
        .with(("net.resolution", 1), Vec::new())
        .observations;
    let after = derive_batches(vec![an_endpoint_and_its_resolution_entries(), later, empty]);
    let endpoint = holding(&after[1], "learned-mac", mac);
    assert_eq!(
        resolved(endpoint),
        [entry("198.51.100.30", mac, &["r2/192.0.2.1/1"])],
        "{endpoint:#?}"
    );
    let endpoint = holding(&after[2], "learned-mac", mac);
    assert_eq!(resolved(endpoint), [], "{endpoint:#?}");
}

// Verifies: API-endpoints-joined-by-one-device API-neighbours-end-at-their-endpoint G-10
#[test]
fn a_resolved_address_recognizes_no_device() {
    let mac = "00:00:5e:00:53:31";
    let weak = |run: (&str, i64)| Asked::at("192.0.2.31", run, &[]).observations;
    let first: Vec<Observation> = weak(("r1", 1_000))
        .into_iter()
        .chain(router(("r1", 1_000), &[("192.0.2.31", mac, "dynamic")]))
        .collect();
    // The weak device is asked at its address again in a later run.
    let after = derive_batches(vec![first, weak(("r2", 2_000))]);
    for (n, devices) in after.iter().enumerate() {
        // The weak device, the router, and the endpoint.
        assert_eq!(devices.len(), 3, "batch {n}: {devices:#?}");
        let endpoint = holding(devices, "learned-mac", mac);
        assert_eq!(
            endpoint.identifiers,
            learned_mac(mac),
            "batch {n}: {endpoint:#?}"
        );
        assert_eq!(
            endpoint.evidence,
            ["r1/192.0.2.1/1"],
            "batch {n}: {endpoint:#?}"
        );
        assert!(endpoint.addresses.is_empty(), "batch {n}: {endpoint:#?}");
        assert_eq!(
            resolved(endpoint),
            [entry("192.0.2.31", mac, &["r1/192.0.2.1/1"])],
            "batch {n}: {endpoint:#?}"
        );
        let device = holding(devices, "address", "192.0.2.31");
        assert_eq!(
            device.id.0, "lab/address=192.0.2.31",
            "batch {n}: {device:#?}"
        );
        assert_eq!(resolved(device), [], "batch {n}: {device:#?}");
    }
}

// Verifies: API-endpoints-joined-by-one-device G-10
#[test]
fn only_learned_forwarding_entries_and_dynamic_or_static_resolution_entries_count() {
    let mut switch = Asked::at(SWITCH, ("r1", 1_000), &[]);
    for (n, status) in ["static", "invalid", "other"].iter().enumerate() {
        switch = switch.forwarding(&format!("00:00:5e:00:53:4{n}"), status);
    }
    let mut observations = switch.observations;
    observations.extend(router(
        ("r1", 1_000),
        &[
            ("192.0.2.43", "00:00:5e:00:53:43", "invalid"),
            ("192.0.2.44", "00:00:5e:00:53:44", "local"),
            ("192.0.2.45", "00:00:5e:00:53:45", "other"),
            ("192.0.2.46", "00:00:5e:00:53:46", ""),
        ],
    ));
    let devices = derive_after(&[], observations);
    assert_eq!(endpoints(&devices), [], "{devices:#?}");
    assert_eq!(devices.len(), 2, "{devices:#?}");
    for device in &devices {
        assert_eq!(resolved(device), [], "{device:#?}");
    }
}

// Verifies: API-endpoints-joined-by-one-device G-10
#[test]
fn a_learned_mac_address_two_devices_hold_lists_its_addresses_at_neither() {
    let mac = "00:00:5e:00:53:50";
    let mut observations = query("r1", 1_000, &[mac]);
    observations.extend(router(("r1", 1_000), &[("192.0.2.50", mac, "dynamic")]));
    observations.extend(
        Asked::at("192.0.2.20", ("r1", 1_000), &[])
            .serial("S1")
            .observations,
    );
    // A later query of the device names the MAC address in its subject as a `learned-mac`, so the
    // device holds it beside the endpoint.
    observations.extend(
        Asked::at("192.0.2.20", ("r2", 2_000), &[("learned-mac", mac)])
            .serial("S1")
            .observations,
    );
    let devices = derive_after(&[], observations);
    let learned = Identifier::of("learned-mac", mac);
    let holders = devices
        .iter()
        .filter(|d| d.identifiers.contains(&learned))
        .count();
    assert_eq!(holders, 2, "{devices:#?}");
    for device in &devices {
        assert_eq!(resolved(device), [], "{device:#?}");
    }
}

// Verifies: API-endpoints-joined-by-one-device G-10
#[test]
fn a_mac_address_two_devices_hold_as_their_own_lists_its_addresses_at_neither() {
    let mac = "00:00:5e:00:53:51";
    let first = Asked::at("192.0.2.30", ("r1", 1_000), &[]).interface(1, mac);
    let second = Asked::at("192.0.2.31", ("r1", 1_000), &[]).interface(1, mac);
    let observations: Vec<Observation> = first
        .observations
        .into_iter()
        .chain(second.observations)
        .chain(router(("r1", 1_000), &[("192.0.2.51", mac, "dynamic")]))
        .collect();
    let devices = derive_after(&[], observations);
    // The two devices and the router.
    assert_eq!(devices.len(), 3, "{devices:#?}");
    for device in &devices {
        assert_eq!(resolved(device), [], "{device:#?}");
    }
}

// Verifies: API-endpoints-joined-by-one-device G-10
#[test]
fn an_entry_whose_address_is_empty_lists_no_address() {
    let mac = "00:00:5e:00:53:52";
    let observations = router(
        ("r1", 1_000),
        &[("", mac, "dynamic"), ("192.0.2.52", mac, "dynamic")],
    );
    let devices = derive_after(&[], observations);
    let endpoint = holding(&devices, "learned-mac", mac);
    assert_eq!(
        resolved(endpoint),
        [entry("192.0.2.52", mac, &["r1/192.0.2.1/2"])],
        "{endpoint:#?}"
    );
}

// Verifies: API-endpoints-joined-by-one-device G-10
#[test]
fn an_address_two_routers_resolve_is_listed_once_with_both_entries_in_either_order() {
    let mac = "00:00:5e:00:53:53";
    let first = router(("r1", 1_000), &[("192.0.2.53", mac, "dynamic")]);
    let second = Asked::at("192.0.2.2", ("r1", 1_000), &[])
        .resolution("192.0.2.53", mac, "dynamic")
        .resolution("192.0.2.54", mac, "static")
        .observations;
    let expected = [
        entry("192.0.2.53", mac, &["r1/192.0.2.1/1", "r1/192.0.2.2/1"]),
        entry("192.0.2.54", mac, &["r1/192.0.2.2/2"]),
    ];
    let orders = [
        first.iter().chain(&second).cloned().collect::<Vec<_>>(),
        second.iter().chain(&first).cloned().collect(),
    ];
    for (n, observations) in orders.into_iter().enumerate() {
        let devices = derive_after(&[], observations);
        // The two routers and the endpoint.
        assert_eq!(devices.len(), 3, "order {n}: {devices:#?}");
        let endpoint = holding(&devices, "learned-mac", mac);
        assert_eq!(resolved(endpoint), expected, "order {n}: {endpoint:#?}");
    }
}

/// The recordings of the Zyxel GS1915-26HPv2, by SNMPv2c and by SNMPv3, each by its file name.
const RECORDINGS: [(&str, &str); 2] = [
    (
        "zyxel-gs1915-26hpv2.v2c.hex",
        include_str!("../../simulator/recorded/zyxel-gs1915-26hpv2.v2c.hex"),
    ),
    (
        "zyxel-gs1915-26hpv2.v3.hex",
        include_str!("../../simulator/recorded/zyxel-gs1915-26hpv2.v3.hex"),
    ),
];

/// The observations of a recording, as `simulator record` wrote them, anonymized, in the order
/// stored: each line that is no comment is one envelope in hex.
fn recorded(recording: &str) -> Vec<Observation> {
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

/// The payloads of the kind among the observations.
fn payloads<M: Message + Default>(observations: &[Observation], kind: (&str, u32)) -> Vec<M> {
    observations
        .iter()
        .filter(|o| o.kind == Some(Kind::of(kind.0, kind.1)))
        .map(|o| M::decode(o.payload.as_slice()).unwrap())
        .collect()
}

// Verifies: API-endpoints-joined-by-one-device API-neighbours-end-at-their-endpoint G-5 G-10 Q-6
/// What the Zyxel gives. It answers Q-BRIDGE-MIB: each forwarding entry names its VLAN, which
/// BRIDGE-MIB leaves unknown, and each is learned. Each of the 17 MAC addresses it learned founds
/// an endpoint, the chassis MAC address of its neighbour, which is not queried, among them. That
/// endpoint holds no identifier but its `learned-mac` and was asked at no address, so the report
/// of the neighbour ends at it (API-neighbours-end-at-their-endpoint §23). Its resolution table
/// holds two entries of the type `dynamic`, each listed at its endpoint, and three of the type
/// `other`, two of them without an address, which list nothing.
#[test]
fn recorded_zyxel_forwarding_table_gives_its_endpoints() {
    let learned: Vec<String> = (0x02..=0x12)
        .map(|n| format!("02:00:00:00:00:{n:02x}"))
        .collect();
    for (file, recording) in RECORDINGS {
        let observations = recorded(recording);
        let entries: Vec<Forwarding> = payloads(&observations, ("topology.forwarding", 1));
        assert_eq!(entries.len(), 17, "{file}");
        assert!(
            entries.iter().all(|e| e.vlan == 1 && e.status == "learned"),
            "{file}: {entries:#?}"
        );
        let table: Vec<Resolution> = payloads(&observations, ("net.resolution", 1));
        assert_eq!(
            table
                .iter()
                .map(|r| (r.r#type.as_str(), r.address.is_empty()))
                .collect::<Vec<_>>(),
            [
                ("dynamic", false),
                ("dynamic", false),
                ("other", false),
                ("other", true),
                ("other", true),
            ],
            "{file}"
        );

        let devices = derive_after(&[], observations);
        assert_eq!(
            endpoints(&devices)
                .into_iter()
                .map(|(id, identifiers, _)| (id, identifiers))
                .collect::<Vec<_>>(),
            learned
                .iter()
                .map(|mac| (format!("lab/learned-mac={mac}"), learned_mac(mac)))
                .collect::<Vec<_>>(),
            "{file}"
        );
        let neighbour = devices
            .iter()
            .find(|d| d.id.0 == "lab/learned-mac=02:00:00:00:00:02")
            .unwrap();
        assert!(
            neighbour.address_history.is_empty(),
            "{file}: {neighbour:#?}"
        );
        // The switch and its endpoints.
        assert_eq!(devices.len(), 18, "{file}: {devices:#?}");
        let listed: Vec<(&str, &str, &str)> = devices
            .iter()
            .flat_map(|d| {
                d.resolved
                    .iter()
                    .map(|r| (d.id.0.as_str(), r.address.as_str(), r.mac.as_str()))
            })
            .collect();
        assert_eq!(
            listed,
            [
                (
                    "lab/learned-mac=02:00:00:00:00:0d",
                    "192.0.2.4",
                    "02:00:00:00:00:0d"
                ),
                (
                    "lab/learned-mac=02:00:00:00:00:0f",
                    "192.0.2.3",
                    "02:00:00:00:00:0f"
                ),
            ],
            "{file}"
        );
    }
}
