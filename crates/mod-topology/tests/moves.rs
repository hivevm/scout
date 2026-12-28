//! The latest location of each endpoint and its moves, through the topology's derivation, fed with
//! generated observations and devices, each derivation from the results of the one before
//! (ARC-moves-kept-by-the-topology). The MAC addresses are those of RFC 7042 and the addresses
//! those of RFC 5737, for documentation.

use core_app::{DeriveInput, Derived, Deriver};
use core_model::kinds::{self, forwarding_status, identifier, port_id};
use core_model::schema::inventory::interface::v1::Interface;
use core_model::schema::net::resolution::v1::Resolution;
use core_model::schema::topology::correction::v1::{
    Correction, End as HandEnd, Port as HandPort, correction::Action,
};
use core_model::schema::topology::forwarding::v1::Forwarding;
use core_model::schema::topology::neighbor::v1::{Neighbor, Port as Reported};
use core_model::topology::{Location, Move, Place, PortRef, Topology};
use core_model::{Device, DeviceId, Identifier, Kind, Observation, Resolved, Source};
use mod_topology::Links;
use prost::Message;

const A: &str = "192.0.2.1";
const B: &str = "192.0.2.2";
const MAC_E: &str = "00:00:5e:00:53:01";
const ADDRESS_E: &str = "192.0.2.41";

const T1: i64 = 1_000_000;
const T2: i64 = 2_000_000;
const T3: i64 = 3_000_000;

/// A switch of the inventory at an address, with the interfaces `ge1` to `ge6`.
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
    switch("a", A, "00:00:5e:00:53:0a")
}

fn b() -> Device {
    switch("b", B, "00:00:5e:00:53:0b")
}

/// The endpoint E, founded from its learned MAC address, with the addresses resolved to it by the
/// resolution entries given.
fn e(resolved: &[&str]) -> Device {
    Device {
        id: DeviceId("e".into()),
        scope: "lab".into(),
        identifiers: vec![Identifier::of(identifier::LEARNED_MAC, MAC_E)],
        resolved: resolved
            .iter()
            .map(|&entry| Resolved {
                address: ADDRESS_E.into(),
                mac: MAC_E.into(),
                evidence: vec![entry.into()],
            })
            .collect(),
        ..Device::default()
    }
}

/// The endpoint E as [`e`] gives it, which answers at its address too, so that its own reports
/// name it.
fn e_answering(resolved: &[&str]) -> Device {
    let mut device = e(resolved);
    device
        .identifiers
        .push(Identifier::of(identifier::ADDRESS, ADDRESS_E));
    device
}

/// The observations stored so far, each stamped by its source at the time set last, and the
/// results of the last derivation.
#[derive(Default)]
struct Network {
    seen: Vec<Observation>,
    at_ms: i64,
    earlier: Derived,
}

impl Network {
    /// The observations added next are stamped at `at_ms`.
    fn at(&mut self, at_ms: i64) -> &mut Self {
        self.at_ms = at_ms;
        self
    }

    /// Adds one entry of a complete list of the device at the address, and returns its identifier.
    fn add(&mut self, run: &str, address: &str, kind: (&str, u32), payload: Vec<u8>) -> String {
        let id = format!("o{}", self.seen.len());
        self.seen.push(Observation {
            id: id.clone(),
            source: Some(Source {
                collector: "c1".into(),
                adapter: "test".into(),
                run: run.into(),
            }),
            observed_at_ms: self.at_ms,
            scope: "lab".into(),
            subject: vec![Identifier::of(identifier::ADDRESS, address)],
            kind: Some(Kind::of(kind.0, kind.1)),
            complete: true,
            payload,
        });
        id
    }

    /// The device at the address learned E at the interface, in the VLAN given (0 for none).
    fn learned(&mut self, run: &str, address: &str, interface: u32, vlan: u32) -> String {
        let entry = Forwarding {
            mac: MAC_E.into(),
            interface_index: interface,
            bridge_port: interface,
            vlan,
            status: forwarding_status::LEARNED.into(),
        };
        self.add(run, address, kinds::FORWARDING, entry.encode_to_vec())
    }

