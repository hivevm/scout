//! The links the topology derives from forwarding entries, through its derivation, fed with
//! generated observations and devices (ARC-forwarding-links-only-beyond-doubt): an endpoint at a
//! port that is no uplink is a link in the state derived, with the entries as its evidence, and
//! nothing in doubt gives one. The MAC addresses are those of RFC 7042 for documentation.

use core_app::{DeriveInput, Deriver};
use core_model::kinds::{self, forwarding_status, identifier, port_id};
use core_model::schema::collect::failure::v1::Failure;
use core_model::schema::inventory::interface::v1::Interface;
use core_model::schema::net::resolution::v1::Resolution;
use core_model::schema::topology::correction::v1::{
    Correction as LinkCorrection, End as HandEnd, Port as HandPort,
    correction::Action as LinkAction,
};
use core_model::schema::topology::forwarding::v1::Forwarding;
use core_model::schema::topology::neighbor::v1::{Neighbor, Port as Reported};
use core_model::topology::{End, EndDevice, Link, PortRef, State, Topology};
use core_model::{Device, DeviceId, Identifier, Kind, Observation, Resolved, Source};
use mod_topology::Links;
use prost::Message;

const A: &str = "192.0.2.1";
const B: &str = "192.0.2.2";
const C: &str = "192.0.2.3";
const Q: &str = "192.0.2.9";

const MAC_A: &str = "00:00:5e:00:53:0a";
const MAC_B: &str = "00:00:5e:00:53:0b";
const MAC_Q: &str = "00:00:5e:00:53:09";
const MAC_E: &str = "00:00:5e:00:53:01";
const MAC_F: &str = "00:00:5e:00:53:02";
const MAC_G: &str = "00:00:5e:00:53:03";

/// A switch of the inventory at an address, with its own MAC address and the interfaces `ge1` to
/// `ge6`.
fn switch(name: &str, address: &str, mac: &str) -> Device {
    Device {
        id: DeviceId(name.into()),
        scope: "lab".into(),
        identifiers: vec![
            Identifier::of(identifier::ADDRESS, address),
            Identifier::of(identifier::MAC, mac),
        ],
        interfaces: (1..=6)
            .map(|index| Interface {
                index,
                name: format!("ge{index}"),
                ..Interface::default()
            })
            .collect(),
        ..Device::default()
    }
}

fn a() -> Device {
    switch("a", A, MAC_A)
}

fn b() -> Device {
    switch("b", B, MAC_B)
}

fn c() -> Device {
    switch("c", C, "00:00:5e:00:53:0c")
}

/// An endpoint the inventory founded from a learned MAC address.
fn endpoint(name: &str, mac: &str) -> Device {
    Device {
        id: DeviceId(name.into()),
        scope: "lab".into(),
        identifiers: vec![Identifier::of(identifier::LEARNED_MAC, mac)],
        ..Device::default()
    }
}

fn e() -> Device {
    endpoint("e", MAC_E)
}

fn f() -> Device {
    endpoint("f", MAC_F)
}

fn g() -> Device {
    endpoint("g", MAC_G)
}

/// The observations of the sources, each stamped with its run and the time it was added at.
#[derive(Default)]
struct Observations(Vec<Observation>);

impl Observations {
    fn add(
        &mut self,
        run: &str,
        address: &str,
        kind: (&str, u32),
        complete: bool,
        payload: Vec<u8>,
    ) -> &mut Self {
        let n = self.0.len();
        self.0.push(Observation {
            id: format!("o{n}"),
            source: Some(Source {
                collector: "c1".into(),
                adapter: "test".into(),
                run: run.into(),
            }),
            observed_at_ms: 1_000 * i64::try_from(n).unwrap(),
            scope: "lab".into(),
            subject: vec![Identifier::of(identifier::ADDRESS, address)],
            kind: Some(Kind::of(kind.0, kind.1)),
            complete,
            payload,
        });
        self
    }

    /// An entry of the status given in the forwarding table of the device at the address, read
    /// to its end, at the interface given.
    fn entry(
        &mut self,
        run: &str,
        address: &str,
        (mac, interface): (&str, u32),
        status: &str,
    ) -> &mut Self {
        let entry = Forwarding {
            mac: mac.into(),
            interface_index: interface,
            bridge_port: interface,
            vlan: 0,
            status: status.into(),
        };
        self.add(run, address, kinds::FORWARDING, true, entry.encode_to_vec())
    }

    /// The device at the address learned the MAC address at the interface, in the VLAN given.
    fn learned_in_vlan(
        &mut self,
        address: &str,
        (mac, interface): (&str, u32),
        vlan: u32,
    ) -> &mut Self {
        let entry = Forwarding {
            mac: mac.into(),
            interface_index: interface,
            bridge_port: interface,
            vlan,
            status: forwarding_status::LEARNED.into(),
        };
        self.add(
            "r1",
            address,
            kinds::FORWARDING,
            true,
            entry.encode_to_vec(),
        )
    }

    /// The device at the address learned the MAC address at the interface.
    fn learned(&mut self, run: &str, address: &str, mac: &str, interface: u32) -> &mut Self {
        self.entry(run, address, (mac, interface), forwarding_status::LEARNED)
    }

    /// The forwarding table of the device at the address, read to its end with no rows.
    fn learned_nothing(&mut self, run: &str, address: &str) -> &mut Self {
        self.add(
            run,
            address,
            kinds::FORWARDING,
            true,
            Forwarding::default().encode_to_vec(),
        )
    }

