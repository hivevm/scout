//! The SNMP adapter at the scan dispatch port, against an agent in the test process: the
//! neighbours a device reports by LLDP and by CDP.
//!
//! The tables are this project's own test data, in the layout of LLDP-MIB (IEEE 802.1AB-2005) and
//! CISCO-CDP-MIB, which `src/mib.rs` names with their origin. The addresses are those of RFC 5737,
//! RFC 3849, and RFC 7042 for documentation.

mod support;

use std::time::Duration;

use async_snmp::Value;
use collector::Rates;
use core_app::ScanDispatch;
use core_model::schema::topology::neighbor::v1::{Neighbor, Port};
use core_model::{Batch, Identifier};
use prost::Message;
use support::{Agent, Objects, TARGET, dispatch, failures, job, of_kind, oid, text};

const SYSTEM: [u32; 7] = [1, 3, 6, 1, 2, 1, 1];
const LLDP_LOC_PORT: [u32; 10] = [1, 0, 8802, 1, 1, 2, 1, 3, 7, 1];
const LLDP_REM: [u32; 10] = [1, 0, 8802, 1, 1, 2, 1, 4, 1, 1];
const LLDP_REM_MAN_ADDR: [u32; 10] = [1, 0, 8802, 1, 1, 2, 1, 4, 2, 1];
const CDP_CACHE: [u32; 13] = [1, 3, 6, 1, 4, 1, 9, 9, 23, 1, 2, 1, 1];

fn octets(bytes: &[u8]) -> Value {
    Value::OctetString(bytes.to_vec().into())
}

/// A device with its system group alone.
fn device() -> Objects {
    let mut objects = Objects::new();
    objects.insert(oid(&SYSTEM, &[1, 0]), text("Test switch"));
    objects.insert(oid(&SYSTEM, &[5, 0]), text("sw-lab-2"));
    objects
}

/// LLDP-MIB `LldpPortIdSubtype`: `macAddress` and `interfaceName`.
const PORT_MAC: i32 = 3;
const PORT_NAME: i32 = 5;

/// The local ports: number 49 is the port `xe1`, whose interface index is not 49; number 2 is
/// `ge2`.
fn with_local_ports(objects: &mut Objects) {
    for (number, name, description) in [(2, "ge2", "Port 2"), (49, "xe1", "Uplink 1")] {
        objects.insert(oid(&LLDP_LOC_PORT, &[2, number]), Value::Integer(PORT_NAME));
        objects.insert(oid(&LLDP_LOC_PORT, &[3, number]), text(name));
        objects.insert(oid(&LLDP_LOC_PORT, &[4, number]), text(description));
    }
}

/// Two LLDP neighbours, each indexed by time mark, local port number, and its own index:
/// - at port 49, a switch by its MAC chassis ID and its port name, with an IPv4 and an IPv6
///   management address;
/// - at port 2, an access point by a local chassis ID and its port's MAC address, with a
///   description.
fn with_lldp_neighbours(objects: &mut Objects) {
    let core = [0, 49, 1];
    let ap = [0, 2, 3];
    for (index, chassis_subtype, chassis, port_subtype, port, description, name) in [
        (
            core,
            4,
            octets(&[0x00, 0x00, 0x5e, 0x00, 0x53, 0xaa]),
            PORT_NAME,
            text("ge0/1"),
            "",
            "core-1",
        ),
        (
            ap,
            7,
            text("AP-0042"),
            PORT_MAC,
            octets(&[0x00, 0x00, 0x5e, 0x00, 0x53, 0xbb]),
            "eth0",
            "ap-1",
        ),
    ] {
        let column = |n: u32| oid(&LLDP_REM, &oid(&[n], &index));
        objects.insert(column(4), Value::Integer(chassis_subtype));
        objects.insert(column(5), chassis);
        objects.insert(column(6), Value::Integer(port_subtype));
        objects.insert(column(7), port);
        objects.insert(column(8), text(description));
        objects.insert(column(9), text(name));
    }
    // The management addresses of the switch: family, length, and octets in the index.
    let v4 = [1, 4, 192, 0, 2, 1];
    let v6 = [
        2, 16, 0x20, 0x01, 0x0d, 0xb8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x01,
    ];
    for address in [&v4[..], &v6[..]] {
        let index = oid(&core, address);
        // `lldpRemManAddrIfSubtype` ifIndex(2).
        objects.insert(
            oid(&LLDP_REM_MAN_ADDR, &oid(&[3], &index)),
            Value::Integer(2),
        );
    }
}

