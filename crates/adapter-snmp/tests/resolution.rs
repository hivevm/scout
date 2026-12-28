//! The SNMP adapter at the scan dispatch port, against an agent in the test process: the entries of
//! the resolution table a device gives by IP-MIB, each a `net.resolution/1` observation.
//!
//! The tables are this project's own test data, in the layout of IP-MIB (RFC 4293):
//!
//! - `ipNetToPhysicalPhysAddress` (4) and `ipNetToPhysicalType` (6) of `ipNetToPhysicalEntry`
//!   `1.3.6.1.2.1.4.35.1`, indexed by `ipNetToPhysicalIfIndex`, `ipNetToPhysicalNetAddressType`,
//!   and `ipNetToPhysicalNetAddress`, an `InetAddress` of RFC 4001 given by its length and its
//!   octets;
//! - the deprecated `ipNetToMediaPhysAddress` (2) and `ipNetToMediaType` (4) of
//!   `ipNetToMediaEntry` `1.3.6.1.2.1.4.22.1`, indexed by `ipNetToMediaIfIndex` and the four octets
//!   of `ipNetToMediaNetAddress`.
//!
//! The addresses are those of RFC 5737 and RFC 3849 for documentation, the MAC addresses those of
//! RFC 7042.

mod support;

use std::time::Duration;

use async_snmp::Value;
use collector::Rates;
use core_app::ScanDispatch;
use core_model::schema::net::resolution::v1::Resolution;
use core_model::{Batch, Identifier};
use prost::Message;
use support::{Agent, Objects, TARGET, dispatch, failures, job, of_kind, oid, text};

const SYSTEM: [u32; 7] = [1, 3, 6, 1, 2, 1, 1];
/// `ipNetToPhysicalEntry` of RFC 4293: `{ ipNetToPhysicalTable 1 }`, `ipNetToPhysicalTable` being
/// `{ ip 35 }`, and `ip` `{ mib-2 4 }`.
const PHYSICAL: [u32; 9] = [1, 3, 6, 1, 2, 1, 4, 35, 1];
/// `ipNetToMediaEntry` of RFC 4293: `{ ipNetToMediaTable 1 }`, `ipNetToMediaTable` being
/// `{ ip 22 }`.
const MEDIA: [u32; 9] = [1, 3, 6, 1, 2, 1, 4, 22, 1];

/// The forwarding tables and the maps of RFC 4188 and RFC 4363: `dot1dTpFdbEntry`,
/// `dot1qTpFdbEntry`, `dot1dBasePortEntry`, and `dot1qVlanCurrentEntry`.
const FDB: [u32; 10] = [1, 3, 6, 1, 2, 1, 17, 4, 3, 1];
const Q_FDB: [u32; 12] = [1, 3, 6, 1, 2, 1, 17, 7, 1, 2, 2, 1];
const BASE_PORT: [u32; 10] = [1, 3, 6, 1, 2, 1, 17, 1, 4, 1];
const VLAN_CURRENT: [u32; 12] = [1, 3, 6, 1, 2, 1, 17, 7, 1, 4, 2, 1];

/// `InetAddressType` of RFC 4001.
const IPV4: u32 = 1;
const IPV6: u32 = 2;
const IPV6Z: u32 = 4;
const DNS: u32 = 16;

/// `dynamic(3)` of `ipNetToPhysicalType` and of `ipNetToMediaType`.
const DYNAMIC: i32 = 3;

/// The MAC address `00:00:5e:00:53:<last>` of RFC 7042's documentation range.
fn mac(last: u8) -> Vec<u8> {
    vec![0x00, 0x00, 0x5e, 0x00, 0x53, last]
}

/// A device with its system group alone.
fn device() -> Objects {
    let mut objects = Objects::new();
    objects.insert(oid(&SYSTEM, &[1, 0]), text("Test router"));
    objects.insert(oid(&SYSTEM, &[5, 0]), text("rt-lab-1"));
    objects
}

/// One entry of `ipNetToPhysicalTable` at the interface, of the address type and octets, resolved
/// to the physical address, of the type.
fn with_physical(
    objects: &mut Objects,
    interface: u32,
    address_type: u32,
    address: &[u8],
    physical: &[u8],
    kind: i32,
) {
    let length = u32::try_from(address.len()).unwrap();
    let mut index = vec![interface, address_type, length];
    index.extend(address.iter().map(|b| u32::from(*b)));
    with_physical_index(objects, &index, physical, kind);
}

/// One entry of `ipNetToPhysicalTable` at the index as it stands, resolved to the physical
/// address, of the type.
fn with_physical_index(objects: &mut Objects, index: &[u32], physical: &[u8], kind: i32) {
    objects.insert(
        oid(&PHYSICAL, &oid(&[4], index)),
        Value::OctetString(physical.to_vec().into()),
    );
    objects.insert(oid(&PHYSICAL, &oid(&[6], index)), Value::Integer(kind));
}