    /// The device at the address reports by LLDP the neighbour at the management address given, at
    /// its local port `ge<local>`.
    fn reports(&mut self, run: &str, address: &str, local: u32, neighbour: &str) -> &mut Self {
        self.reports_at(run, address, local, (neighbour, 1))
    }

    /// The device at the address reports by LLDP the neighbour at the management address given,
    /// at its local port `ge<local>` and the neighbour's port `ge<far>`.
    fn reports_at(
        &mut self,
        run: &str,
        address: &str,
        local: u32,
        (neighbour, far): (&str, u32),
    ) -> &mut Self {
        let named = |id: String| Reported {
            id,
            id_type: port_id::INTERFACE_NAME.into(),
            ..Reported::default()
        };
        let neighbor = Neighbor {
            protocol: "lldp".into(),
            local_port: Some(named(format!("ge{local}"))),
            management_addresses: vec![neighbour.into()],
            port: Some(named(format!("ge{far}"))),
            ..Neighbor::default()
        };
        self.add(
            run,
            address,
            kinds::NEIGHBOR,
            true,
            neighbor.encode_to_vec(),
        )
    }

    /// A query of the address in which the target did not answer: its failure list.
    fn failure(&mut self, run: &str, address: &str) -> &mut Self {
        let payload = Failure {
            target: address.into(),
            step: "system".into(),
            reason: "timeout".into(),
            answered: false,
        }
        .encode_to_vec();
        self.add(run, address, kinds::FAILURE, true, payload)
    }

    /// A link set by hand between a device's interface and another device's interface.
    fn by_hand(&mut self, one: (&str, u32), other: (&str, u32)) -> &mut Self {
        let end = |(device, interface): (&str, u32)| HandEnd {
            device: device.into(),
            port: Some(HandPort {
                interface,
                ..HandPort::default()
            }),
            ..HandEnd::default()
        };
        let mut ends = [one, other];
        ends.sort_unstable();
        let subject = ends
            .iter()
            .flat_map(|(device, interface)| {
                [
                    Identifier::of("device", device),
                    Identifier::of("interface", &interface.to_string()),
                ]
            })
            .collect();
        let mut payload = LinkCorrection {
            first: Some(end(ends[0])),
            second: Some(end(ends[1])),
            ..LinkCorrection::default()
        };
        payload.set_action(LinkAction::Set);
        self.add(
            "",
            "",
            kinds::LINK_CORRECTION,
            false,
            payload.encode_to_vec(),
        );
        let last = self.0.last_mut().expect("just added");
        last.subject = subject;
        last.source = Some(Source {
            collector: String::new(),
            adapter: "rest".into(),
            run: last.id.clone(),
        });
        self
    }

    fn derive(&self, devices: &[Device]) -> Topology {
        let derived = Links.derive(&DeriveInput {
            scope: "lab".into(),
            observations: self.0.clone(),
            devices: devices.to_vec(),
            ..DeriveInput::default()
        });
        assert!(derived.devices.is_empty(), "the topology derives no device");
        derived.topology
    }
}

fn known(name: &str) -> EndDevice {
    EndDevice::Known(DeviceId(name.into()))
}

/// The end at a switch's interface `ge<interface>`.
fn at(device: &str, interface: u32) -> End {
    End {
        device: known(device),
        port: PortRef {
            interface: Some(interface),
            name: format!("ge{interface}"),
        },
    }
}

/// The end at an endpoint, which names no port.
fn at_endpoint(device: &str) -> End {
    End {
        device: known(device),
        port: PortRef::default(),
    }
}

/// The link in the state derived of a switch's interface to an endpoint, with its evidence.
fn derived(switch: &str, interface: u32, endpoint: &str, evidence: &[&str]) -> Link {
    Link {
        ends: [at(switch, interface), at_endpoint(endpoint)],
        state: State::Derived,
        evidence: evidence.iter().map(|&e| e.to_owned()).collect(),
        port_hints: Vec::new(),
    }
}

/// The links in the state derived, each as its two end devices, the switch's interface, and its
/// state.
fn links_in_the_state_derived(
    topology: &Topology,
) -> Vec<(EndDevice, Option<u32>, EndDevice, State)> {
    topology
        .links
        .iter()
        .filter(|l| l.state == State::Derived)
        .map(|l| {
            (
                l.ends[0].device.clone(),
                l.ends[0].port.interface,
                l.ends[1].device.clone(),
                l.state,
            )
        })
        .collect()
}

// Verifies: ARC-forwarding-links-only-beyond-doubt G-9 Q-3
#[test]
fn an_endpoint_learned_at_an_access_port_is_a_link_in_the_state_derived_with_its_entry_as_evidence()
{
    let mut seen = Observations::default();
    seen.learned("r1", A, MAC_E, 5);
    let topology = seen.derive(&[a(), e()]);
    assert_eq!(topology.links, [derived("a", 5, "e", &["o0"])]);
    let ports: Vec<_> = topology
        .ports
        .iter()
        .map(|p| (p.device.0.as_str(), p.port.name.as_str(), p.shared))
        .collect();
    assert_eq!(ports, [("a", "ge5", false)]);
    assert!(topology.placeholders.is_empty());
    assert!(topology.loops.is_empty());
}