/// One CDP neighbour at the local interface of index 3.
fn with_cdp_neighbour(objects: &mut Objects) {
    let column = |n: u32| oid(&CDP_CACHE, &[n, 3, 1]);
    // `CiscoNetworkProtocol` ip(1).
    objects.insert(column(3), Value::Integer(1));
    objects.insert(column(4), octets(&[198, 51, 100, 7]));
    objects.insert(column(6), text("edge-2"));
    objects.insert(column(7), text("GigabitEthernet0/2"));
}

/// The neighbour observations of a protocol, each decoded with whether it is complete.
fn neighbours(batch: &Batch, protocol: &str) -> Vec<(Neighbor, bool)> {
    of_kind(batch, "topology.neighbor")
        .iter()
        .map(|o| (Neighbor::decode(o.payload.as_slice()).unwrap(), o.complete))
        .filter(|(n, _)| n.protocol == protocol)
        .collect()
}

/// The neighbours of a protocol, asserting that their list is complete.
fn complete(batch: &Batch, protocol: &str) -> Vec<Neighbor> {
    neighbours(batch, protocol)
        .into_iter()
        .map(|(n, complete)| {
            assert!(complete, "{n:?}");
            n
        })
        .collect()
}

fn port(id: &str, id_type: &str, description: &str, number: u32) -> Option<Port> {
    Some(Port {
        id: id.into(),
        id_type: id_type.into(),
        description: description.into(),
        number,
    })
}

/// The complete, empty list of a protocol: one complete observation that sets the protocol alone.
fn assert_empty_list(batch: &Batch, protocol: &str) {
    let listed = neighbours(batch, protocol);
    let marker = Neighbor {
        protocol: protocol.into(),
        ..Neighbor::default()
    };
    assert_eq!(listed, [(marker, true)], "{batch:?}");
}

// Verifies: G-8
#[test]
fn each_lldp_neighbour_arrives_with_its_local_port_identifiers_and_addresses() {
    let mut objects = device();
    with_local_ports(&mut objects);
    with_lldp_neighbours(&mut objects);
    with_cdp_neighbour(&mut objects);
    let batch = dispatch(&Agent::start(objects));
    assert_eq!(failures(&batch), []);
    assert_eq!(
        complete(&batch, "lldp"),
        [
            Neighbor {
                management_addresses: vec![],
                protocol: "lldp".into(),
                local_port: port("ge2", "interface-name", "Port 2", 2),
                chassis_id: "AP-0042".into(),
                port: port("00:00:5e:00:53:bb", "mac", "eth0", 0),
                name: "ap-1".into(),
            },
            Neighbor {
                management_addresses: vec!["192.0.2.1".into(), "2001:db8::1".into()],
                protocol: "lldp".into(),
                local_port: port("xe1", "interface-name", "Uplink 1", 49),
                chassis_id: "00:00:5e:00:53:aa".into(),
                port: port("ge0/1", "interface-name", "", 0),
                name: "core-1".into(),
            },
        ]
    );
    // Both protocols' neighbours of one subject arrive in one batch.
    let subject = vec![
        Identifier::of("address", TARGET),
        Identifier::of("engine-id", support::ENGINE_HEX),
    ];
    let reported = of_kind(&batch, "topology.neighbor");
    assert_eq!(reported.len(), 3, "{batch:?}");
    assert!(
        reported.iter().all(|o| o.subject == subject),
        "{reported:?}"
    );
}

// Verifies: G-8
#[test]
fn each_cdp_neighbour_arrives_with_its_device_id_port_and_address() {
    let mut objects = device();
    with_cdp_neighbour(&mut objects);
    let batch = dispatch(&Agent::start(objects));
    assert_eq!(failures(&batch), []);
    assert_eq!(
        complete(&batch, "cdp"),
        [Neighbor {
            management_addresses: vec!["198.51.100.7".into()],
            protocol: "cdp".into(),
            local_port: port("3", "interface-index", "", 0),
            chassis_id: String::new(),
            port: port("GigabitEthernet0/2", "interface-name", "", 0),
            name: "edge-2".into(),
        }]
    );
}

// Verifies: G-8
#[test]
fn a_local_lldp_port_number_is_named_as_the_local_port_table_names_it() {
    let mut objects = device();
    with_local_ports(&mut objects);
    with_lldp_neighbours(&mut objects);
    let batch = dispatch(&Agent::start(objects));
    let at_49: Vec<Port> = complete(&batch, "lldp")
        .into_iter()
        .filter_map(|n| n.local_port)
        .filter(|p| p.number == 49)
        .collect();
    assert_eq!(
        at_49,
        [port("xe1", "interface-name", "Uplink 1", 49).unwrap()]
    );
}