    /// The forwarding table of the device at the address, read to its end with no rows.
    fn learned_nothing(&mut self, run: &str, address: &str) -> String {
        let entry = Forwarding::default();
        self.add(run, address, kinds::FORWARDING, entry.encode_to_vec())
    }

    /// The device at the address resolves E's address to its MAC address.
    fn resolves(&mut self, run: &str, address: &str) -> String {
        let entry = Resolution {
            address: ADDRESS_E.into(),
            mac: MAC_E.into(),
            interface_index: 5,
            r#type: kinds::resolution_type::DYNAMIC.into(),
        };
        self.add(run, address, kinds::RESOLUTION, entry.encode_to_vec())
    }

    /// The resolution table of the device at the address, read to its end with no rows.
    fn resolves_nothing(&mut self, run: &str, address: &str) -> String {
        let entry = Resolution::default();
        self.add(run, address, kinds::RESOLUTION, entry.encode_to_vec())
    }

    /// The device at the address reports by LLDP the neighbour at the management address given,
    /// at its local port `eth0` and the neighbour's port `ge<far>`.
    fn reports(&mut self, run: &str, address: &str, neighbour: &str, far: u32) -> String {
        let named = |id: String| Reported {
            id,
            id_type: port_id::INTERFACE_NAME.into(),
            ..Reported::default()
        };
        let neighbor = Neighbor {
            protocol: "lldp".into(),
            local_port: Some(named("eth0".into())),
            management_addresses: vec![neighbour.into()],
            port: Some(named(format!("ge{far}"))),
            ..Neighbor::default()
        };
        self.add(run, address, kinds::NEIGHBOR, neighbor.encode_to_vec())
    }

    /// A link set by hand between the interface `ge<interface>` of A and B's `ge1`.
    fn by_hand(&mut self, interface: u32) {
        self.by_hand_to(interface, ("b", 1));
    }

    /// A link set by hand between the interface `ge<interface>` of A and the device given, at its
    /// interface given, or at none for 0.
    fn by_hand_to(&mut self, interface: u32, (device, far): (&str, u32)) {
        let end = |device: &str, interface: u32| HandEnd {
            device: device.into(),
            port: (interface != 0).then(|| HandPort {
                interface,
                ..HandPort::default()
            }),
            ..HandEnd::default()
        };
        let mut payload = Correction {
            first: Some(end("a", interface)),
            second: Some(end(device, far)),
            ..Correction::default()
        };
        payload.set_action(Action::Set);
        let id = self.add("", "", kinds::LINK_CORRECTION, payload.encode_to_vec());
        let last = self.seen.last_mut().expect("just added");
        last.complete = false;
        last.subject = vec![
            Identifier::of("device", "a"),
            Identifier::of("interface", &interface.to_string()),
            Identifier::of("device", device),
            Identifier::of("interface", &far.to_string()),
        ];
        last.source = Some(Source {
            collector: String::new(),
            adapter: "rest".into(),
            run: id,
        });
    }

    /// Derives from the observations so far and the results of the derivation before, and keeps
    /// what it derived as the earlier results of the next.
    fn derive(&mut self, devices: &[Device]) -> Topology {
        let derived = Links.derive(&DeriveInput {
            scope: "lab".into(),
            observations: self.seen.clone(),
            earlier: self.earlier.clone(),
            devices: devices.to_vec(),
        });
        self.earlier = derived.clone();
        derived.topology
    }
}

/// E's place at the interface `ge<interface>` of the switch, in the VLAN, with the addresses.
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

/// E's latest location.
fn location(place: Place, first_seen_ms: i64, evidence: &[&str], placed: bool) -> Location {
    Location {
        device: DeviceId("e".into()),
        place,
        first_seen_ms,
        evidence: evidence.iter().map(|&e| e.into()).collect(),
        placed,
        left_ms: None,
    }
}

