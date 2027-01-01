//! A device that answers with an INTEGER out of its range: `02 05 01 00 00 00 00`, the value
//! 2^32, which no INTEGER of SNMP holds.
//!
//! async-snmp 0.18.1 cut such a value to a wrong one; the release 0.20.2, which proto-snmp builds
//! on, refuses the answer under its default decoding as under its strict one
//! (API-proto-snmp-on-the-release). The adapter then sends the list the request feeds incomplete,
//! with a failure of its step, and no value of that binding. The library ends such a request as a
//! timeout, not as an error, so the failure's reason is that of a timeout.
//!
//! The agent of async-snmp encodes no such value, so this responder does, as the padding test's
//! responder does, on the public interface of async-snmp. It answers SNMPv2c, since the range
//! check of async-snmp reads neither the decode configuration nor the security model. It encodes
//! the one value out of range as a placeholder OCTET STRING of five octets and swaps its seven
//! octets for those of the INTEGER, so no length around it moves.
//!
//! The objects are this project's own test data, in the layout of RFC 4188: the group `dot1dStp`
//! `1.3.6.1.2.1.17.2` with `dot1dStpRootCost` `{ dot1dStp 6 }`, `dot1dStpPortState`, column 3 of
//! `dot1dStpPortEntry` `1.3.6.1.2.1.17.2.15.1`, and `dot1dBasePortIfIndex` of
//! `dot1dBasePortEntry` `1.3.6.1.2.1.17.1.4.1`.

mod support;

use std::net::{SocketAddr, UdpSocket};
use std::time::Duration;

use async_snmp::message::CommunityMessage;
use async_snmp::{DecodeConfig, Oid, PduType, ResponsePdu, Value, VarBind, Version};
use collector::Rates;
use core_app::ScanDispatch;
use core_model::Batch;
use core_model::schema::inventory::bridge_port::v1::BridgePort;
use prost::Message;
use support::{Objects, failures, job, of_kind, oid, text};

const SYSTEM: [u32; 7] = [1, 3, 6, 1, 2, 1, 1];
/// `dot1dStp`: `{ dot1dBridge 2 }`, `dot1dBridge` being `{ mib-2 17 }`.
const STP: [u32; 8] = [1, 3, 6, 1, 2, 1, 17, 2];
/// `dot1dStpPortState`: `{ dot1dStpPortEntry 3 }`.
const PORT_STATE: [u32; 11] = [1, 3, 6, 1, 2, 1, 17, 2, 15, 1, 3];
/// `dot1dBasePortIfIndex`: `{ dot1dBasePortEntry 2 }`.
const BASE_PORT_IF_INDEX: [u32; 11] = [1, 3, 6, 1, 2, 1, 17, 1, 4, 1, 2];
/// `dot1dStpPortState` forwarding(5).
const FORWARDING: i32 = 5;

/// The placeholder the responder encodes in the place of the value out of range: an OCTET STRING
/// of five octets, `04 05` and its content.
const PLACEHOLDER: [u8; 5] = [0xde, 0xad, 0xbe, 0xef, 0x5c];
/// The INTEGER 2^32, of seven octets as the encoded placeholder is.
const OUT_OF_RANGE: [u8; 7] = [0x02, 0x05, 0x01, 0x00, 0x00, 0x00, 0x00];

/// A bridge with its system group, the group `dot1dStp`, and bridge ports 1 to 3, forwarding in
/// the port table and each mapped to the interface 100 more; `spoiled` carries the value out of
/// range instead of its own.
fn bridge(spoiled: &[u32]) -> Objects {
    let mut objects = Objects::new();
    objects.insert(oid(&SYSTEM, &[1, 0]), text("Test switch"));
    objects.insert(oid(&SYSTEM, &[5, 0]), text("sw-lab-6"));
    objects.insert(oid(&STP, &[2, 0]), Value::Integer(32_768));
    objects.insert(oid(&STP, &[6, 0]), Value::Integer(4));
    objects.insert(oid(&STP, &[7, 0]), Value::Integer(3));
    for port in 1..=3 {
        objects.insert(oid(&PORT_STATE, &[port]), Value::Integer(FORWARDING));
        let interface = 100 + i32::try_from(port).unwrap();
        objects.insert(oid(&BASE_PORT_IF_INDEX, &[port]), Value::Integer(interface));
    }
    let placeholder = Value::OctetString(PLACEHOLDER.to_vec().into());
    assert!(objects.insert(spoiled.to_vec(), placeholder).is_some());
    objects
}

