//! The SNMP adapter at the scan dispatch port, against an agent in the test process: the ports a
//! device attaches to aggregates, by IEEE8023-LAG-MIB or else by the stack table of IF-MIB, each an
//! `inventory.aggregate-port/1` observation.
//!
//! The tables are this project's own test data, in the layout of the MIBs:
//! `dot3adAggPortPartnerOperSystemID` and `dot3adAggPortAttachedAggID`, columns 9 and 13 of
//! `dot3adAggPortEntry` `1.2.840.10006.300.43.1.2.1.1` of IEEE8023-LAG-MIB, indexed by
//! `dot3adAggPortIndex`; `ifType`, column 3 of `ifEntry` `1.3.6.1.2.1.2.2.1` of RFC 2863, with
//! `ieee8023adLag(161)` of IANA's `IANAifType`; and `ifStackStatus`, column 3 of `ifStackEntry`
//! `1.3.6.1.2.1.31.1.2.1` of RFC 2863, indexed by `ifStackHigherLayer` and `ifStackLowerLayer`.
//! The partner systems are of the documentation range of RFC 7042.

mod support;

use std::time::Duration;

use async_snmp::Value;
use collector::Rates;
use core_app::ScanDispatch;
use core_model::schema::inventory::aggregate_port::v1::AggregatePort;
use core_model::{Batch, Identifier};
use prost::Message;
use support::{Agent, Objects, TARGET, dispatch, failures, job, of_kind, oid, text};

const SYSTEM: [u32; 7] = [1, 3, 6, 1, 2, 1, 1];
/// `dot3adAggPortEntry`: `{ dot3adAggPortTable 1 }`, `dot3adAggPortTable` being
/// `{ dot3adAggPort 1 }`, `dot3adAggPort` `{ lagMIBObjects 2 }`, `lagMIBObjects` `{ lagMIB 1 }`,
/// and `lagMIB` `1.2.840.10006.300.43`.
const AGG_PORT: [u32; 10] = [1, 2, 840, 10_006, 300, 43, 1, 2, 1, 1];
/// `dot3adAggPortAttachedAggID`: `{ dot3adAggPortEntry 13 }`.
const ATTACHED_AGG_ID: [u32; 11] = [1, 2, 840, 10_006, 300, 43, 1, 2, 1, 1, 13];
/// `ifType`: `{ ifEntry 3 }`, `ifEntry` being `{ ifTable 1 }`, and `ifTable` `{ interfaces 2 }`.
const IF_TYPE: [u32; 10] = [1, 3, 6, 1, 2, 1, 2, 2, 1, 3];
/// `ifStackEntry`: `{ ifStackTable 1 }`, `ifStackTable` being `{ ifMIBObjects 2 }`,
/// `ifMIBObjects` `{ ifMIB 1 }`, and `ifMIB` `{ mib-2 31 }`.
const STACK: [u32; 10] = [1, 3, 6, 1, 2, 1, 31, 1, 2, 1];

/// `ethernetCsmacd(6)` and `ieee8023adLag(161)` of `IANAifType`.
const ETHERNET: i32 = 6;
const LAG: i32 = 161;

/// The partner system of the criteria, `00:00:5e:00:53:01`.
const PARTNER: [u8; 6] = [0x00, 0x00, 0x5e, 0x00, 0x53, 0x01];

/// A device with its system group alone.
fn device() -> Objects {
    let mut objects = Objects::new();
    objects.insert(oid(&SYSTEM, &[1, 0]), text("Test switch"));
    objects.insert(oid(&SYSTEM, &[5, 0]), text("sw-lab-5"));
    objects
}

/// A row of `dot3adAggPortTable`: the port, its aggregate, and its partner system.
fn with_port(objects: &mut Objects, port: u32, aggregate: i32, partner: &[u8]) {
    objects.insert(oid(&AGG_PORT, &[13, port]), Value::Integer(aggregate));
    objects.insert(
        oid(&AGG_PORT, &[9, port]),
        Value::OctetString(partner.to_vec().into()),
    );
}