// Verifies: ARC-forwarding-links-only-beyond-doubt G-9 Q-3
#[test]
fn a_device_with_an_empty_forwarding_list_is_no_forwarding_device() {
    let queried = switch("q", Q, MAC_Q);
    let mut seen = Observations::default();
    seen.learned_nothing("r1", Q).learned("r1", A, MAC_Q, 5);
    let topology = seen.derive(&[a(), queried]);
    assert_eq!(topology.links, [derived("a", 5, "q", &["o1"])]);
}

// Verifies: ARC-forwarding-links-only-beyond-doubt G-9 Q-3
#[test]
fn a_port_with_a_neighbour_report_gives_no_link_of_forwarding_entries() {
    let mut seen = Observations::default();
    seen.reports("r1", A, 5, "198.51.100.1")
        .learned("r1", A, MAC_E, 5)
        .learned("r1", A, MAC_F, 6);
    let topology = seen.derive(&[a(), e(), f()]);
    assert_eq!(
        links_in_the_state_derived(&topology),
        [(known("a"), Some(6), known("f"), State::Derived)],
        "{topology:#?}"
    );
}

// Verifies: ARC-forwarding-links-only-beyond-doubt G-9 Q-3
#[test]
fn a_port_that_learned_another_switch_is_an_uplink_and_gives_no_endpoint_link() {
    // The switch's MAC address is fed before the endpoint's, then after it.
    for (first, second) in [(MAC_B, MAC_E), (MAC_E, MAC_B)] {
        let mut seen = Observations::default();
        seen.learned("r1", A, first, 1)
            .learned("r1", A, second, 1)
            .learned("r1", A, MAC_F, 2)
            .learned("r1", B, MAC_A, 1);
        let topology = seen.derive(&[a(), b(), e(), f()]);
        // A and B learned each other at their ports 1, and no third switch: a link of clause 7.
        let at_a = if first == MAC_B { "o0" } else { "o1" };
        assert_eq!(
            topology.links,
            [
                joined(("a", 1), ("b", 1), &[at_a, "o3"]),
                derived("a", 2, "f", &["o2"]),
            ],
            "{topology:#?}"
        );
    }
}

// Verifies: ARC-forwarding-links-only-beyond-doubt G-9 Q-3
#[test]
fn a_port_another_device_reports_at_is_an_uplink_and_gives_no_endpoint_link() {
    // B reports A at A's port 5; A reports no neighbour, and learned E there and F at its port 6.
    let mut seen = Observations::default();
    seen.reports_at("r1", B, 1, (A, 5))
        .learned("r1", A, MAC_E, 5)
        .learned("r1", A, MAC_F, 6);
    let topology = seen.derive(&[a(), b(), e(), f()]);
    let summary: Vec<_> = topology
        .links
        .iter()
        .map(|l| (l.ends[0].clone(), l.ends[1].clone(), l.state))
        .collect();
    assert_eq!(
        summary,
        [
            (at("b", 1), at("a", 5), State::OneSided),
            (at("a", 6), at_endpoint("f"), State::Derived),
        ],
        "{topology:#?}"
    );
}

// Verifies: ARC-forwarding-links-only-beyond-doubt G-9 Q-3
#[test]
fn two_endpoints_at_one_access_port_are_two_links_and_the_port_is_shared() {
    let mut seen = Observations::default();
    seen.learned("r1", A, MAC_E, 6)
        .learned("r1", A, MAC_F, 6)
        .learned("r1", A, MAC_G, 4);
    let topology = seen.derive(&[a(), e(), f(), g()]);
    assert_eq!(
        topology.links,
        [
            derived("a", 6, "e", &["o0"]),
            derived("a", 6, "f", &["o1"]),
            derived("a", 4, "g", &["o2"]),
        ]
    );
    let ports: Vec<_> = topology
        .ports
        .iter()
        .map(|p| (p.device.0.as_str(), p.port.name.as_str(), p.shared))
        .collect();
    assert_eq!(ports, [("a", "ge6", true), ("a", "ge4", false)]);
}

// Verifies: ARC-forwarding-links-only-beyond-doubt G-9 Q-3
#[test]
fn an_endpoint_at_two_access_ports_gives_no_link() {
    let mut seen = Observations::default();
    seen.learned("r1", A, MAC_E, 5)
        .learned("r1", A, MAC_F, 6)
        .learned("r1", C, MAC_E, 2);
    let topology = seen.derive(&[a(), c(), e(), f()]);
    assert_eq!(
        topology.links,
        [derived("a", 6, "f", &["o1"])],
        "{topology:#?}"
    );
    // C's entry fed before A's.
    let mut seen = Observations::default();
    seen.learned("r1", C, MAC_E, 2)
        .learned("r1", A, MAC_E, 5)
        .learned("r1", A, MAC_F, 6);
    let topology = seen.derive(&[a(), c(), e(), f()]);
    assert_eq!(
        topology.links,
        [derived("a", 6, "f", &["o2"])],
        "{topology:#?}"
    );
    // At two access ports of one switch, too.
    let mut seen = Observations::default();
    seen.learned("r1", A, MAC_E, 5)
        .learned("r1", A, MAC_E, 4)
        .learned("r1", A, MAC_F, 6);
    let topology = seen.derive(&[a(), e(), f()]);
    assert_eq!(
        topology.links,
        [derived("a", 6, "f", &["o2"])],
        "{topology:#?}"
    );
}