// Verifies: G-8
#[test]
fn a_neighbour_port_id_of_a_mac_address_comes_with_its_description() {
    let mut objects = device();
    with_local_ports(&mut objects);
    with_lldp_neighbours(&mut objects);
    let batch = dispatch(&Agent::start(objects));
    let by_mac: Vec<Port> = complete(&batch, "lldp")
        .into_iter()
        .filter_map(|n| n.port)
        .filter(|p| p.id_type == "mac")
        .collect();
    assert_eq!(
        by_mac,
        [port("00:00:5e:00:53:bb", "mac", "eth0", 0).unwrap()]
    );
}

// Verifies: G-17
#[test]
fn an_lldp_table_read_to_its_end_with_no_rows_is_one_complete_empty_list() {
    let mut objects = device();
    with_local_ports(&mut objects);
    with_lldp_neighbours(&mut objects);
    let agent = Agent::start(objects);
    let before = dispatch(&agent);
    assert_eq!(complete(&before, "lldp").len(), 2);

    // Both neighbours are gone, and the table holds no row.
    agent
        .objects
        .lock()
        .unwrap()
        .retain(|o, _| !o.starts_with(&LLDP_REM) && !o.starts_with(&LLDP_REM_MAN_ADDR));
    let after = dispatch(&agent);
    assert_empty_list(&after, "lldp");
    let [listed] = of_kind(&after, "topology.neighbor")
        .into_iter()
        .filter(|o| Neighbor::decode(o.payload.as_slice()).unwrap().protocol == "lldp")
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    // Its payload is not empty: it names the protocol, so that it replaces the list of LLDP
    // alone.
    assert!(!listed.payload.is_empty(), "{listed:?}");
    assert_eq!(failures(&after), []);
}

// Verifies: G-17
#[test]
fn an_agent_without_lldp_or_cdp_records_no_failure_and_two_empty_lists() {
    let batch = dispatch(&Agent::start(device()));
    assert_eq!(failures(&batch), []);
    assert_empty_list(&batch, "lldp");
    assert_empty_list(&batch, "cdp");
    assert_eq!(of_kind(&batch, "topology.neighbor").len(), 2, "{batch:?}");
}

// Verifies: G-17
#[test]
fn an_lldp_table_cut_off_is_incomplete_and_a_failure_of_its_step() {
    let mut objects = device();
    with_local_ports(&mut objects);
    with_lldp_neighbours(&mut objects);
    with_cdp_neighbour(&mut objects);
    // The agent answers the first row of each column of the neighbours, then nothing in time.
    let stalled = |oid: &[u32]| oid.starts_with(&LLDP_REM) && oid.len() > LLDP_REM.len() + 1;
    let agent = Agent::stalling(objects, stalled);
    let state = tempfile::tempdir().unwrap();
    let batch = agent
        .collector_with(&state, Rates::default(), |s| {
            s.repetitions = 1;
            s.timeout = Duration::from_millis(300);
            s.retries = 0;
        })
        .dispatch(&job(), &[support::community()]);
    let lldp = neighbours(&batch, "lldp");
    assert!(!lldp.is_empty(), "{batch:?}");
    assert!(lldp.iter().all(|(_, complete)| !complete), "{lldp:?}");
    assert_eq!(complete(&batch, "cdp").len(), 1);
    let [failure] = failures(&batch).try_into().unwrap();
    assert_eq!(failure.step, "lldp");
    assert!(failure.reason.contains("timeout"), "{failure:?}");
}

/// One LLDP neighbour at local port 49 by its port name, under each time mark of `marks` with the
/// system name `core-<mark>`, and its IPv4 management address under each of `address_marks`.
fn with_marked_neighbour(objects: &mut Objects, marks: &[u32], address_marks: &[u32]) {
    for mark in marks {
        let column = |n: u32| oid(&LLDP_REM, &[n, *mark, 49, 1]);
        objects.insert(column(4), Value::Integer(7));
        objects.insert(column(5), text("core-1"));
        objects.insert(column(6), Value::Integer(PORT_NAME));
        objects.insert(column(7), text("ge0/1"));
        objects.insert(column(9), text(&format!("core-{mark}")));
    }
    for mark in address_marks {
        objects.insert(
            oid(&LLDP_REM_MAN_ADDR, &[3, *mark, 49, 1, 1, 4, 192, 0, 2, 1]),
            Value::Integer(2),
        );
    }
}

