//! A recording of `simulator record` read back derives, through the inventory and the topology as
//! `app` wires them, what the stored observations derive: the anonymizer makes up the MAC address
//! of a forwarding entry as that of the interface or the endpoint it names, so an entry still
//! names the same device; and it makes up each value within the class its readers ask, so a value
//! that names no device names none read back either. The tests live here, as only `app` may name
//! both the simulator, which wires adapters, and `core-app` (ARC-ports-and-adapters §3). The MAC
//! addresses are of RFC 7042 for documentation, and the addresses of RFC 5737's
//! `198.51.100.0/24`, which the anonymizer reads as real; a virtual, a link-local, and a loopback
//! one are of the forms the anonymizer makes up.

use core_app::{DeriveInput, Deriver};
use core_model::kinds;
use core_model::schema::inventory::interface::v1::Interface;
use core_model::schema::net::resolution::v1::Resolution;
use core_model::schema::topology::forwarding::v1::Forwarding;
use core_model::topology::State;
use core_model::{Identifier, Kind, Observation, Source};
use prost::Message;
use simulator::recording::{anonymize, parse, render};

const SWITCH_MAC: &str = "00:00:5e:00:53:10";
const ENDPOINT_MAC: &str = "00:00:5e:00:53:01";
/// A multicast MAC address of RFC 7042 for documentation, which names no device.
const MULTICAST_MAC: &str = "01:00:5e:90:10:01";
/// A virtual MAC address of a VRRP router group, which names no device.
const VRRP_MAC: &str = "00:00:5e:00:01:07";
const SWITCH: &str = "198.51.100.10";
const ENDPOINT: &str = "198.51.100.30";

/// What a database stores of one switch's query: its port 5, named `eth5` as the anonymizer names
/// it so that the name stays, holds its MAC address; its forwarding table holds that MAC address
/// as its own and the endpoint's, a multicast group's, and a router group's as learned at port 5;
/// its resolution table resolves the endpoint's address.
fn stored() -> Vec<Observation> {
    let forwarding = |mac: &str, port: u32, status: &str| Forwarding {
        mac: mac.into(),
        interface_index: port,
        bridge_port: port,
        vlan: 1,
        status: status.into(),
    };
    let payloads = [
        (
            kinds::INTERFACE,
            Interface {
                index: 5,
                name: "eth5".into(),
                r#type: 6,
                mac: SWITCH_MAC.into(),
                ..Interface::default()
            }
            .encode_to_vec(),
        ),
        (
            kinds::FORWARDING,
            forwarding(SWITCH_MAC, 0, "self").encode_to_vec(),
        ),
        (
            kinds::FORWARDING,
            forwarding(ENDPOINT_MAC, 5, "learned").encode_to_vec(),
        ),
        (
            kinds::FORWARDING,
            forwarding(MULTICAST_MAC, 5, "learned").encode_to_vec(),
        ),
        (
            kinds::FORWARDING,
            forwarding(VRRP_MAC, 5, "learned").encode_to_vec(),
        ),
        (
            kinds::RESOLUTION,
            Resolution {
                address: ENDPOINT.into(),
                mac: ENDPOINT_MAC.into(),
                interface_index: 1,
                r#type: "dynamic".into(),
            }
            .encode_to_vec(),
        ),
    ];
    payloads
        .into_iter()
        .enumerate()
        .map(|(n, (kind, payload))| Observation {
            id: format!("scout/run-1/{SWITCH}/{n}"),
            source: Some(Source {
                collector: "scout".into(),
                adapter: "snmp".into(),
                run: "run-1".into(),
            }),
            observed_at_ms: 1_000,
            scope: "lab".into(),
            subject: vec![Identifier::of("address", SWITCH)],
            kind: Some(Kind::of(kind.0, kind.1)),
            complete: true,
            payload,
        })
        .collect()
}

/// The endpoints the inventory derives from the observations, each with its identifiers and the
/// addresses resolved to it, and the derived links the topology derives from them, as text.
fn endpoints_and_derived_links(observations: &[Observation]) -> String {
    let input = DeriveInput {
        scope: "lab".into(),
        observations: observations.to_vec(),
        ..DeriveInput::default()
    };
    let devices = mod_inventory::Inventory.derive(&input).devices;
    let endpoints: Vec<_> = devices
        .iter()
        .filter(|d| {
            d.identifiers
                .iter()
                .any(|i| i.kind == kinds::identifier::LEARNED_MAC)
        })
        .map(|d| (&d.id, &d.identifiers, &d.resolved))
        .collect();
    let topology = mod_topology::Links
        .derive(&DeriveInput {
            devices: devices.clone(),
            ..input
        })
        .topology;
    let links: Vec<_> = topology
        .links
        .iter()
        .filter(|l| l.state == State::Derived)
        .collect();
    format!("{endpoints:#?}\n{links:#?}")
}