/// A move of E.
fn moved(before: Place, after: Place, at_ms: i64, evidence: &[&str]) -> Move {
    Move {
        device: DeviceId("e".into()),
        before,
        after,
        at_ms,
        evidence: evidence.iter().map(|&e| e.into()).collect(),
    }
}

// Verifies: ARC-moves-kept-by-the-topology G-7
/// E at A port 5, then learned at A port 6 by a later list: its latest location is A port 6, and
/// one move from port 5 to port 6 has the time of the entry that shows it, and names it.
#[test]
fn an_endpoint_at_another_port_records_a_move_with_the_time_of_its_entry() {
    let mut network = Network::default();
    let first = network.at(T1).learned("r1", A, 5, 0);
    let topology = network.derive(&[a(), e(&[])]);
    assert_eq!(
        topology.locations,
        [location(place("a", 5, None, &[]), T1, &[&first], true)]
    );
    assert_eq!(topology.moves, []);

    let second = network.at(T2).learned("r2", A, 6, 0);
    let topology = network.derive(&[a(), e(&[])]);
    assert_eq!(
        topology.locations,
        [location(place("a", 6, None, &[]), T2, &[&second], true)]
    );
    assert_eq!(
        topology.moves,
        [moved(
            place("a", 5, None, &[]),
            place("a", 6, None, &[]),
            T2,
            &[&second]
        )]
    );

    // The next derivation of the same observations keeps the move, and records none anew.
    let again = network.derive(&[a(), e(&[])]);
    assert_eq!(again, topology);
}

// Verifies: ARC-moves-kept-by-the-topology G-7
/// E at A port 5, and in the run of its device's first query A learns it at port 6. The inventory
/// hands the device on under E's identifier, holding E's MAC address at an interface and no longer
/// as its `learned-mac`: one latest location at port 6, and one move from port 5 to port 6. A pin
/// of what the topology does with an identifier that stays; clause 11 of
/// API-endpoints-continued-by-their-device gives it the identifier.
#[test]
fn an_endpoint_kept_across_its_devices_first_query_records_its_move() {
    let mut network = Network::default();
    network.at(T1).learned("r1", A, 5, 0);
    network.derive(&[a(), e(&[])]);

    let queried = Device {
        id: DeviceId("e".into()),
        scope: "lab".into(),
        identifiers: vec![
            Identifier::of(identifier::ADDRESS, ADDRESS_E),
            Identifier::of(identifier::SERIAL, "890:S1"),
        ],
        interfaces: vec![Interface {
            index: 2,
            name: "port2".into(),
            mac: MAC_E.into(),
            ..Interface::default()
        }],
        ..Device::default()
    };
    let second = network.at(T2).learned("r2", A, 6, 0);
    let topology = network.derive(&[a(), queried]);
    assert_eq!(
        topology.locations,
        [location(place("a", 6, None, &[]), T2, &[&second], true)],
        "{topology:#?}"
    );
    assert_eq!(
        topology.moves,
        [moved(
            place("a", 5, None, &[]),
            place("a", 6, None, &[]),
            T2,
            &[&second]
        )]
    );
}

// Verifies: ARC-moves-kept-by-the-topology G-7
/// E at the same port in VLAN 10 and then in VLAN 20 moves; from VLAN 20 to an unknown VLAN it
/// does not, since only one VLAN is known.
#[test]
fn an_endpoint_in_another_vlan_records_a_move() {
    let mut network = Network::default();
    network.at(T1).learned("r1", A, 5, 10);
    let topology = network.derive(&[a(), e(&[])]);
    assert_eq!(topology.locations[0].place, place("a", 5, Some(10), &[]));

    let twenty = network.at(T2).learned("r2", A, 5, 20);
    let topology = network.derive(&[a(), e(&[])]);
    let vlan_move = moved(
        place("a", 5, Some(10), &[]),
        place("a", 5, Some(20), &[]),
        T2,
        &[&twenty],
    );
    assert_eq!(topology.moves, std::slice::from_ref(&vlan_move));
    // E stayed at the port, so it was first seen there at T1.
    assert_eq!(
        topology.locations,
        [location(place("a", 5, Some(20), &[]), T1, &[&twenty], true)]
    );

    let unknown = network.at(T3).learned("r3", A, 5, 0);
    let topology = network.derive(&[a(), e(&[])]);
    assert_eq!(topology.moves, [vlan_move]);
    assert_eq!(
        topology.locations,
        [location(place("a", 5, None, &[]), T1, &[&unknown], true)]
    );
}