// Verifies: G-8
#[test]
fn a_management_address_joins_its_neighbour_under_another_time_mark() {
    let mut objects = device();
    with_local_ports(&mut objects);
    with_marked_neighbour(&mut objects, &[100], &[250]);
    // A second neighbour behind port 49 and one behind port 50, each with its own address under
    // a mark of its own: an address joins by both the port number and the neighbour index.
    for (index, address) in [([100, 49, 2], 2), ([100, 50, 1], 3)] {
        with_neighbour(
            &mut objects,
            index,
            (7, text("AP-0042")),
            (PORT_NAME, text("eth0")),
        );
        let [_, number, own] = index;
        objects.insert(
            oid(
                &LLDP_REM_MAN_ADDR,
                &[3, 300, number, own, 1, 4, 192, 0, 2, address],
            ),
            Value::Integer(2),
        );
    }
    let batch = dispatch(&Agent::start(objects));
    let addresses: Vec<Vec<String>> = complete(&batch, "lldp")
        .into_iter()
        .map(|n| n.management_addresses)
        .collect();
    assert_eq!(
        addresses,
        [
            vec!["192.0.2.1".to_owned()],
            vec!["192.0.2.2".to_owned()],
            vec!["192.0.2.3".to_owned()],
        ]
    );
}

// Verifies: G-8
#[test]
fn one_neighbour_under_two_time_marks_is_one_observation() {
    let mut objects = device();
    with_local_ports(&mut objects);
    // The rows of the two marks differ by their system name, and the address is served under
    // both marks.
    with_marked_neighbour(&mut objects, &[100, 200], &[100, 200]);
    let batch = dispatch(&Agent::start(objects));
    assert_eq!(
        complete(&batch, "lldp"),
        [Neighbor {
            management_addresses: vec!["192.0.2.1".into()],
            protocol: "lldp".into(),
            local_port: port("xe1", "interface-name", "Uplink 1", 49),
            chassis_id: "core-1".into(),
            port: port("ge0/1", "interface-name", "", 0),
            name: "core-200".into(),
        }]
    );
}

/// One LLDP neighbour of the index, with the chassis ID and the port ID of their subtypes.
fn with_neighbour(
    objects: &mut Objects,
    index: [u32; 3],
    chassis: (i32, Value),
    port: (i32, Value),
) {
    let column = |n: u32| oid(&LLDP_REM, &oid(&[n], &index));
    objects.insert(column(4), Value::Integer(chassis.0));
    objects.insert(column(5), chassis.1);
    objects.insert(column(6), Value::Integer(port.0));
    objects.insert(column(7), port.1);
}

/// The IPv6 documentation address `2001:db8::` with the last octet given.
fn ipv6(last: u8) -> Vec<u8> {
    let mut octets = vec![0x20, 0x01, 0x0d, 0xb8];
    octets.resize(15, 0);
    octets.push(last);
    octets
}

/// An agent whose GetNext after the first row of each column under the prefix stays unanswered,
/// queried with one row per request and a short timeout.
fn dispatch_stalled_under(objects: Objects, prefix: &'static [u32]) -> Batch {
    let stalled = move |oid: &[u32]| oid.starts_with(prefix) && oid.len() > prefix.len() + 1;
    let agent = Agent::stalling(objects, stalled);
    let state = tempfile::tempdir().unwrap();
    agent
        .collector_with(&state, Rates::default(), |s| {
            s.repetitions = 1;
            s.timeout = Duration::from_millis(300);
            s.retries = 0;
        })
        .dispatch(&job(), &[support::community()])
}

/// Asserts that the LLDP list is incomplete, that CDP's is not, and that the one failure is of
/// step `lldp`.
fn assert_lldp_cut_off(batch: &Batch) {
    let lldp = neighbours(batch, "lldp");
    assert!(!lldp.is_empty(), "{batch:?}");
    assert!(lldp.iter().all(|(_, complete)| !complete), "{lldp:?}");
    assert_eq!(complete(batch, "cdp").len(), 1);
    let [failure] = failures(batch).try_into().unwrap();
    assert_eq!(failure.step, "lldp");
    assert!(failure.reason.contains("timeout"), "{failure:?}");
}

// Verifies: G-8
#[test]
fn a_local_port_the_local_port_table_has_no_row_for_keeps_its_number_alone() {
    let mut objects = device();
    with_local_ports(&mut objects);
    with_neighbour(
        &mut objects,
        [0, 7, 1],
        (7, text("AP-0042")),
        (PORT_NAME, text("eth0")),
    );
    let batch = dispatch(&Agent::start(objects));
    let local: Vec<Option<Port>> = complete(&batch, "lldp")
        .into_iter()
        .map(|n| n.local_port)
        .collect();
    assert_eq!(local, [port("", "", "", 7)]);
}

// Verifies: G-17
#[test]
fn an_lldp_local_port_table_cut_off_makes_the_lldp_list_incomplete() {
    let mut objects = device();
    with_local_ports(&mut objects);
    with_lldp_neighbours(&mut objects);
    with_cdp_neighbour(&mut objects);
    assert_lldp_cut_off(&dispatch_stalled_under(objects, &LLDP_LOC_PORT));
}