// Verifies: ARC-forwarding-links-only-beyond-doubt G-9 Q-3
#[test]
fn an_entry_whose_mac_names_no_device_gives_no_link() {
    let mut seen = Observations::default();
    seen.learned("r1", A, "00:00:5e:00:53:99", 5)
        .learned("r1", A, "01:00:5e:00:00:01", 4)
        .learned("r1", A, MAC_F, 6);
    let topology = seen.derive(&[a(), f()]);
    assert_eq!(
        topology.links,
        [derived("a", 6, "f", &["o2"])],
        "{topology:#?}"
    );
}

// Verifies: ARC-forwarding-links-only-beyond-doubt G-9 Q-3
#[test]
fn an_entry_at_no_interface_of_its_reporter_gives_no_link() {
    let mut seen = Observations::default();
    seen.learned("r1", A, MAC_E, 0)
        .learned("r1", A, MAC_G, 9)
        .learned("r1", A, MAC_F, 6);
    let topology = seen.derive(&[a(), e(), f(), g()]);
    assert_eq!(
        topology.links,
        [derived("a", 6, "f", &["o2"])],
        "{topology:#?}"
    );
}

// Verifies: ARC-forwarding-links-only-beyond-doubt G-9 Q-3
#[test]
fn an_entry_at_no_interface_counts_as_a_second_place_and_gives_no_link() {
    // E at interface 0 and at port 5 of A, fed in both orders.
    for (first, second) in [(0, 5), (5, 0)] {
        let mut seen = Observations::default();
        seen.learned("r1", A, MAC_E, first)
            .learned("r1", A, MAC_E, second)
            .learned("r1", A, MAC_F, 6);
        let topology = seen.derive(&[a(), e(), f()]);
        assert_eq!(
            topology.links,
            [derived("a", 6, "f", &["o2"])],
            "{topology:#?}"
        );
    }
    // A switch learned at interface 0 too makes no uplink of it: E still has a second place.
    let mut seen = Observations::default();
    seen.learned("r1", A, MAC_B, 0)
        .learned("r1", A, MAC_E, 0)
        .learned("r1", A, MAC_E, 5)
        .learned("r1", A, MAC_F, 6)
        .learned("r1", B, MAC_A, 1);
    let topology = seen.derive(&[a(), b(), e(), f()]);
    assert_eq!(
        topology.links,
        [derived("a", 6, "f", &["o3"])],
        "{topology:#?}"
    );
}

// Verifies: ARC-forwarding-links-only-beyond-doubt G-9 Q-3
#[test]
fn a_switch_known_by_a_self_entry_alone_makes_its_port_an_uplink() {
    // No identifier and no interface of B holds its bridge address; only its `self` entry does.
    let mut quiet = b();
    quiet.identifiers.retain(|i| i.kind != identifier::MAC);
    for interface in &mut quiet.interfaces {
        interface.mac.clear();
    }
    let mut seen = Observations::default();
    seen.entry("r1", B, (MAC_B, 0), forwarding_status::SELF)
        .learned("r1", A, MAC_B, 1)
        .learned("r1", A, MAC_E, 1)
        .learned("r1", A, MAC_F, 2);
    let topology = seen.derive(&[a(), quiet, e(), f()]);
    assert_eq!(
        topology.links,
        [derived("a", 2, "f", &["o3"])],
        "{topology:#?}"
    );
}

// Verifies: ARC-forwarding-links-only-beyond-doubt G-9 Q-3
#[test]
fn a_switch_that_learned_its_own_mac_address_keeps_the_endpoint_at_that_port() {
    let mut seen = Observations::default();
    seen.learned("r1", A, MAC_A, 5).learned("r1", A, MAC_E, 5);
    let topology = seen.derive(&[a(), e()]);
    assert_eq!(
        topology.links,
        [derived("a", 5, "e", &["o1"])],
        "{topology:#?}"
    );
}

// Verifies: ARC-forwarding-links-only-beyond-doubt G-9 Q-3
#[test]
fn two_entries_of_one_endpoint_at_one_port_give_one_link_with_both_as_evidence() {
    let mut seen = Observations::default();
    seen.learned_in_vlan(A, (MAC_E, 5), 10)
        .learned_in_vlan(A, (MAC_E, 5), 20);
    let topology = seen.derive(&[a(), e()]);
    assert_eq!(topology.links, [derived("a", 5, "e", &["o0", "o1"])]);
}

// Verifies: ARC-forwarding-links-only-beyond-doubt G-9 Q-3
#[test]
fn a_static_or_self_entry_places_nothing() {
    let mut seen = Observations::default();
    seen.entry("r1", A, (MAC_E, 5), forwarding_status::STATIC)
        .entry("r1", A, (MAC_A, 4), forwarding_status::SELF)
        .learned("r1", A, MAC_F, 6);
    let topology = seen.derive(&[a(), e(), f()]);
    assert_eq!(
        topology.links,
        [derived("a", 6, "f", &["o2"])],
        "{topology:#?}"
    );
}

// Verifies: ARC-forwarding-links-only-beyond-doubt G-9 Q-3
#[test]
fn a_link_of_forwarding_entries_at_a_silent_switch_is_stale() {
    let mut seen = Observations::default();
    seen.learned("r1", A, MAC_E, 5).failure("r2", A);
    let topology = seen.derive(&[a(), e()]);
    let mut stale = derived("a", 5, "e", &["o0"]);
    stale.state = State::Stale;
    assert_eq!(topology.links, [stale]);
}