// Verifies: Q-6
/// The recording read back derives the one endpoint and its derived link that the stored
/// observations derive, its values replaced by the made-up ones; the switch's own MAC address, the
/// multicast one, and the router group's found no endpoint in either, as the made-up ones of the
/// latter two name no device either.
#[test]
fn a_recording_of_entries_derives_the_same_endpoints() {
    let before = endpoints_and_derived_links(&stored());
    assert!(before.contains(ENDPOINT_MAC), "{before}");
    for mac in [SWITCH_MAC, MULTICAST_MAC, VRRP_MAC] {
        assert!(!before.contains(&format!("={mac}")), "{before}");
    }
    assert_eq!(before.matches("state: Derived").count(), 1, "{before}");
    let recording = render("test", &anonymize(&stored()).unwrap());
    let after = endpoints_and_derived_links(&parse(&recording).unwrap().1);
    let made_up = [
        (SWITCH, "192.0.2.1"),
        (ENDPOINT, "192.0.2.2"),
        (SWITCH_MAC, "02:00:00:00:00:01"),
        (ENDPOINT_MAC, "02:00:00:00:00:02"),
        (MULTICAST_MAC, "03:00:00:00:00:01"),
        (VRRP_MAC, "00:00:5e:00:01:01"),
    ];
    let expected = made_up
        .iter()
        .fold(before, |text, (real, made)| text.replace(real, made));
    assert_eq!(after, expected);
}

/// A second virtual MAC address of a VRRP router group.
const VRRP_MAC_2: &str = "00:00:5e:00:01:08";

/// An observation of the switch's query, of the kind and the payload given, with the subject
/// given.
fn of_switch(
    n: usize,
    subject: &[(&str, &str)],
    kind: (&str, u32),
    payload: Vec<u8>,
) -> Observation {
    Observation {
        id: format!("scout/run-1/{SWITCH}/{n}"),
        source: Some(Source {
            collector: "scout".into(),
            adapter: "snmp".into(),
            run: "run-1".into(),
        }),
        observed_at_ms: 1_000,
        scope: "lab".into(),
        subject: subject.iter().map(|(k, v)| Identifier::of(k, v)).collect(),
        kind: Some(Kind::of(kind.0, kind.1)),
        complete: true,
        payload,
    }
}

/// Every device the inventory derives from the observations and the topology the topology
/// derives from them, links of every state and placeholders among it, as text.
fn devices_and_topology(observations: &[Observation]) -> String {
    let input = DeriveInput {
        scope: "lab".into(),
        observations: observations.to_vec(),
        ..DeriveInput::default()
    };
    let devices = mod_inventory::Inventory.derive(&input).devices;
    let topology = mod_topology::Links
        .derive(&DeriveInput {
            devices: devices.clone(),
            ..input
        })
        .topology;
    format!("{devices:#?}\n{topology:#?}")
}

/// What the observations derive, and what their recording read back derives with the made-up
/// values put back by the real ones they stand for.
fn derived_before_and_after(stored: &[Observation], made_up: &[(&str, &str)]) -> (String, String) {
    let before = devices_and_topology(stored);
    let recording = render("test", &anonymize(stored).unwrap());
    let after = devices_and_topology(&parse(&recording).unwrap().1);
    let after = made_up
        .iter()
        .fold(after, |text, (real, made)| text.replace(made, real));
    (before, after)
}

/// A neighbour seen by LLDP at the switch's local port given, by its chassis ID and its
/// management addresses.
fn neighbour(chassis_id: &str, addresses: &[&str], local: u32) -> Vec<u8> {
    use core_model::schema::topology::neighbor::v1::{Neighbor, Port};
    let port = |n: u32| Port {
        id: n.to_string(),
        id_type: kinds::port_id::LOCAL.into(),
        description: String::new(),
        number: n,
    };
    Neighbor {
        management_addresses: addresses.iter().map(ToString::to_string).collect(),
        protocol: "lldp".into(),
        local_port: Some(port(local)),
        chassis_id: chassis_id.into(),
        port: Some(port(1)),
        name: String::new(),
    }
    .encode_to_vec()
}

