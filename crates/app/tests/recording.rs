//! A recording of `simulator record` read back derives, through the inventory and the topology as
//! `app` wires them, what the stored observations derive: the anonymizer makes up the MAC address
//! of a forwarding entry as that of the interface or the endpoint it names, so an entry still
//! names the same device. The test lives here, as only `app` may name both the simulator, which
//! wires adapters, and `core-app` (ARC-ports-and-adapters §3). The MAC addresses are of RFC 7042
//! for documentation, and the addresses of RFC 5737's `198.51.100.0/24`, which the anonymizer reads
//! as real.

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
        (VRRP_MAC, "03:00:00:00:00:02"),
    ];
    let expected = made_up
        .iter()
        .fold(before, |text, (real, made)| text.replace(real, made));
    assert_eq!(after, expected);
}