// Verifies: ARC-forwarding-links-only-beyond-doubt G-9 Q-3
#[test]
fn a_link_set_by_hand_wins_over_a_link_of_forwarding_entries_at_its_port() {
    let mut seen = Observations::default();
    seen.learned("r1", A, MAC_E, 5)
        .learned("r1", A, MAC_F, 6)
        .by_hand(("a", 5), ("c", 1));
    let topology = seen.derive(&[a(), c(), e(), f()]);
    let summary: Vec<_> = topology
        .links
        .iter()
        .map(|l| (l.ends[0].device.clone(), l.ends[1].device.clone(), l.state))
        .collect();
    assert_eq!(
        summary,
        [
            (known("a"), known("f"), State::Derived),
            (known("a"), known("c"), State::ByHand),
        ],
        "{topology:#?}"
    );
}

// Verifies: ARC-forwarding-links-only-beyond-doubt G-9 Q-3
#[test]
fn two_devices_linked_by_reports_get_no_link_of_forwarding_entries() {
    // B reports no forwarding entry, so it is no forwarding device and port 5 of A no uplink.
    let mut seen = Observations::default();
    seen.reports("r1", A, 1, B)
        .learned("r1", A, MAC_B, 5)
        .learned("r1", A, MAC_F, 6);
    let topology = seen.derive(&[a(), b(), f()]);
    let summary: Vec<_> = topology
        .links
        .iter()
        .map(|l| (l.ends[0].device.clone(), l.ends[1].device.clone(), l.state))
        .collect();
    assert_eq!(
        summary,
        [
            (known("a"), known("b"), State::OneSided),
            (known("a"), known("f"), State::Derived),
        ],
        "{topology:#?}"
    );
}

// Verifies: ARC-forwarding-links-only-beyond-doubt G-9 Q-3
#[test]
fn a_report_between_other_devices_leaves_the_link_of_forwarding_entries() {
    // B reports H, which no forwarding table lists: B's link to H is no link of A and H.
    let h = switch("h", "192.0.2.8", "00:00:5e:00:53:08");
    let mut seen = Observations::default();
    seen.reports("r1", B, 1, "192.0.2.8")
        .learned("r1", A, "00:00:5e:00:53:08", 5);
    let topology = seen.derive(&[a(), b(), h]);
    let summary: Vec<_> = topology
        .links
        .iter()
        .map(|l| (l.ends[0].device.clone(), l.ends[1].device.clone(), l.state))
        .collect();
    assert_eq!(
        summary,
        [
            (known("b"), known("h"), State::OneSided),
            (known("a"), known("h"), State::Derived),
        ],
        "{topology:#?}"
    );
}

/// Each port of the topology, as its device, its name, and whether it is shared.
fn ports(topology: &Topology) -> Vec<(&str, &str, bool)> {
    topology
        .ports
        .iter()
        .map(|p| (p.device.0.as_str(), p.port.name.as_str(), p.shared))
        .collect()
}

// Verifies: ARC-forwarding-links-only-beyond-doubt G-9 Q-3
#[test]
fn a_port_keeps_its_endpoints_as_neighbours_where_a_link_set_by_hand_wins() {
    let mut seen = Observations::default();
    seen.learned("r1", A, MAC_E, 5)
        .learned("r1", A, MAC_F, 5)
        .by_hand(("a", 5), ("c", 1));
    let topology = seen.derive(&[a(), c(), e(), f()]);
    assert_eq!(links_in_the_state_derived(&topology), [], "{topology:#?}");
    assert_eq!(ports(&topology), [("a", "ge5", true)], "{topology:#?}");
}

// Verifies: ARC-forwarding-links-only-beyond-doubt G-9 Q-3
#[test]
fn a_port_gains_no_neighbour_where_reports_drop_the_link_in_the_state_derived() {
    let mut seen = Observations::default();
    seen.reports("r1", A, 1, B)
        .learned("r1", A, MAC_B, 5)
        .learned("r1", A, MAC_F, 5);
    let topology = seen.derive(&[a(), b(), f()]);
    assert_eq!(
        links_in_the_state_derived(&topology),
        [(known("a"), Some(5), known("f"), State::Derived)],
        "{topology:#?}"
    );
    assert_eq!(
        ports(&topology),
        [("a", "ge1", false), ("a", "ge5", false)],
        "{topology:#?}"
    );
}

const D: &str = "192.0.2.4";
const MAC_C: &str = "00:00:5e:00:53:0c";
const MAC_D: &str = "00:00:5e:00:53:0d";

fn d() -> Device {
    switch("d", D, MAC_D)
}

/// Each switch's port and the switches it learned there, by their MAC addresses.
type Table<'a> = [(&'a str, u32, &'a [&'a str])];

/// The chain A, B, C, D: each switch's port 2 faces A, its port 1 faces D.
const CHAIN: [(&str, u32, &[&str]); 6] = [
    (A, 1, &[MAC_B, MAC_C, MAC_D]),
    (B, 2, &[MAC_A]),
    (B, 1, &[MAC_C, MAC_D]),
    (C, 2, &[MAC_A, MAC_B]),
    (C, 1, &[MAC_D]),
    (D, 2, &[MAC_A, MAC_B, MAC_C]),
];

impl Observations {
    /// The entries of the table, in its order, each read in the run `r1`.
    fn tables(&mut self, table: &Table<'_>) -> &mut Self {
        for &(address, interface, macs) in table {
            for mac in macs {
                self.learned("r1", address, mac, interface);
            }
        }
        self
    }