// Verifies: Q-6 API-devices-merge-by-identifier-strength
/// An interface's MAC address and a neighbour's chassis ID that are a virtual MAC address of a
/// router group are made up as one, so the recording read back derives the same devices,
/// identifiers, and links as the stored observations: the switch is not known by the one, and the
/// neighbour not by the other (API-devices-merge-by-identifier-strength §2 and §21).
#[test]
fn a_recording_keeps_a_virtual_mac_address_one() {
    let ports = |n: u32| Interface {
        index: n,
        name: format!("eth{n}"),
        r#type: 6,
        mac: VRRP_MAC.into(),
        ..Interface::default()
    };
    let switch = [("address", SWITCH), ("mac", VRRP_MAC)];
    let stored = [
        of_switch(0, &switch, kinds::INTERFACE, ports(1).encode_to_vec()),
        of_switch(1, &switch, kinds::INTERFACE, ports(2).encode_to_vec()),
        of_switch(2, &switch, kinds::NEIGHBOR, neighbour(VRRP_MAC_2, &[], 1)),
        of_switch(3, &switch, kinds::NEIGHBOR, neighbour(SWITCH_MAC, &[], 2)),
    ];
    let (before, after) = derived_before_and_after(
        &stored,
        &[
            (SWITCH, "192.0.2.1"),
            (VRRP_MAC, "00:00:5e:00:01:01"),
            (VRRP_MAC_2, "00:00:5e:00:01:02"),
            (SWITCH_MAC, "02:00:00:00:00:01"),
        ],
    );
    assert!(
        !before.contains(&format!("value: \"{VRRP_MAC}\"")),
        "{before}"
    );
    assert!(
        !before.contains(&format!("value: \"{VRRP_MAC_2}\"")),
        "{before}"
    );
    assert!(
        before.contains(&format!("value: \"{SWITCH_MAC}\"")),
        "{before}"
    );
    assert_eq!(after, before);
}

// Verifies: Q-6 API-devices-merge-by-identifier-strength
/// A neighbour's link-local management addresses, IPv4 and IPv6, and a device's own loopback and
/// link-local addresses are made up as link-local and loopback ones, so the recording read back
/// derives the same devices, identifiers, and links as the stored observations: the neighbour is
/// not known by the one, and the device's own list leaves out the loopback addresses and keeps
/// the link-local ones (API-devices-merge-by-identifier-strength §21).
#[test]
fn a_recording_keeps_a_link_local_and_a_loopback_address_one() {
    use core_model::schema::net::address::v1::Address;
    let own = |address: &str| {
        Address {
            address: address.into(),
            interface_index: 1,
            prefix_length: 8,
        }
        .encode_to_vec()
    };
    let switch = [("address", SWITCH)];
    let stored = [
        of_switch(0, &switch, kinds::NET_ADDRESS, own(SWITCH)),
        of_switch(1, &switch, kinds::NET_ADDRESS, own("127.0.0.7")),
        of_switch(2, &switch, kinds::NET_ADDRESS, own("::1")),
        of_switch(3, &switch, kinds::NET_ADDRESS, own("169.254.0.8")),
        of_switch(4, &switch, kinds::NET_ADDRESS, own("fe80::8")),
        of_switch(
            5,
            &switch,
            kinds::NEIGHBOR,
            neighbour(SWITCH_MAC, &["169.254.0.7", "fe80::7"], 1),
        ),
    ];
    let (before, after) = derived_before_and_after(
        &stored,
        &[
            (SWITCH, "192.0.2.1"),
            ("127.0.0.7", "127.0.0.1"),
            ("169.254.0.8", "169.254.0.1"),
            ("fe80::8", "fe80::1"),
            ("169.254.0.7", "169.254.0.2"),
            ("fe80::7", "fe80::2"),
            (SWITCH_MAC, "02:00:00:00:00:01"),
        ],
    );
    for kept in ["169.254.0.8", "fe80::8"] {
        assert!(before.contains(kept), "{before}");
    }
    for left_out in ["127.0.0.7", "::1\"", "169.254.0.7", "fe80::7"] {
        assert!(!before.contains(left_out), "{before}");
    }
    assert_eq!(after, before);
}