/// The interface of the index, of the type.
fn with_interface(objects: &mut Objects, index: u32, r#type: i32) {
    objects.insert(oid(&IF_TYPE, &[index]), Value::Integer(r#type));
}

/// A row of `ifStackTable`: the higher interface runs over the lower, active(1).
fn with_stack(objects: &mut Objects, higher: u32, lower: u32) {
    objects.insert(oid(&STACK, &[3, higher, lower]), Value::Integer(1));
}

/// The aggregate port observations of the batch, each decoded with whether it is complete.
fn aggregate_ports(batch: &Batch) -> Vec<(AggregatePort, bool)> {
    of_kind(batch, "inventory.aggregate-port")
        .iter()
        .map(|o| {
            (
                AggregatePort::decode(o.payload.as_slice()).unwrap(),
                o.complete,
            )
        })
        .collect()
}

fn port(interface_index: u32, aggregate_index: u32, partner_system: &str) -> AggregatePort {
    AggregatePort {
        interface_index,
        aggregate_index,
        partner_system: partner_system.into(),
    }
}

/// How many requests the agent saw for an object under the prefix.
fn requests_under(agent: &Agent, prefix: &[u32]) -> usize {
    agent
        .seen()
        .iter()
        .filter(|seen| seen.oid.starts_with(prefix))
        .count()
}

/// The device of the first criterion: interfaces 1 and 2 attached to the aggregate 100 with the
/// partner system `00:00:5e:00:53:01`, and interface 3 to the aggregate 0.
fn aggregated() -> Objects {
    let mut objects = device();
    with_port(&mut objects, 1, 100, &PARTNER);
    with_port(&mut objects, 2, 100, &PARTNER);
    with_port(&mut objects, 3, 0, &[0; 6]);
    objects
}

// Verifies: API-bridge-and-resolution-entries G-11
#[test]
fn an_aggregate_port_table_read_to_its_end_is_a_complete_list_of_one_observation_per_row() {
    let batch = dispatch(&Agent::start(aggregated()));
    assert_eq!(failures(&batch), []);
    let partner = "00:00:5e:00:53:01";
    assert_eq!(
        aggregate_ports(&batch),
        [
            (port(1, 100, partner), true),
            (port(2, 100, partner), true),
            (port(3, 0, ""), true),
        ]
    );
    // Each port stands under the subject of the query's other observations: the switch.
    let subject = vec![
        Identifier::of("address", TARGET),
        Identifier::of("engine-id", support::ENGINE_HEX),
    ];
    let reported = of_kind(&batch, "inventory.aggregate-port");
    assert!(
        reported.iter().all(|o| o.subject == subject),
        "{reported:?}"
    );
}

// Verifies: API-bridge-and-resolution-entries
#[test]
fn a_partner_system_of_five_bytes_or_of_six_zero_bytes_is_sent_empty() {
    let mut objects = device();
    with_port(&mut objects, 1, 100, &PARTNER[..5]);
    with_port(&mut objects, 2, 100, &[0; 6]);
    let batch = dispatch(&Agent::start(objects));
    assert_eq!(failures(&batch), []);
    assert_eq!(
        aggregate_ports(&batch),
        [(port(1, 100, ""), true), (port(2, 100, ""), true)]
    );
}

// Verifies: API-bridge-and-resolution-entries G-11
#[test]
fn without_an_aggregate_port_table_the_stack_table_gives_the_ports_of_an_aggregate_interface() {
    let mut objects = device();
    for index in [1, 2, 3] {
        with_interface(&mut objects, index, ETHERNET);
    }
    with_interface(&mut objects, 100, LAG);
    with_stack(&mut objects, 100, 1);
    with_stack(&mut objects, 100, 2);
    with_stack(&mut objects, 100, 0);
    // Rows under an interface of another type, and over the top of the stack, name no port.
    with_stack(&mut objects, 3, 0);
    with_stack(&mut objects, 0, 3);
    with_stack(&mut objects, 0, 100);
    let agent = Agent::start(objects);
    let batch = dispatch(&agent);
    assert_eq!(failures(&batch), []);
    assert_eq!(
        aggregate_ports(&batch),
        [(port(1, 100, ""), true), (port(2, 100, ""), true)]
    );
    assert_eq!(
        requests_under(&agent, &ATTACHED_AGG_ID),
        1,
        "{:?}",
        agent.seen()
    );
}

// Verifies: API-bridge-and-resolution-entries
#[test]
fn the_stack_table_is_read_only_where_an_aggregate_interface_is_listed_and_no_port_row() {
    // No aggregate port table and no interface of type 161.
    let mut objects = device();
    with_interface(&mut objects, 1, ETHERNET);
    with_stack(&mut objects, 0, 1);
    let agent = Agent::start(objects);
    let batch = dispatch(&agent);
    assert_eq!(failures(&batch), []);
    assert_eq!(requests_under(&agent, &STACK), 0, "{:?}", agent.seen());

    // An aggregate port table of one row, beside an interface of type 161 and its stack.
    let mut objects = device();
    with_port(&mut objects, 1, 100, &PARTNER);
    with_interface(&mut objects, 1, ETHERNET);
    with_interface(&mut objects, 100, LAG);
    with_stack(&mut objects, 100, 1);
    with_stack(&mut objects, 100, 2);
    let agent = Agent::start(objects);
    let batch = dispatch(&agent);
    assert_eq!(failures(&batch), []);
    assert_eq!(requests_under(&agent, &STACK), 0, "{:?}", agent.seen());
    assert_eq!(
        aggregate_ports(&batch),
        [(port(1, 100, "00:00:5e:00:53:01"), true)]
    );
}

// Verifies: API-bridge-and-resolution-entries
#[test]
fn a_device_without_either_table_sends_one_complete_observation_that_sets_nothing() {
    let agent = Agent::start(device());
    let batch = dispatch(&agent);
    assert_eq!(failures(&batch), []);
    let [listed] = of_kind(&batch, "inventory.aggregate-port")
        .try_into()
        .unwrap();
    assert!(listed.complete, "{listed:?}");
    assert!(listed.payload.is_empty(), "{listed:?}");
    assert_eq!(
        requests_under(&agent, &ATTACHED_AGG_ID),
        1,
        "{:?}",
        agent.seen()
    );
    assert_eq!(requests_under(&agent, &AGG_PORT), 1, "{:?}", agent.seen());
}

/// The batch of a query of an agent that stalls after each object the `stall` names, one row per
/// request.
fn dispatch_stalling(
    objects: Objects,
    stall: impl Fn(&[u32]) -> bool + Send + Sync + 'static,
) -> Batch {
    let agent = Agent::stalling(objects, stall);
    let state = tempfile::tempdir().unwrap();
    agent
        .collector_with(&state, Rates::default(), |s| {
            s.repetitions = 1;
            s.timeout = Duration::from_millis(300);
            s.retries = 0;
        })
        .dispatch(&job(), &[support::community()])
}

/// Whether the object is a row of the column: a GetNext after it reads past the column's first
/// row.
fn past_the_first_row_of(column: &[u32], oid: &[u32]) -> bool {
    oid.starts_with(column) && oid.len() > column.len()
}

// Verifies: API-bridge-and-resolution-entries
#[test]
fn an_aggregate_port_table_cut_off_is_incomplete_with_a_failure_that_says_the_target_answered() {
    let batch = dispatch_stalling(aggregated(), |oid| {
        past_the_first_row_of(&ATTACHED_AGG_ID, oid)
    });
    // The first row was read before the cut, but not its partner: no port is sent, so that none
    // replaces an earlier entry of the same interface that named its partner.
    assert_eq!(aggregate_ports(&batch), [], "{batch:?}");
    let [failure] = failures(&batch).try_into().unwrap();
    assert_eq!(failure.step, "aggregates");
    assert!(failure.answered, "{failure:?}");
    assert!(failure.reason.contains("timeout"), "{failure:?}");
}

/// `dot3adAggPortPartnerOperSystemID`: `{ dot3adAggPortEntry 9 }`.
const PARTNER_OPER_SYSTEM_ID: [u32; 11] = [1, 2, 840, 10_006, 300, 43, 1, 2, 1, 1, 9];

// Verifies: API-bridge-and-resolution-entries
#[test]
fn a_port_whose_partner_the_cut_partner_column_did_not_reach_is_not_sent() {
    let batch = dispatch_stalling(aggregated(), |oid| {
        past_the_first_row_of(&PARTNER_OPER_SYSTEM_ID, oid)
    });
    let listed = aggregate_ports(&batch);
    assert_eq!(
        listed,
        [(port(1, 100, "00:00:5e:00:53:01"), false)],
        "{batch:?}"
    );
    let [failure] = failures(&batch).try_into().unwrap();
    assert_eq!(failure.step, "aggregates");
    assert!(failure.answered, "{failure:?}");
}

// Verifies: API-bridge-and-resolution-entries
#[test]
fn a_stack_table_cut_off_is_incomplete_with_a_failure_of_the_aggregates() {
    let mut objects = device();
    with_interface(&mut objects, 100, LAG);
    with_stack(&mut objects, 100, 1);
    with_stack(&mut objects, 100, 2);
    let status = oid(&STACK, &[3]);
    let batch = dispatch_stalling(objects, move |oid| past_the_first_row_of(&status, oid));
    assert_eq!(
        aggregate_ports(&batch),
        [(port(1, 100, ""), false)],
        "{batch:?}"
    );
    let [failure] = failures(&batch).try_into().unwrap();
    assert_eq!(failure.step, "aggregates");
    assert!(failure.answered, "{failure:?}");
}

// Verifies: API-bridge-and-resolution-entries
#[test]
fn a_port_stacked_under_two_aggregates_stands_under_the_later() {
    let mut objects = device();
    with_interface(&mut objects, 100, LAG);
    with_interface(&mut objects, 101, LAG);
    with_stack(&mut objects, 100, 1);
    with_stack(&mut objects, 100, 2);
    with_stack(&mut objects, 101, 1);
    let batch = dispatch(&Agent::start(objects));
    assert_eq!(failures(&batch), []);
    assert_eq!(
        aggregate_ports(&batch),
        [(port(1, 101, ""), true), (port(2, 100, ""), true)]
    );
}

/// The steps of the failures of the batch, in their order.
fn failed_steps(batch: &Batch) -> Vec<String> {
    failures(batch).into_iter().map(|f| f.step).collect()
}

// Verifies: API-bridge-and-resolution-entries
#[test]
fn an_interface_table_cut_off_makes_the_list_of_the_stack_table_incomplete() {
    // No aggregate port table; the interface table is cut off after interface 1, before the
    // aggregate 100: no stack table is read, and the empty list is not complete.
    let mut objects = device();
    with_interface(&mut objects, 1, ETHERNET);
    with_interface(&mut objects, 100, LAG);
    with_stack(&mut objects, 100, 1);
    with_stack(&mut objects, 100, 2);
    let batch = dispatch_stalling(objects, |oid| past_the_first_row_of(&IF_TYPE, oid));
    assert_eq!(aggregate_ports(&batch), [], "{batch:?}");
    // The failure of the interface table names the cut: the list has no failure of its own.
    assert_eq!(failed_steps(&batch), ["interfaces"]);

    // The cut falls after the aggregate 100 and before the aggregate 200: the stack table is read,
    // its rows under 100 are sent, and the list is not complete.
    let mut objects = device();
    with_interface(&mut objects, 100, LAG);
    with_interface(&mut objects, 200, LAG);
    with_stack(&mut objects, 100, 1);
    with_stack(&mut objects, 200, 2);
    let lag = oid(&IF_TYPE, &[100]);
    let batch = dispatch_stalling(objects, move |seen| seen == lag);
    assert_eq!(
        aggregate_ports(&batch),
        [(port(1, 100, ""), false)],
        "{batch:?}"
    );
    assert_eq!(failed_steps(&batch), ["interfaces"]);
}