/// The answer to one SNMPv2c request: a Get with the objects asked, a GetBulk with as many
/// objects after the one asked as it asks for, and the placeholder swapped for the INTEGER out
/// of range.
fn answer(objects: &Objects, datagram: &[u8]) -> Vec<u8> {
    let message = CommunityMessage::decode(datagram.to_vec().into(), DecodeConfig::default())
        .unwrap()
        .value;
    let request = message.pdu().standard().unwrap();
    let value = |arcs: &[u32]| objects.get(arcs).cloned();
    let bindings = match request.pdu_type() {
        PduType::GetRequest => request
            .varbinds()
            .iter()
            .map(|b| {
                let found = value(b.oid.arcs()).unwrap_or(Value::NoSuchObject);
                VarBind::new(b.oid.clone(), found)
            })
            .collect(),
        PduType::GetBulkRequest => {
            let (_, repetitions) = request.get_bulk_fields().unwrap();
            let asked = &request.varbinds()[0].oid;
            let mut after = objects
                .range::<[u32], _>((
                    std::ops::Bound::Excluded(asked.arcs()),
                    std::ops::Bound::Unbounded,
                ))
                .take(usize::try_from(repetitions).unwrap())
                .map(|(o, v)| VarBind::new(Oid::from_slice(o), v.clone()))
                .collect::<Vec<_>>();
            if after.is_empty() {
                after.push(VarBind::new(asked.clone(), Value::EndOfMibView));
            }
            after
        }
        other => panic!("{other:?}"),
    };
    let response = ResponsePdu::success(Version::V2c, request.request_id(), bindings).unwrap();
    let mut encoded = CommunityMessage::v2c(support::COMMUNITY, response)
        .unwrap()
        .encode()
        .unwrap()
        .to_vec();
    let mut placeholder = vec![0x04, 0x05];
    placeholder.extend(PLACEHOLDER);
    if let Some(at) = encoded.windows(7).position(|w| w == placeholder) {
        encoded[at..at + 7].copy_from_slice(&OUT_OF_RANGE);
    }
    encoded
}

fn start(objects: Objects) -> SocketAddr {
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    socket
        .set_read_timeout(Some(Duration::from_secs(20)))
        .unwrap();
    let address = socket.local_addr().unwrap();
    std::thread::spawn(move || {
        let mut buffer = vec![0; 65_535];
        while let Ok((length, peer)) = socket.recv_from(&mut buffer) {
            socket
                .send_to(&answer(&objects, &buffer[..length]), peer)
                .unwrap();
        }
    });
    address
}

/// What a job on the responder gives with the community of the tests, one row per GetBulk, with
/// no retry.
fn dispatch(objects: Objects) -> Batch {
    let address = start(objects);
    let state = tempfile::tempdir().unwrap();
    let mut settings = adapter_snmp::Settings::new(state.path().to_path_buf());
    settings.port = address.port();
    settings.timeout = Duration::from_millis(500);
    settings.retries = 0;
    settings.repetitions = 1;
    let snmp = adapter_snmp::Snmp::open(settings).unwrap();
    collector::Collector::new("test-collector", snmp, Rates::default())
        .dispatch(&job(), &[support::community()])
}

/// The bridge ports of the batch, each by its number with its state and whether it is complete.
fn states(batch: &Batch) -> Vec<(u32, String, bool)> {
    of_kind(batch, "inventory.bridge-port")
        .iter()
        .map(|o| {
            let port = BridgePort::decode(o.payload.as_slice()).unwrap();
            (port.bridge_port, port.state, o.complete)
        })
        .collect()
}

/// The reason of a request the library ended as a timeout, as the adapter words it.
const TIMEOUT: &str = "no answer within the timeout";

// Verifies: API-proto-snmp-on-the-release Q-3
#[test]
fn a_get_answered_with_an_integer_out_of_range_sends_its_list_incomplete_with_a_reason() {
    let batch = dispatch(bridge(&oid(&STP, &[6, 0])));
    // The Get of the group feeds the spanning tree: no entry, so no root cost of any value.
    assert_eq!(of_kind(&batch, "inventory.spanning-tree"), Vec::<&_>::new());
    let [failure] = failures(&batch).try_into().unwrap();
    assert_eq!(failure.step, "spanning-tree");
    assert!(failure.answered, "{failure:?}");
    assert_eq!(failure.reason, TIMEOUT);
    // The port table, read by GetBulk, is complete.
    let ports: Vec<_> = (1..=3)
        .map(|p| (p, "forwarding".to_owned(), true))
        .collect();
    assert_eq!(states(&batch), ports);
}

// Verifies: API-proto-snmp-on-the-release Q-3
#[test]
fn a_getbulk_answered_with_an_integer_out_of_range_sends_its_list_incomplete_with_a_reason() {
    let batch = dispatch(bridge(&oid(&PORT_STATE, &[2])));
    // Only the port whose row was read before the value out of range is sent: port 2 carries no
    // state of any value.
    assert_eq!(states(&batch), [(1, "forwarding".to_owned(), false)]);
    let [failure] = failures(&batch).try_into().unwrap();
    assert_eq!(failure.step, "bridge-ports");
    assert!(failure.answered, "{failure:?}");
    assert_eq!(failure.reason, TIMEOUT);
}