// Verifies: ARC-moves-kept-by-the-topology G-7
/// E at A port 5 in a forwarding list stored at T1 and unchanged since, then a resolution entry
/// stored at T2 resolves an address E did not hold: a move at T2, the time of the resolution
/// entry, not T1, with that entry as its evidence.
#[test]
fn an_endpoint_at_a_new_address_records_a_move() {
    let mut network = Network::default();
    let entry = network.at(T1).learned("r1", A, 5, 0);
    network.derive(&[a(), e(&[])]);

    let resolution = network.at(T2).resolves("r2", A);
    let topology = network.derive(&[a(), e(&[&resolution])]);
    assert_eq!(
        topology.moves,
        [moved(
            place("a", 5, None, &[]),
            place("a", 5, None, &[ADDRESS_E]),
            T2,
            &[&resolution]
        )]
    );
    assert_eq!(
        topology.locations,
        [location(
            place("a", 5, None, &[ADDRESS_E]),
            T1,
            &[&entry],
            true
        )]
    );
}

// Verifies: ARC-moves-kept-by-the-topology G-7
/// E's resolved address leaves the resolution list in force and returns while E stays at A port
/// 5: no move, and the latest location keeps the address throughout.
#[test]
fn an_address_that_leaves_and_returns_records_no_move() {
    let mut network = Network::default();
    let entry = network.at(T1).learned("r1", A, 5, 0);
    let resolution = network.resolves("r1", A);
    let held = location(place("a", 5, None, &[ADDRESS_E]), T1, &[&entry], true);
    let topology = network.derive(&[a(), e(&[&resolution])]);
    assert_eq!(topology.locations, std::slice::from_ref(&held));
    assert_eq!(topology.moves, []);

    network.at(T2).resolves_nothing("r2", A);
    let topology = network.derive(&[a(), e(&[])]);
    assert_eq!(topology.locations, std::slice::from_ref(&held));
    assert_eq!(topology.moves, []);

    let back = network.at(T3).resolves("r3", A);
    let topology = network.derive(&[a(), e(&[&back])]);
    assert_eq!(topology.locations, [held]);
    assert_eq!(topology.moves, []);
}

// Verifies: ARC-moves-kept-by-the-topology G-7
/// E left every forwarding list in force: its latest location stays, marked left, and no move is
/// recorded.
#[test]
fn an_endpoint_that_left_every_table_keeps_its_latest_location() {
    let mut network = Network::default();
    let entry = network.at(T1).learned("r1", A, 5, 0);
    network.derive(&[a(), e(&[])]);

    network.at(T2).learned_nothing("r2", A);
    let topology = network.derive(&[a(), e(&[])]);
    assert_eq!(topology.links, []);
    assert_eq!(
        topology.locations,
        [location(place("a", 5, None, &[]), T1, &[&entry], false)]
    );
    assert_eq!(topology.moves, []);

    // E is no longer in the inventory either: its latest location still stays.
    let topology = network.derive(&[a()]);
    assert_eq!(
        topology.locations,
        [location(place("a", 5, None, &[]), T1, &[&entry], false)]
    );
}