    /// The entries of the table, last first, each read in the run `r1`.
    fn tables_backwards(&mut self, table: &Table<'_>) -> &mut Self {
        for &(address, interface, macs) in table.iter().rev() {
            for mac in macs.iter().rev() {
                self.learned("r1", address, mac, interface);
            }
        }
        self
    }

    /// The links in no order: each as its ends sorted, its state, and its evidence sorted, each
    /// observation as its subject and its payload.
    fn unordered(&self, links: &[Link]) -> Vec<Unordered> {
        let observation = |id: &String| {
            let o = self.0.iter().find(|o| &o.id == id).expect("fed");
            (format!("{:?}", o.subject), o.payload.clone())
        };
        let mut unordered: Vec<Unordered> = links
            .iter()
            .map(|l| {
                let mut ends = l.ends.clone().map(|e| (e.device, e.port.interface));
                ends.sort();
                let mut evidence: Vec<_> = l.evidence.iter().map(observation).collect();
                evidence.sort();
                (ends, l.state, evidence)
            })
            .collect();
        unordered.sort_by(|x, y| x.0.cmp(&y.0));
        unordered
    }
}

/// A link in no order, as [`Observations::unordered`] gives it.
type Unordered = ([(EndDevice, Option<u32>); 2], State, Vec<(String, Vec<u8>)>);

/// The topology of the devices from the table fed in its order, each entry followed by what
/// `then` adds. Fed last entry first, the table gives the same links, in any order and with
/// either end first.
fn both_ways(table: &Table<'_>, then: impl Fn(&mut Observations), devices: &[Device]) -> Topology {
    let mut forwards = Observations::default();
    then(forwards.tables(table));
    let mut backwards = Observations::default();
    then(backwards.tables_backwards(table));
    let topology = forwards.derive(devices);
    let reversed = backwards.derive(devices);
    assert_eq!(
        backwards.unordered(&reversed.links),
        forwards.unordered(&topology.links),
        "{reversed:#?}"
    );
    topology
}

/// The link in the state derived of two switches' interfaces `ge<n>`, with its evidence.
fn joined(one: (&str, u32), other: (&str, u32), evidence: &[&str]) -> Link {
    Link {
        ends: [at(one.0, one.1), at(other.0, other.1)],
        state: State::Derived,
        evidence: evidence.iter().map(|&e| e.to_owned()).collect(),
        port_hints: Vec::new(),
    }
}

// Verifies: ARC-forwarding-links-only-beyond-doubt G-9 Q-3
#[test]
fn two_switches_whose_facing_ports_learn_complementary_switches_are_a_link_in_the_state_derived() {
    let topology = both_ways(&CHAIN, |_| {}, &[a(), b(), c(), d()]);
    assert_eq!(
        topology.links,
        [
            joined(("a", 1), ("b", 2), &["o0", "o3"]),
            joined(("b", 1), ("c", 2), &["o4", "o7"]),
            joined(("c", 1), ("d", 2), &["o8", "o11"]),
        ],
        "{topology:#?}"
    );
}

// Verifies: ARC-forwarding-links-only-beyond-doubt G-9 Q-3
#[test]
fn a_facing_port_with_a_neighbour_report_gives_no_switch_link() {
    // B reports A at its port 2, then a neighbour no device holds.
    for neighbour in [A, "198.51.100.1"] {
        let topology = both_ways(
            &CHAIN,
            |seen| {
                seen.reports("r1", B, 2, neighbour);
            },
            &[a(), b(), c(), d()],
        );
        let reported: Vec<_> = topology
            .links
            .iter()
            .filter(|l| l.state != State::Derived)
            .map(|l| (l.ends[0].clone(), l.state, l.evidence.clone()))
            .collect();
        assert_eq!(
            reported,
            [(at("b", 2), State::OneSided, vec!["o12".to_owned()])],
            "{topology:#?}"
        );
        let derived: Vec<_> = topology
            .links
            .iter()
            .filter(|l| l.state == State::Derived)
            .cloned()
            .collect();
        assert_eq!(
            derived,
            [
                joined(("b", 1), ("c", 2), &["o4", "o7"]),
                joined(("c", 1), ("d", 2), &["o8", "o11"]),
            ],
            "{topology:#?}"
        );
    }
}

// Verifies: ARC-forwarding-links-only-beyond-doubt G-9 Q-3
#[test]
fn a_facing_port_a_third_device_reports_at_gives_no_switch_link() {
    // D reports A at A's port 1, which faces B's port 2; A and B report no neighbour.
    let topology = both_ways(
        &CHAIN,
        |seen| {
            seen.reports_at("r1", D, 3, (A, 1));
        },
        &[a(), b(), c(), d()],
    );
    let summary: Vec<_> = topology
        .links
        .iter()
        .map(|l| (l.ends[0].clone(), l.ends[1].clone(), l.state))
        .collect();
    assert_eq!(
        summary,
        [
            (at("d", 3), at("a", 1), State::OneSided),
            (at("b", 1), at("c", 2), State::Derived),
            (at("c", 1), at("d", 2), State::Derived),
        ],
        "{topology:#?}"
    );
}