// Verifies: G-17
#[test]
fn an_lldp_management_address_table_cut_off_makes_the_lldp_list_incomplete() {
    let mut objects = device();
    with_local_ports(&mut objects);
    with_lldp_neighbours(&mut objects);
    with_cdp_neighbour(&mut objects);
    assert_lldp_cut_off(&dispatch_stalled_under(objects, &LLDP_REM_MAN_ADDR));
}

// Verifies: G-8
#[test]
fn each_lldp_port_id_subtype_gives_its_type_and_form() {
    let mut objects = device();
    let mut network_v6 = vec![2];
    network_v6.extend(ipv6(9));
    let ports = [
        (1, text("Uplink to core")),
        (2, text("module 1")),
        (3, octets(&[0x00, 0x00, 0x5e, 0x00, 0x53, 0xcc])),
        (3, octets(&[0x00, 0x00, 0x5e, 0x00, 0x53])),
        (4, octets(&[1, 192, 0, 2, 9])),
        (4, octets(&network_v6)),
        (4, octets(&[6, 1, 2, 3])),
        (5, text("ge0/1")),
        (6, text("ab1")),
        (7, text("17")),
    ];
    for (own, port) in (1..).zip(ports) {
        with_neighbour(&mut objects, [0, 2, own], (7, text("AP-0042")), port);
    }
    let batch = dispatch(&Agent::start(objects));
    let ports: Vec<(String, String)> = complete(&batch, "lldp")
        .into_iter()
        .map(|n| n.port.unwrap())
        .map(|p| (p.id, p.id_type))
        .collect();
    let expected = [
        ("Uplink to core", "interface-alias"),
        ("module 1", "port-component"),
        ("00:00:5e:00:53:cc", "mac"),
        ("00005e0053", "mac"),
        ("192.0.2.9", "network-address"),
        ("2001:db8::9", "network-address"),
        ("06010203", "network-address"),
        ("ge0/1", "interface-name"),
        ("616231", "agent-circuit-id"),
        ("17", "local"),
    ]
    .map(|(id, kind)| (id.to_owned(), kind.to_owned()));
    assert_eq!(ports, expected);
}

// Verifies: G-8
#[test]
fn a_chassis_id_of_a_network_address_is_text_and_of_a_mac_of_another_length_hexadecimal() {
    let mut objects = device();
    let chassis = [
        (5, octets(&[1, 192, 0, 2, 9])),
        (4, octets(&[0x00, 0x00, 0x5e, 0x00, 0x53, 0xcc, 0x01])),
    ];
    for (own, chassis) in (1..).zip(chassis) {
        with_neighbour(
            &mut objects,
            [0, 2, own],
            chassis,
            (PORT_NAME, text("eth0")),
        );
    }
    let batch = dispatch(&Agent::start(objects));
    let chassis: Vec<String> = complete(&batch, "lldp")
        .into_iter()
        .map(|n| n.chassis_id)
        .collect();
    assert_eq!(chassis, ["192.0.2.9", "00005e0053cc01"]);
}

// Verifies: G-8
#[test]
fn a_management_address_index_that_is_no_ip_address_is_left_out() {
    let mut objects = device();
    with_neighbour(
        &mut objects,
        [0, 2, 1],
        (7, text("AP-0042")),
        (PORT_NAME, text("eth0")),
    );
    for address in [
        // The length says 5, and four octets follow.
        &[1, 5, 192, 0, 2, 1][..],
        // An arc above 255 is no octet.
        &[1, 4, 192, 0, 2, 256],
        // The family 3 is neither IPv4 nor IPv6.
        &[3, 4, 192, 0, 2, 3],
        &[1, 4, 192, 0, 2, 4],
    ] {
        objects.insert(
            oid(&LLDP_REM_MAN_ADDR, &oid(&[3, 0, 2, 1], address)),
            Value::Integer(2),
        );
    }
    let batch = dispatch(&Agent::start(objects));
    let addresses: Vec<Vec<String>> = complete(&batch, "lldp")
        .into_iter()
        .map(|n| n.management_addresses)
        .collect();
    assert_eq!(addresses, [vec!["192.0.2.4".to_owned()]]);
}

// Verifies: G-8
#[test]
fn a_cdp_address_arrives_by_its_protocol_and_its_length() {
    let mut objects = device();
    // `CiscoNetworkProtocol` ip(1) and ipv6(20), each with the octets of its own length and of
    // the other's.
    let rows = [(20, ipv6(7)), (1, ipv6(8)), (20, vec![198, 51, 100, 9])];
    for (interface, (kind, address)) in (3..).zip(rows) {
        let column = |n: u32| oid(&CDP_CACHE, &[n, interface, 1]);
        objects.insert(column(3), Value::Integer(kind));
        objects.insert(column(4), octets(&address));
        objects.insert(column(6), text("edge-2"));
    }
    let batch = dispatch(&Agent::start(objects));
    let addresses: Vec<Vec<String>> = complete(&batch, "cdp")
        .into_iter()
        .map(|n| n.management_addresses)
        .collect();
    assert_eq!(addresses, [vec!["2001:db8::7".to_owned()], vec![], vec![]]);
}