// Verifies: ARC-moves-kept-by-the-topology G-7
/// E's latest location marked left, and then a list places E there again: it is marked placed, and
/// no move is recorded.
#[test]
fn a_latest_location_placed_again_is_marked_placed() {
    let mut network = Network::default();
    network.at(T1).learned("r1", A, 5, 0);
    network.derive(&[a(), e(&[])]);
    network.at(T2).learned_nothing("r2", A);
    let topology = network.derive(&[a(), e(&[])]);
    assert!(!topology.locations[0].placed);

    let again = network.at(T3).learned("r3", A, 5, 0);
    let topology = network.derive(&[a(), e(&[])]);
    assert_eq!(
        topology.locations,
        [location(place("a", 5, None, &[]), T1, &[&again], true)]
    );
    assert_eq!(topology.moves, []);
}

// Verifies: ARC-moves-kept-by-the-topology G-7
/// E learned at access ports of two switches has no location: no move from its latest location,
/// which stays, marked left; and an endpoint first learned so gets no location.
#[test]
fn an_endpoint_at_two_access_ports_records_no_move() {
    let mut network = Network::default();
    let entry = network.at(T1).learned("r1", A, 5, 0);
    network.derive(&[a(), b(), e(&[])]);

    network.at(T2).learned("r2", A, 5, 0);
    network.learned("r2", B, 3, 0);
    let topology = network.derive(&[a(), b(), e(&[])]);
    assert_eq!(topology.links, []);
    assert_eq!(topology.moves, []);
    assert_eq!(
        topology.locations,
        [location(place("a", 5, None, &[]), T1, &[&entry], false)]
    );

    let mut first = Network::default();
    first.at(T1).learned("r1", A, 5, 0);
    first.learned("r1", B, 3, 0);
    let topology = first.derive(&[a(), b(), e(&[])]);
    assert_eq!(topology.locations, []);
    assert_eq!(topology.moves, []);
}

// Verifies: ARC-moves-kept-by-the-topology ARC-hand-set-links-are-corrections G-7
/// A link set by hand at A port 5 hides E's link in the state derived there: no link places E, so
/// it gets no location, and its latest location elsewhere is marked left, with no move.
#[test]
fn an_endpoint_whose_link_a_link_set_by_hand_hides_has_no_location() {
    let mut network = Network::default();
    network.at(T1).by_hand(5);
    network.learned("r1", A, 5, 0);
    let topology = network.derive(&[a(), b(), e(&[])]);
    assert_eq!(topology.locations, [], "{topology:#?}");

    let mut network = Network::default();
    let entry = network.at(T1).learned("r1", A, 4, 0);
    network.derive(&[a(), b(), e(&[])]);
    network.at(T2).by_hand(5);
    network.learned("r2", A, 5, 0);
    let topology = network.derive(&[a(), b(), e(&[])]);
    assert_eq!(topology.moves, []);
    assert_eq!(
        topology.locations,
        [location(place("a", 4, None, &[]), T1, &[&entry], false)]
    );
}

// Verifies: ARC-moves-kept-by-the-topology G-7
/// A learned E at port 5, and E reports A by LLDP at A's port `ge5`: the reported link between
/// them stands instead of E's link in the state derived, and a reported link places no endpoint,
/// so E gets no location; its latest location at port 4 is marked left, with no move.
#[test]
fn an_endpoint_linked_by_a_report_at_its_port_has_no_location() {
    let mut network = Network::default();
    network.at(T1).learned("r1", A, 5, 0);
    network.reports("r1", ADDRESS_E, A, 5);
    let topology = network.derive(&[a(), e_answering(&[])]);
    assert_eq!(topology.links.len(), 1, "{topology:#?}");
    assert_eq!(topology.locations, [], "{topology:#?}");

    let mut network = Network::default();
    let entry = network.at(T1).learned("r1", A, 4, 0);
    network.derive(&[a(), e_answering(&[])]);
    network.at(T2).learned("r2", A, 5, 0);
    network.reports("r2", ADDRESS_E, A, 5);
    let topology = network.derive(&[a(), e_answering(&[])]);
    assert_eq!(topology.moves, []);
    assert_eq!(
        topology.locations,
        [location(place("a", 4, None, &[]), T1, &[&entry], false)]
    );
}