/// One entry of `ipNetToMediaTable` at the interface, of the IPv4 address, resolved to the
/// physical address, of the type.
fn with_media(objects: &mut Objects, interface: u32, address: [u8; 4], physical: &[u8], kind: i32) {
    let mut index = vec![interface];
    index.extend(address.map(u32::from));
    objects.insert(
        oid(&MEDIA, &oid(&[2], &index)),
        Value::OctetString(physical.to_vec().into()),
    );
    objects.insert(oid(&MEDIA, &oid(&[4], &index)), Value::Integer(kind));
}

/// The resolution observations of the batch, each decoded with whether it is complete.
fn entries(batch: &Batch) -> Vec<(Resolution, bool)> {
    of_kind(batch, "net.resolution")
        .iter()
        .map(|o| {
            (
                Resolution::decode(o.payload.as_slice()).unwrap(),
                o.complete,
            )
        })
        .collect()
}

fn resolved(address: &str, mac: &str, interface_index: u32, kind: &str) -> Resolution {
    Resolution {
        address: address.into(),
        mac: mac.into(),
        interface_index,
        r#type: kind.into(),
    }
}

fn dynamic(address: &str, mac: &str, interface_index: u32) -> Resolution {
    resolved(address, mac, interface_index, "dynamic")
}

/// The IPv6 address `2001:db8::<last>` of RFC 3849, as its sixteen octets.
fn documentation_v6(last: u8) -> [u8; 16] {
    let mut octets = [0; 16];
    octets[..4].copy_from_slice(&[0x20, 0x01, 0x0d, 0xb8]);
    octets[15] = last;
    octets
}

/// How many requests the agent saw for an object under the prefix.
fn requests_under(agent: &Agent, prefix: &[u32]) -> usize {
    agent
        .seen()
        .iter()
        .filter(|seen| seen.oid.starts_with(prefix))
        .count()
}

// Verifies: API-forwarding-and-resolution-entries G-10
#[test]
fn a_resolution_table_read_to_its_end_is_a_complete_list_of_ipv4_and_ipv6_entries() {
    let mut objects = device();
    with_physical(&mut objects, 2, IPV4, &[192, 0, 2, 30], &mac(0x30), DYNAMIC);
    with_physical(
        &mut objects,
        2,
        IPV6,
        &documentation_v6(0x30),
        &mac(0x30),
        DYNAMIC,
    );
    let agent = Agent::start(objects);
    let batch = dispatch(&agent);
    assert_eq!(failures(&batch), []);
    assert_eq!(
        entries(&batch),
        [
            (dynamic("192.0.2.30", "00:00:5e:00:53:30", 2), true),
            (dynamic("2001:db8::30", "00:00:5e:00:53:30", 2), true),
        ]
    );
    // Each entry stands under the subject of the query's other observations: the device.
    let subject = vec![
        Identifier::of("address", TARGET),
        Identifier::of("engine-id", support::ENGINE_HEX),
    ];
    let reported = of_kind(&batch, "net.resolution");
    assert!(
        reported.iter().all(|o| o.subject == subject),
        "{reported:?}"
    );
    // With an IPv4 row in the physical table, the media table is not read.
    assert_eq!(requests_under(&agent, &MEDIA), 0, "{:?}", agent.seen());
}

// Verifies: API-forwarding-and-resolution-entries G-10
#[test]
fn the_media_table_is_read_where_the_physical_table_has_no_row() {
    let mut objects = device();
    with_media(&mut objects, 3, [192, 0, 2, 31], &mac(0x31), DYNAMIC);
    let batch = dispatch(&Agent::start(objects));
    assert_eq!(failures(&batch), []);
    assert_eq!(
        entries(&batch),
        [(dynamic("192.0.2.31", "00:00:5e:00:53:31", 3), true)]
    );
}

// Verifies: API-forwarding-and-resolution-entries G-10
#[test]
fn the_media_table_is_read_where_the_physical_table_has_no_ipv4_row() {
    let mut objects = device();
    with_physical(
        &mut objects,
        2,
        IPV6,
        &documentation_v6(0x31),
        &mac(0x31),
        DYNAMIC,
    );
    with_media(&mut objects, 2, [192, 0, 2, 31], &mac(0x31), DYNAMIC);
    let batch = dispatch(&Agent::start(objects));
    assert_eq!(failures(&batch), []);
    assert_eq!(
        entries(&batch),
        [
            (dynamic("2001:db8::31", "00:00:5e:00:53:31", 2), true),
            (dynamic("192.0.2.31", "00:00:5e:00:53:31", 2), true),
        ]
    );
}