// Verifies: G-17
#[test]
fn a_neighbour_table_with_a_row_of_an_unreadable_index_is_incomplete_and_a_failure_of_its_step() {
    let mut objects = device();
    // An LLDP row lacks the time mark; a CDP row carries one arc too many.
    let lldp = |n: u32| oid(&LLDP_REM, &[n, 2, 1]);
    objects.insert(lldp(4), Value::Integer(7));
    objects.insert(lldp(5), text("AP-0042"));
    let cdp = |n: u32| oid(&CDP_CACHE, &[n, 4, 1, 1]);
    objects.insert(cdp(6), text("edge-3"));
    // Beside each, a readable row, which arrives, as incomplete.
    with_neighbour(
        &mut objects,
        [0, 2, 1],
        (7, text("AP-0042")),
        (PORT_NAME, text("eth0")),
    );
    with_cdp_neighbour(&mut objects);
    let batch = dispatch(&Agent::start(objects));
    for (protocol, name) in [("lldp", "AP-0042"), ("cdp", "edge-2")] {
        let listed = neighbours(&batch, protocol);
        let names: Vec<String> = listed
            .iter()
            .map(|(n, _)| match protocol {
                "lldp" => n.chassis_id.clone(),
                _ => n.name.clone(),
            })
            .collect();
        assert_eq!(names, [name], "{listed:?}");
        assert!(listed.iter().all(|(_, complete)| !complete), "{listed:?}");
    }
    let steps: Vec<String> = failures(&batch).into_iter().map(|f| f.step).collect();
    assert_eq!(steps, ["lldp", "cdp"]);
}

// Verifies: G-17
/// A table whose every row has an unreadable index is cut off with no entry: it sends no complete
/// empty list, which would replace the device's earlier list with nothing.
#[test]
fn a_neighbour_table_with_only_rows_of_an_unreadable_index_is_a_failure_and_no_empty_list() {
    let mut objects = device();
    // An LLDP row lacks the time mark; a CDP row carries one arc too many.
    let lldp = |n: u32| oid(&LLDP_REM, &[n, 2, 1]);
    objects.insert(lldp(4), Value::Integer(7));
    objects.insert(lldp(5), text("AP-0042"));
    let cdp = |n: u32| oid(&CDP_CACHE, &[n, 4, 1, 1]);
    objects.insert(cdp(6), text("edge-3"));
    let batch = dispatch(&Agent::start(objects));
    assert_eq!(neighbours(&batch, "lldp"), [], "{batch:?}");
    assert_eq!(neighbours(&batch, "cdp"), [], "{batch:?}");
    let steps: Vec<String> = failures(&batch).into_iter().map(|f| f.step).collect();
    assert_eq!(steps, ["lldp", "cdp"]);
}

// Verifies: G-17
#[test]
fn an_lldp_neighbour_table_cut_off_leaves_the_local_port_and_address_tables_unasked() {
    let mut objects = device();
    with_local_ports(&mut objects);
    with_lldp_neighbours(&mut objects);
    let stalled = |oid: &[u32]| oid.starts_with(&LLDP_REM) && oid.len() > LLDP_REM.len() + 1;
    let agent = Agent::stalling(objects, stalled);
    let state = tempfile::tempdir().unwrap();
    let batch = agent
        .collector_with(&state, Rates::default(), |s| {
            s.repetitions = 1;
            s.timeout = Duration::from_millis(300);
            s.retries = 0;
        })
        .dispatch(&job(), &[support::community()]);
    assert_eq!(failures(&batch).len(), 1, "{batch:?}");
    let asked: Vec<Vec<u32>> = agent
        .seen()
        .into_iter()
        .map(|s| s.oid)
        .filter(|o| o.starts_with(&LLDP_LOC_PORT) || o.starts_with(&LLDP_REM_MAN_ADDR))
        .collect();
    assert_eq!(asked, Vec::<Vec<u32>>::new());
}