// Verifies: ARC-forwarding-links-only-beyond-doubt G-9 Q-3
#[test]
fn an_entry_at_no_interface_of_a_facing_switch_gives_no_switch_link() {
    // A's port 1 faces B's port 2, and C stands behind B. Either switch learned C at its
    // interface 9, which it does not have; without that entry, the two are linked.
    let at_a: &Table<'_> = &[
        (A, 1, &[MAC_B]),
        (A, 9, &[MAC_C]),
        (B, 2, &[MAC_A, MAC_C]),
        (C, 1, &[MAC_A, MAC_B]),
    ];
    let at_b: &Table<'_> = &[
        (A, 1, &[MAC_B, MAC_C]),
        (B, 2, &[MAC_A]),
        (B, 9, &[MAC_C]),
        (C, 1, &[MAC_A, MAC_B]),
    ];
    for (table, stray) in [(at_a, "A"), (at_b, "B")] {
        let topology = both_ways(table, |_| {}, &[a(), b(), c()]);
        assert_eq!(topology.links, [], "{topology:#?}");
        let without: Vec<_> = table
            .iter()
            .copied()
            .filter(|&(_, interface, _)| interface != 9)
            .collect();
        let topology = both_ways(&without, |_| {}, &[a(), b(), c()]);
        let linked: Vec<_> = topology
            .links
            .iter()
            .map(|l| (l.ends.clone().map(|e| e.port.interface), l.state))
            .collect();
        assert_eq!(
            linked,
            [([Some(1), Some(2)], State::Derived)],
            "{stray}'s entry at interface 9 left out: {topology:#?}"
        );
    }
    // An entry at an interface A does not have that names an endpoint leaves no doubt of A's
    // sets: the two switches are linked, and E is linked nowhere.
    let topology = both_ways(
        &[
            (A, 1, &[MAC_B, MAC_C]),
            (A, 9, &[MAC_E]),
            (B, 2, &[MAC_A]),
            (C, 1, &[MAC_A, MAC_B]),
        ],
        |_| {},
        &[a(), b(), c(), e()],
    );
    let linked: Vec<_> = topology
        .links
        .iter()
        .map(|l| (l.ends.clone().map(|e| e.port.interface), l.state))
        .collect();
    assert_eq!(
        linked,
        [([Some(1), Some(2)], State::Derived)],
        "{topology:#?}"
    );
    assert!(
        topology
            .links
            .iter()
            .all(|l| l.ends.iter().all(|end| end.device != known("e"))),
        "{topology:#?}"
    );
}

// Verifies: ARC-forwarding-links-only-beyond-doubt G-9 Q-3
#[test]
fn the_switches_of_a_switch_link_are_neighbours_of_each_others_port() {
    // A pin: each switch of a link of clause 7 lists the other at its port, which no other
    // neighbour shares.
    let topology = both_ways(&CHAIN, |_| {}, &[a(), b(), c(), d()]);
    let mut listed = ports(&topology);
    listed.sort_unstable();
    assert_eq!(
        listed,
        [
            ("a", "ge1", false),
            ("b", "ge1", false),
            ("b", "ge2", false),
            ("c", "ge1", false),
            ("c", "ge2", false),
            ("d", "ge2", false),
        ],
        "{topology:#?}"
    );
}

// Verifies: ARC-forwarding-links-only-beyond-doubt G-9 Q-3
#[test]
fn a_switch_missing_from_both_facing_ports_gives_no_switch_link() {
    let mut lacking = CHAIN;
    lacking[2] = (B, 1, &[MAC_C]);
    let topology = both_ways(&lacking, |_| {}, &[a(), b(), c(), d()]);
    assert_eq!(
        topology.links,
        [
            joined(("a", 1), ("b", 2), &["o0", "o3"]),
            joined(("c", 1), ("d", 2), &["o7", "o10"]),
        ],
        "{topology:#?}"
    );
}

// Verifies: ARC-forwarding-links-only-beyond-doubt G-9 Q-3
#[test]
fn a_port_that_would_link_two_ports_gives_no_switch_link() {
    // A's port 1 faces B's port 2 and C's port 1 alike, as behind a switch no one queries.
    let topology = both_ways(
        &[(A, 1, &[MAC_B, MAC_C]), (B, 2, &[MAC_A]), (C, 1, &[MAC_A])],
        |seen| {
            seen.learned("r1", A, MAC_F, 6);
        },
        &[a(), b(), c(), f()],
    );
    assert_eq!(
        topology.links,
        [derived("a", 6, "f", &["o4"])],
        "{topology:#?}"
    );
}

// Verifies: ARC-forwarding-links-only-beyond-doubt G-9 Q-3
#[test]
fn a_link_set_by_hand_at_the_far_port_wins_over_a_switch_link() {
    let topology = both_ways(
        &CHAIN,
        |seen| {
            seen.by_hand(("b", 2), ("d", 1));
        },
        &[a(), b(), c(), d()],
    );
    let mut set = joined(("b", 2), ("d", 1), &["o12"]);
    set.state = State::ByHand;
    assert_eq!(
        topology.links,
        [
            joined(("b", 1), ("c", 2), &["o4", "o7"]),
            joined(("c", 1), ("d", 2), &["o8", "o11"]),
            set,
        ],
        "{topology:#?}"
    );
}

// Verifies: ARC-forwarding-links-only-beyond-doubt G-9 Q-3
#[test]
fn a_report_between_two_switches_at_other_ports_drops_their_switch_link() {
    // A reports B at its port 3, B's port 3: neither is a port of the link A1-B2.
    let topology = both_ways(
        &CHAIN,
        |seen| {
            seen.reports_at("r1", A, 3, (B, 3));
        },
        &[a(), b(), c(), d()],
    );
    let summary: Vec<_> = topology
        .links
        .iter()
        .map(|l| (l.ends[0].clone(), l.ends[1].clone(), l.state))
        .collect();
    assert_eq!(
        summary,
        [
            (at("a", 3), at("b", 3), State::OneSided),
            (at("b", 1), at("c", 2), State::Derived),
            (at("c", 1), at("d", 2), State::Derived),
        ],
        "{topology:#?}"
    );
}