// Verifies: API-forwarding-and-resolution-entries G-10
#[test]
fn an_empty_resolution_table_is_one_complete_observation_that_sets_nothing() {
    let batch = dispatch(&Agent::start(device()));
    assert_eq!(failures(&batch), []);
    let [listed] = of_kind(&batch, "net.resolution").try_into().unwrap();
    assert!(listed.complete, "{listed:?}");
    assert!(listed.payload.is_empty(), "{listed:?}");
}

// Verifies: API-forwarding-and-resolution-entries G-10
#[test]
fn a_resolution_table_cut_off_is_incomplete_with_a_failure_that_says_the_target_answered() {
    let mut objects = device();
    with_physical(&mut objects, 2, IPV4, &[192, 0, 2, 30], &mac(0x30), DYNAMIC);
    with_physical(&mut objects, 2, IPV4, &[192, 0, 2, 32], &mac(0x32), DYNAMIC);
    // The GetNext after the first row of each column of the physical table stays unanswered.
    let stalled = |oid: &[u32]| oid.starts_with(&PHYSICAL) && oid.len() > PHYSICAL.len() + 1;
    let agent = Agent::stalling(objects, stalled);
    let state = tempfile::tempdir().unwrap();
    let batch = agent
        .collector_with(&state, Rates::default(), |s| {
            s.repetitions = 1;
            s.timeout = Duration::from_millis(300);
            s.retries = 0;
        })
        .dispatch(&job(), &[support::community()]);
    let listed = entries(&batch);
    assert!(!listed.is_empty(), "{batch:?}");
    assert!(listed.iter().all(|(_, complete)| !complete), "{listed:?}");
    let [failure] = failures(&batch).try_into().unwrap();
    assert_eq!(failure.step, "resolution");
    assert!(failure.answered, "{failure:?}");
    assert!(failure.reason.contains("timeout"), "{failure:?}");
}

// Verifies: API-forwarding-and-resolution-entries G-10
#[test]
fn the_media_table_is_read_after_a_physical_table_cut_off_and_the_list_stays_incomplete() {
    let mut objects = device();
    // The IPv6 row stands before the IPv4 row: its interface comes first in the index.
    with_physical(
        &mut objects,
        1,
        IPV6,
        &documentation_v6(0x30),
        &mac(0x30),
        DYNAMIC,
    );
    with_physical(&mut objects, 2, IPV4, &[192, 0, 2, 30], &mac(0x30), DYNAMIC);
    with_media(&mut objects, 2, [192, 0, 2, 31], &mac(0x31), DYNAMIC);
    // The GetNext after the first row of each column of the physical table stays unanswered.
    let stalled = |oid: &[u32]| oid.starts_with(&PHYSICAL) && oid.len() > PHYSICAL.len() + 1;
    let agent = Agent::stalling(objects, stalled);
    let state = tempfile::tempdir().unwrap();
    let batch = agent
        .collector_with(&state, Rates::default(), |s| {
            s.repetitions = 1;
            s.timeout = Duration::from_millis(300);
            s.retries = 0;
        })
        .dispatch(&job(), &[support::community()]);
    // The row before the cut stands with what its columns gave, the media table's in full.
    let listed: Vec<(String, bool)> = entries(&batch)
        .into_iter()
        .map(|(entry, complete)| (entry.address, complete))
        .collect();
    assert_eq!(
        listed,
        [("2001:db8::30".into(), false), ("192.0.2.31".into(), false)]
    );
    let [failure] = failures(&batch).try_into().unwrap();
    assert_eq!(failure.step, "resolution");
}

// Verifies: API-forwarding-and-resolution-entries G-10
#[test]
fn a_row_of_a_malformed_index_is_sent_with_its_address_empty_and_one_of_two_arcs_is_skipped() {
    let mut objects = device();
    // No length arc: the index reads as the length 192 and three octets.
    with_physical_index(&mut objects, &[2, 1, 192, 0, 2, 30], &mac(0x37), DYNAMIC);
    // An arc that is no octet.
    with_physical_index(
        &mut objects,
        &[2, 1, 4, 192, 0, 2, 300],
        &mac(0x38),
        DYNAMIC,
    );
    // A length arc of 5 before four octets: the arcs are not as many as the length says.
    with_physical_index(&mut objects, &[2, 1, 5, 192, 0, 2, 31], &mac(0x3a), DYNAMIC);
    // An index of two arcs holds no address and no length: the reader skips its row.
    with_physical_index(&mut objects, &[3, 1], &mac(0x39), DYNAMIC);
    let batch = dispatch(&Agent::start(objects));
    assert_eq!(failures(&batch), []);
    assert_eq!(
        entries(&batch),
        // In the order of the index: the arc 4 of the second stands before the 192 of the first.
        [
            (dynamic("", "00:00:5e:00:53:38", 2), true),
            (dynamic("", "00:00:5e:00:53:3a", 2), true),
            (dynamic("", "00:00:5e:00:53:37", 2), true),
        ]
    );
}