// Verifies: G-17
/// A pin: the neighbours read before a cut keep their local port by its number alone and no
/// management address, though the agent serves both, since the reading leaves the local port and
/// address tables unasked after a cut.
#[test]
fn the_neighbours_read_before_a_cut_keep_their_local_port_number_alone_and_no_address() {
    let mut objects = device();
    with_local_ports(&mut objects);
    with_lldp_neighbours(&mut objects);
    // The agent answers every column of the neighbours but the last, and that one up to its first
    // row: the system name of the neighbour at port 2.
    let last_answered = oid(&LLDP_REM, &[9, 0, 2, 3]);
    let stalled = move |asked: &[u32]| asked == last_answered.as_slice();
    let agent = Agent::stalling(objects, stalled);
    let state = tempfile::tempdir().unwrap();
    let batch = agent
        .collector_with(&state, Rates::default(), |s| {
            s.repetitions = 1;
            s.timeout = Duration::from_millis(300);
            s.retries = 0;
        })
        .dispatch(&job(), &[support::community()]);
    assert_eq!(
        neighbours(&batch, "lldp"),
        [
            (
                Neighbor {
                    management_addresses: vec![],
                    protocol: "lldp".into(),
                    local_port: port("", "", "", 2),
                    chassis_id: "AP-0042".into(),
                    port: port("00:00:5e:00:53:bb", "mac", "eth0", 0),
                    name: "ap-1".into(),
                },
                false
            ),
            (
                Neighbor {
                    management_addresses: vec![],
                    protocol: "lldp".into(),
                    local_port: port("", "", "", 49),
                    chassis_id: "00:00:5e:00:53:aa".into(),
                    port: port("ge0/1", "interface-name", "", 0),
                    name: String::new(),
                },
                false
            ),
        ]
    );
    let [failure] = failures(&batch).try_into().unwrap();
    assert_eq!(failure.step, "lldp");
    assert!(failure.reason.contains("timeout"), "{failure:?}");
    let asked: Vec<Vec<u32>> = agent
        .seen()
        .into_iter()
        .map(|s| s.oid)
        .filter(|o| o.starts_with(&LLDP_LOC_PORT) || o.starts_with(&LLDP_REM_MAN_ADDR))
        .collect();
    assert_eq!(asked, Vec::<Vec<u32>>::new());
}

// Verifies: G-8
#[test]
fn a_chassis_or_port_id_of_octets_that_are_no_text_is_hexadecimal() {
    let mut objects = device();
    // A local chassis ID and a chassis component of octets that are no UTF-8, which
    // `from_utf8_lossy` would make one string, and a local port ID likewise.
    let ids = [
        (7, octets(&[0xff, 0x01]), (7, octets(&[0xfe, 0x02]))),
        (1, octets(&[0xfe, 0x01]), (2, text("module 1"))),
    ];
    for (own, (subtype, chassis, port)) in (1..).zip(ids) {
        with_neighbour(&mut objects, [0, 2, own], (subtype, chassis), port);
    }
    let batch = dispatch(&Agent::start(objects));
    let ids: Vec<(String, String)> = complete(&batch, "lldp")
        .into_iter()
        .map(|n| (n.chassis_id, n.port.unwrap().id))
        .collect();
    let expected = [("ff01", "fe02"), ("fe01", "module 1")]
        .map(|(chassis, port)| (chassis.to_owned(), port.to_owned()));
    assert_eq!(ids, expected);
}

// Verifies: G-8
#[test]
fn a_cdp_device_id_and_port_of_octets_that_are_no_text_are_hexadecimal_and_stay_two() {
    let mut objects = device();
    // Two device IDs that differ in one octet that is no UTF-8, which `from_utf8_lossy` would
    // make one name, and a device port likewise.
    for (own, id, port) in [
        (1, [0xff, 0x01], [0xfd, 0x03]),
        (2, [0xfe, 0x01], [0xfc, 0x03]),
    ] {
        let column = |n: u32| oid(&CDP_CACHE, &[n, 3, own]);
        objects.insert(column(6), octets(&id));
        objects.insert(column(7), octets(&port));
    }
    let batch = dispatch(&Agent::start(objects));
    let ids: Vec<(String, String)> = complete(&batch, "cdp")
        .into_iter()
        .map(|n| (n.name, n.port.unwrap().id))
        .collect();
    let expected =
        [("ff01", "fd03"), ("fe01", "fc03")].map(|(name, port)| (name.to_owned(), port.to_owned()));
    assert_eq!(ids, expected);
}

// Verifies: G-8
#[test]
fn an_lldp_system_name_of_octets_that_are_no_text_is_hexadecimal() {
    let mut objects = device();
    for (own, name) in [(1, [0xff, 0x01]), (2, [0xfe, 0x01])] {
        let index = [0, 2, own];
        with_neighbour(
            &mut objects,
            index,
            (7, text("chassis")),
            (5, text("ge0/1")),
        );
        // `lldpRemSysName`.
        objects.insert(oid(&LLDP_REM, &oid(&[9], &index)), octets(&name));
    }
    let batch = dispatch(&Agent::start(objects));
    let names: Vec<String> = complete(&batch, "lldp")
        .into_iter()
        .map(|n| n.name)
        .collect();
    assert_eq!(names, ["ff01", "fe01"]);
}