// Verifies: ARC-forwarding-links-only-beyond-doubt G-9 Q-3
#[test]
fn a_switch_link_at_a_silent_switch_is_stale() {
    let topology = both_ways(
        &CHAIN,
        |seen| {
            seen.failure("r2", D);
        },
        &[a(), b(), c(), d()],
    );
    let mut stale = joined(("c", 1), ("d", 2), &["o8", "o11"]);
    stale.state = State::Stale;
    assert_eq!(
        topology.links,
        [
            joined(("a", 1), ("b", 2), &["o0", "o3"]),
            joined(("b", 1), ("c", 2), &["o4", "o7"]),
            stale,
        ],
        "{topology:#?}"
    );
}

// Verifies: API-endpoints-joined-by-one-device ARC-forwarding-links-only-beyond-doubt G-10
#[test]
fn a_resolution_entry_makes_no_link() {
    let mut seen = Observations::default();
    // The device at A resolves an address to each endpoint's MAC address at its interface 5, and
    // its forwarding table, read to its end, holds no row.
    for (address, mac) in [("192.0.2.30", MAC_E), ("192.0.2.31", MAC_F)] {
        let entry = Resolution {
            address: address.into(),
            mac: mac.into(),
            interface_index: 5,
            r#type: kinds::resolution_type::DYNAMIC.into(),
        };
        seen.add("r1", A, kinds::RESOLUTION, true, entry.encode_to_vec());
    }
    seen.learned_nothing("r1", A);
    let mut e = e();
    e.resolved = vec![Resolved {
        address: "192.0.2.30".into(),
        mac: MAC_E.into(),
        evidence: vec!["o0".into()],
    }];
    let topology = seen.derive(&[a(), e, f()]);
    assert_eq!(topology.links, [], "{topology:#?}");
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

/// The identifier the inventory gives the recorded switch, by its engine ID.
const RECORDED: &str = "lab/engine-id=8000037a03020000000001";

/// The observations of a recording, as `simulator record` wrote them, anonymized, in the order
/// stored, and the devices the inventory lists from them: the switch, known by the identifiers its
/// observations name, with the interfaces it recorded, and an endpoint of each MAC address it
/// learned, `02:00:00:00:00:02` to `02:00:00:00:00:12`, as the twin of
/// `recorded_zyxel_forwarding_table_gives_its_endpoints` in `crates/mod-inventory/tests/` pins
/// them. A domain module derives no other's devices, so the test builds them.
fn recorded(recording: &str) -> (Observations, Vec<Device>) {
    let observations: Vec<Observation> = recording
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| {
            let bytes: Vec<u8> = (0..line.len())
                .step_by(2)
                .map(|i| u8::from_str_radix(&line[i..i + 2], 16).unwrap())
                .collect();
            Observation::decode(bytes.as_slice()).unwrap()
        })
        .collect();
    let interface = Some(Kind::of(kinds::INTERFACE.0, kinds::INTERFACE.1));
    let switch = Device {
        id: DeviceId(RECORDED.into()),
        scope: "lab".into(),
        identifiers: observations[0].subject.clone(),
        interfaces: observations
            .iter()
            .filter(|o| o.kind == interface)
            .map(|o| Interface::decode(o.payload.as_slice()).unwrap())
            .collect(),
        ..Device::default()
    };
    let endpoints = (0x02..=0x12).map(|n| {
        let mac = format!("02:00:00:00:00:{n:02x}");
        endpoint(&format!("lab/learned-mac={mac}"), &mac)
    });
    let devices = std::iter::once(switch).chain(endpoints).collect();
    (Observations(observations), devices)
}

// Verifies: ARC-forwarding-links-only-beyond-doubt API-neighbours-end-at-their-endpoint G-9 Q-3 Q-6
/// What the Zyxel's forwarding table gives: at each of its ports 1 and 2 a link in the state
/// derived to the endpoint learned there. Its port 23, where it reports its neighbour, is an
/// uplink and gives none, though it learned 15 MAC addresses, the neighbour's chassis MAC address
/// among them. The report's link ends at the endpoint of that MAC address, and no placeholder
/// holds it (API-neighbours-end-at-their-endpoint §23).
#[test]
fn recorded_zyxel_forwarding_table_gives_its_endpoints() {
    let learned = |n: u8| known(&format!("lab/learned-mac=02:00:00:00:00:{n:02x}"));
    for (file, recording) in RECORDINGS {
        let (seen, devices) = recorded(recording);
        let topology = seen.derive(&devices);
        assert_eq!(
            links_in_the_state_derived(&topology),
            [
                (known(RECORDED), Some(1), learned(0x10), State::Derived),
                (known(RECORDED), Some(2), learned(0x11), State::Derived),
            ],
            "{file}: {topology:#?}"
        );
        assert_eq!(topology.links.len(), 3, "{file}: {topology:#?}");
        assert_eq!(topology.links[0].state, State::OneSided, "{file}");
        assert_eq!(topology.links[0].ends[1].device, learned(0x02), "{file}");
        assert!(topology.placeholders.is_empty(), "{file}: {topology:#?}");
    }
}