// Verifies: API-forwarding-and-resolution-entries G-10
#[test]
fn a_row_of_the_type_ipv4_without_four_octets_is_no_ipv4_row_and_the_media_table_is_read() {
    let mut objects = device();
    with_physical(&mut objects, 2, IPV4, &[192, 0, 2], &mac(0x36), DYNAMIC);
    with_media(&mut objects, 2, [192, 0, 2, 31], &mac(0x31), DYNAMIC);
    let batch = dispatch(&Agent::start(objects));
    assert_eq!(failures(&batch), []);
    assert_eq!(
        entries(&batch),
        [
            (dynamic("", "00:00:5e:00:53:36", 2), true),
            (dynamic("192.0.2.31", "00:00:5e:00:53:31", 2), true),
        ]
    );
}

// Verifies: API-forwarding-and-resolution-entries G-10
#[test]
fn a_device_without_a_table_costs_eight_requests_and_reads_no_map() {
    let agent = Agent::start(device());
    let batch = dispatch(&agent);
    assert_eq!(failures(&batch), []);
    let tables: usize = [&FDB[..], &Q_FDB, &PHYSICAL, &MEDIA]
        .iter()
        .map(|prefix| requests_under(&agent, prefix))
        .sum();
    assert_eq!(tables, 8, "{:?}", agent.seen());
    let maps = requests_under(&agent, &BASE_PORT) + requests_under(&agent, &VLAN_CURRENT);
    assert_eq!(maps, 0, "{:?}", agent.seen());
}

// Verifies: API-forwarding-and-resolution-entries G-10
#[test]
fn each_type_is_sent_by_its_name() {
    // other(1), invalid(2), dynamic(3), static(4), local(5), and a value the MIB does not name.
    let types = [1, 2, 3, 4, 5, 9];
    let names = ["other", "invalid", "dynamic", "static", "local", "other"];
    let mut physical = device();
    for (last, kind) in (40u8..).zip(types) {
        with_physical(&mut physical, 1, IPV4, &[192, 0, 2, last], &mac(last), kind);
    }
    // The media table names no local(5), and a 5 there goes out as `local` all the same.
    let mut media = device();
    for (last, kind) in (40u8..).zip(types) {
        with_media(&mut media, 1, [192, 0, 2, last], &mac(last), kind);
    }
    for objects in [physical, media] {
        let batch = dispatch(&Agent::start(objects));
        assert_eq!(failures(&batch), []);
        let sent: Vec<String> = entries(&batch)
            .into_iter()
            .map(|(entry, _)| entry.r#type)
            .collect();
        assert_eq!(sent, names);
    }
}

// Verifies: API-forwarding-and-resolution-entries G-10
#[test]
fn a_mac_address_of_another_length_is_sent_empty() {
    let mut physical = device();
    with_physical(
        &mut physical,
        1,
        IPV4,
        &[192, 0, 2, 33],
        &[0x00, 0x00, 0x5e, 0x00, 0x53],
        DYNAMIC,
    );
    let mut media = device();
    with_media(
        &mut media,
        1,
        [192, 0, 2, 33],
        &[0x00, 0x00, 0x5e, 0x00, 0x53],
        DYNAMIC,
    );
    for objects in [physical, media] {
        let batch = dispatch(&Agent::start(objects));
        assert_eq!(failures(&batch), []);
        assert_eq!(entries(&batch), [(dynamic("192.0.2.33", "", 1), true)]);
    }
}

// Verifies: API-forwarding-and-resolution-entries G-10
#[test]
fn an_address_of_another_type_is_sent_empty_and_a_zone_is_dropped() {
    let mut objects = device();
    with_physical(&mut objects, 1, DNS, b"host.example", &mac(0x34), DYNAMIC);
    // `fe80::30` with the zone index 1, in network byte order.
    let mut zoned = vec![0xfe, 0x80];
    zoned.extend([0; 13]);
    zoned.push(0x30);
    zoned.extend([0, 0, 0, 1]);
    with_physical(&mut objects, 2, IPV6Z, &zoned, &mac(0x35), DYNAMIC);
    // An IPv4 address that is not four octets long is no IPv4 address.
    with_physical(&mut objects, 3, IPV4, &[192, 0, 2], &mac(0x36), DYNAMIC);
    let batch = dispatch(&Agent::start(objects));
    assert_eq!(failures(&batch), []);
    let sent: Vec<Resolution> = entries(&batch).into_iter().map(|(e, _)| e).collect();
    assert_eq!(
        sent,
        [
            dynamic("", "00:00:5e:00:53:34", 1),
            dynamic("fe80::30", "00:00:5e:00:53:35", 2),
            dynamic("", "00:00:5e:00:53:36", 3),
        ]
    );
}