// Verifies: ARC-moves-kept-by-the-topology G-7
/// A learned E at port 5, and E reports A by LLDP at A's port `ge3`: the reported link at another
/// port of the same switch hides E's link in the state derived, so E gets no location.
#[test]
fn an_endpoint_linked_by_a_report_at_another_port_has_no_location() {
    let mut network = Network::default();
    network.at(T1).learned("r1", A, 5, 0);
    network.reports("r1", ADDRESS_E, A, 3);
    let topology = network.derive(&[a(), e_answering(&[])]);
    assert_eq!(topology.links.len(), 1, "{topology:#?}");
    assert_eq!(topology.locations, [], "{topology:#?}");
}

// Verifies: ARC-moves-kept-by-the-topology ARC-hand-set-links-are-corrections G-7
/// A link set by hand between A port 5 and E, where A learned E: only a link in the state derived
/// places an endpoint, so E gets no location, with or without a port at E's end.
#[test]
fn an_endpoint_linked_by_hand_at_its_port_has_no_location() {
    for far in [0, 1] {
        let mut network = Network::default();
        network.at(T1).by_hand_to(5, ("e", far));
        network.learned("r1", A, 5, 0);
        let topology = network.derive(&[a(), e(&[])]);
        assert_eq!(topology.links.len(), 1, "{topology:#?}");
        assert_eq!(topology.locations, [], "{topology:#?}");
    }
}

// Verifies: ARC-moves-kept-by-the-topology G-7
/// E at A port 5 in VLAN 10, then in an unknown VLAN, then in VLAN 20: the unknown VLAN clears the
/// VLAN of the latest location, so no move is recorded.
#[test]
fn an_endpoint_in_vlan_10_then_unknown_then_20_records_no_move() {
    let mut network = Network::default();
    network.at(T1).learned("r1", A, 5, 10);
    network.derive(&[a(), e(&[])]);
    network.at(T2).learned("r2", A, 5, 0);
    network.derive(&[a(), e(&[])]);
    let twenty = network.at(T3).learned("r3", A, 5, 20);
    let topology = network.derive(&[a(), e(&[])]);
    assert_eq!(topology.moves, []);
    assert_eq!(
        topology.locations,
        [location(place("a", 5, Some(20), &[]), T1, &[&twenty], true)]
    );
}

// Verifies: ARC-moves-kept-by-the-topology G-7
/// Entries of one placement of which one names VLAN 10 and one names none give VLAN 10; entries
/// of VLAN 10 and VLAN 20 give none.
#[test]
fn entries_of_one_placement_give_the_one_vlan_they_name() {
    let mut network = Network::default();
    network.at(T1).learned("r1", A, 5, 10);
    network.learned("r1", A, 5, 0);
    let topology = network.derive(&[a(), e(&[])]);
    assert_eq!(topology.locations.len(), 1, "{topology:#?}");
    assert_eq!(topology.locations[0].place, place("a", 5, Some(10), &[]));

    let mut network = Network::default();
    network.at(T1).learned("r1", A, 5, 10);
    network.learned("r1", A, 5, 20);
    let topology = network.derive(&[a(), e(&[])]);
    assert_eq!(topology.locations.len(), 1, "{topology:#?}");
    assert_eq!(topology.locations[0].place, place("a", 5, None, &[]));
}

// Verifies: ARC-moves-kept-by-the-topology G-7
/// A's interface 5 renamed between two lists that place E there: the port is its interface, so
/// no move is recorded, and the latest location names the port by its new name.
#[test]
fn a_renamed_interface_records_no_move() {
    let mut network = Network::default();
    network.at(T1).learned("r1", A, 5, 0);
    network.derive(&[a(), e(&[])]);

    let mut renamed = a();
    renamed.interfaces[4].name = "port5".into();
    let entry = network.at(T2).learned("r2", A, 5, 0);
    let topology = network.derive(&[renamed, e(&[])]);
    assert_eq!(topology.moves, []);
    let mut at = place("a", 5, None, &[]);
    at.port.name = "port5".into();
    assert_eq!(topology.locations, [location(at, T1, &[&entry], true)]);
}