/// Announces each address of `addresses`, family and octets, as a management address of the
/// LLDP neighbour of the index.
fn with_management_addresses(objects: &mut Objects, index: [u32; 3], addresses: &[(u32, &[u8])]) {
    for (family, address) in addresses {
        let length = u32::try_from(address.len()).unwrap();
        let rest: Vec<u32> = [*family, length]
            .into_iter()
            .chain(address.iter().map(|n| u32::from(*n)))
            .collect();
        // `lldpRemManAddrIfSubtype` ifIndex(2).
        objects.insert(
            oid(&LLDP_REM_MAN_ADDR, &oid(&oid(&[3], &index), &rest)),
            Value::Integer(2),
        );
    }
}

// Verifies: G-8
/// The unspecified address names no neighbour: two that each announce it would be joined by it.
#[test]
fn an_unspecified_lldp_management_address_is_left_out_and_the_others_stay() {
    let mut objects = device();
    let index = [0, 2, 1];
    with_neighbour(
        &mut objects,
        index,
        (7, text("AP-0042")),
        (PORT_NAME, text("eth0")),
    );
    with_management_addresses(
        &mut objects,
        index,
        &[(1, &[0, 0, 0, 0]), (2, &[0; 16]), (1, &[192, 0, 2, 5])],
    );
    let batch = dispatch(&Agent::start(objects));
    let addresses: Vec<Vec<String>> = complete(&batch, "lldp")
        .into_iter()
        .map(|n| n.management_addresses)
        .collect();
    assert_eq!(addresses, [vec!["192.0.2.5".to_owned()]]);
}

// Verifies: G-8
#[test]
fn a_cdp_neighbour_of_the_unspecified_address_arrives_with_no_management_address() {
    let mut objects = device();
    with_cdp_neighbour(&mut objects);
    // `cdpCacheAddress` of the neighbour at interface 3: `0.0.0.0`.
    objects.insert(oid(&CDP_CACHE, &[4, 3, 1]), octets(&[0, 0, 0, 0]));
    let batch = dispatch(&Agent::start(objects));
    assert_eq!(failures(&batch), []);
    assert_eq!(
        complete(&batch, "cdp"),
        [Neighbor {
            management_addresses: vec![],
            protocol: "cdp".into(),
            local_port: port("3", "interface-index", "", 0),
            chassis_id: String::new(),
            port: port("GigabitEthernet0/2", "interface-name", "", 0),
            name: "edge-2".into(),
        }]
    );
}

// Verifies: G-8
#[test]
fn a_cdp_neighbour_of_the_unspecified_ipv6_address_arrives_with_no_management_address() {
    let mut objects = device();
    with_cdp_neighbour(&mut objects);
    // `CiscoNetworkProtocol` ipv6(20), and `cdpCacheAddress` `::`.
    objects.insert(oid(&CDP_CACHE, &[3, 3, 1]), Value::Integer(20));
    objects.insert(oid(&CDP_CACHE, &[4, 3, 1]), octets(&[0; 16]));
    let batch = dispatch(&Agent::start(objects));
    let addresses: Vec<Vec<String>> = complete(&batch, "cdp")
        .into_iter()
        .map(|n| n.management_addresses)
        .collect();
    assert_eq!(addresses, [Vec::<String>::new()]);
}

// Verifies: G-8
/// Unlike a device's own addresses, a neighbour's loopback address stays: the devices of the
/// simulator live on `127.0.0.0/8` and announce their neighbours there.
#[test]
fn a_loopback_management_address_of_an_lldp_or_cdp_neighbour_stays() {
    let mut objects = device();
    let index = [0, 2, 1];
    with_neighbour(
        &mut objects,
        index,
        (7, text("AP-0042")),
        (PORT_NAME, text("eth0")),
    );
    with_management_addresses(&mut objects, index, &[(1, &[127, 0, 0, 2])]);
    with_cdp_neighbour(&mut objects);
    objects.insert(oid(&CDP_CACHE, &[4, 3, 1]), octets(&[127, 0, 0, 3]));
    let batch = dispatch(&Agent::start(objects));
    for (protocol, address) in [("lldp", "127.0.0.2"), ("cdp", "127.0.0.3")] {
        let addresses: Vec<Vec<String>> = complete(&batch, protocol)
            .into_iter()
            .map(|n| n.management_addresses)
            .collect();
        assert_eq!(addresses, [vec![address.to_owned()]], "{protocol}");
    }
}
