//! The SNMP adapter at the scan dispatch port, against an agent in the test process: the walk of
//! the cuts of the tables of a bridge. For each column the reader reads for the forwarding
//! entries, the VLANs, the bridge ports, and the spanning tree, and for a cut after each of its
//! rows, the walk checks clause 21 of API-bridge-and-resolution-entries against what the reader
//! sends:
//!
//! - each list the cut leaves incomplete sends a `collect.failure/1` of its own step and only
//!   incomplete entries, and every other list is the list of the query without a cut;
//! - each entry of an incomplete list stands only on rows of the cut table that the agent
//!   answered;
//! - a cut of a VLAN table sends no bridge port.
//!
//! A later list that reads a bridge table joins the walk by a line of [`LISTS`], its step in the
//! lines of [`COLUMNS`], and an arm of [`rows`].
//!
//! The tables are this project's own test data, in the layout of RFC 4188 and RFC 4363: the entry
//! of each table below, with the number of each column the reader reads, and the group `dot1dStp`
//! `{ dot1dBridge 2 }`, `dot1dBridge` being `{ mib-2 17 }`.

mod support;

use core_model::Batch;
use core_model::schema::inventory::bridge_port::v1::BridgePort;
use core_model::schema::inventory::spanning_tree::v1::SpanningTree;
use core_model::schema::inventory::vlan::v1::Vlan;
use core_model::schema::topology::forwarding::v1::Forwarding;
use prost::Message;
use support::{Agent, Cut, Objects, dispatch, dispatch_cut, failures, of_kind, oid, text};

use async_snmp::Value;

const SYSTEM: &[u32] = &[1, 3, 6, 1, 2, 1, 1];
/// `dot1qTpFdbEntry` `{ dot1qTpFdbTable 1 }`, `dot1qTpFdbTable` being `{ dot1qTp 2 }`, `dot1qTp`
/// `{ qBridgeMIBObjects 2 }`, and `qBridgeMIBObjects` `{ dot1dBridge 7 1 }`: `dot1qTpFdbPort` 2
/// and `dot1qTpFdbStatus` 3, indexed by a filtering database and a MAC address.
const Q_FDB: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 7, 1, 2, 2, 1];
/// `dot1dTpFdbEntry` `{ dot1dTpFdbTable 1 }`, `dot1dTpFdbTable` being `{ dot1dTp 3 }`, and
/// `dot1dTp` `{ dot1dBridge 4 }`: `dot1dTpFdbPort` 2 and `dot1dTpFdbStatus` 3, indexed by a MAC
/// address.
const FDB: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 4, 3, 1];
/// `dot1qVlanStaticEntry` `{ dot1qVlanStaticTable 1 }`, `dot1qVlanStaticTable` being
/// `{ qBridgeMIBObjects 4 3 }`: `dot1qVlanStaticName` 1, `dot1qVlanStaticEgressPorts` 2, and
/// `dot1qVlanStaticUntaggedPorts` 4, indexed by a VLAN.
const STATIC: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 7, 1, 4, 3, 1];
/// `dot1qVlanCurrentEntry` `{ dot1qVlanCurrentTable 1 }`, `dot1qVlanCurrentTable` being
/// `{ qBridgeMIBObjects 4 2 }`: `dot1qVlanFdbId` 3, `dot1qVlanCurrentEgressPorts` 4,
/// `dot1qVlanCurrentUntaggedPorts` 5, and `dot1qVlanStatus` 6, indexed by a time mark and a VLAN.
const CURRENT: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 7, 1, 4, 2, 1];
/// `dot1dBasePortEntry` `{ dot1dBasePortTable 1 }`, `dot1dBasePortTable` being
/// `{ dot1dBridge 1 4 }`: `dot1dBasePortIfIndex` 2, indexed by a bridge port.
const BASE_PORT: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 1, 4, 1];
/// `dot1qPortVlanEntry` `{ dot1qPortVlanTable 1 }`, `dot1qPortVlanTable` being
/// `{ qBridgeMIBObjects 4 5 }`: `dot1qPvid` 1, indexed by a bridge port.
const PORT_VLAN: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 7, 1, 4, 5, 1];
/// `dot1dStpPortEntry` `{ dot1dStpPortTable 1 }`, `dot1dStpPortTable` being `{ dot1dStp 15 }`:
/// `dot1dStpPortState` 3, indexed by a bridge port.
const STP_PORT: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 2, 15, 1];
/// `dot1dStp`, with `dot1dStpPriority` 2, `dot1dStpDesignatedRoot` 5, `dot1dStpRootCost` 6,
/// `dot1dStpRootPort` 7, and `dot1dStpVersion` 16 of RSTP-MIB.
const STP: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 2];

/// `dot1qVlanStatus` permanent(2), `dot1qTpFdbStatus` and `dot1dTpFdbStatus` learned(3),
/// `dot1dStpPortState` forwarding(5), and `dot1dStpVersion` rstp(2).
const PERMANENT: i32 = 2;
const LEARNED: i32 = 3;
const PORT_FORWARDING: i32 = 5;
const RSTP: i32 = 2;

const FORWARDING: &str = "forwarding";
const VLANS: &str = "vlans";
const BRIDGE_PORTS: &str = "bridge-ports";
const SPANNING_TREE: &str = "spanning-tree";

/// The lists of the walk, each by its step and its kind.
const LISTS: [(&str, &str); 4] = [
    (FORWARDING, "topology.forwarding"),
    (VLANS, "inventory.vlan"),
    (BRIDGE_PORTS, "inventory.bridge-port"),
    (SPANNING_TREE, "inventory.spanning-tree"),
];

/// A column the reader reads, by its table's entry and its number, and the steps of the lists a
/// cut of it leaves incomplete on the bridge whose forwarding table is of Q-BRIDGE-MIB.
type Column = (&'static [u32], u32, &'static [&'static str]);

const COLUMNS: [Column; 14] = [
    (Q_FDB, 2, &[FORWARDING]),
    (Q_FDB, 3, &[FORWARDING]),
    (FDB, 2, &[FORWARDING]),
    (FDB, 3, &[FORWARDING]),
    // A cut of a VLAN table leaves the bridge ports incomplete, with none sent.
    (STATIC, 1, &[VLANS, BRIDGE_PORTS]),
    (STATIC, 2, &[BRIDGE_PORTS]),
    (STATIC, 4, &[BRIDGE_PORTS]),
    (CURRENT, 3, &[FORWARDING, VLANS, BRIDGE_PORTS]),
    (CURRENT, 6, &[FORWARDING, VLANS, BRIDGE_PORTS]),
    (CURRENT, 4, &[BRIDGE_PORTS]),
    (CURRENT, 5, &[BRIDGE_PORTS]),
    (BASE_PORT, 2, &[FORWARDING, BRIDGE_PORTS, SPANNING_TREE]),
    (PORT_VLAN, 1, &[BRIDGE_PORTS]),
    // The spanning tree reads the port table only for whether it has a row (§28): a cut after a
    // row leaves it complete, as the test of a port table cut off in `spanning_tree.rs` pins.
    (STP_PORT, 3, &[BRIDGE_PORTS]),
];

/// The steps of the lists a cut of the column leaves incomplete on the bridge; none where the
/// reader reads no row of it there. Each forwarding table has rows on its own bridge alone, and
/// the forwarding list reads the VLANs of its filtering databases only beside `dot1qTpFdbTable`
/// (API-bridge-and-resolution-entries §8, §10).
fn incomplete(q_bridge: bool, (table, _, steps): Column) -> Option<Vec<&'static str>> {
    match table {
        Q_FDB if !q_bridge => None,
        FDB if q_bridge => None,
        CURRENT if !q_bridge => Some(steps.iter().copied().filter(|s| *s != FORWARDING).collect()),
        _ => Some(steps.to_vec()),
    }
}

/// The tables of the VLANs: a cut of either sends no bridge port.
const VLAN_TABLES: [&[u32]; 2] = [STATIC, CURRENT];

/// How many queries of the walk run at once.
const AT_ONCE: usize = 8;

/// The bridge of the walk, in both VLAN tables: VLAN 10 with bridge ports 1 and 2 untagged, and
/// VLAN 20 with port 2 tagged, the trunk, each VLAN in a filtering database of its own, 1 and 2.
/// Ports 1 and 2 stand on the interfaces 101 and 102, each with the PVID 10 and forwarding; the
/// spanning tree's root port is 2. The forwarding table holds one learned entry per VLAN, at
/// port 1 and port 2, in `dot1qTpFdbTable` where `q_bridge` holds, else in `dot1dTpFdbTable`.
fn bridge(q_bridge: bool) -> Objects {
    let mut objects = Objects::new();
    objects.insert(oid(SYSTEM, &[1, 0]), text("Test bridge"));
    objects.insert(oid(SYSTEM, &[5, 0]), text("sw-lab-9"));
    let list = |octet: u8| Value::OctetString(vec![octet].into());
    for (n, name, egress, untagged) in [(1u32, "alpha", 0xc0, 0xc0), (2, "beta", 0x40, 0)] {
        let (vlan, number) = (10 * n, i32::try_from(n).unwrap());
        objects.insert(oid(STATIC, &[1, vlan]), text(name));
        objects.insert(oid(STATIC, &[2, vlan]), list(egress));
        objects.insert(oid(STATIC, &[4, vlan]), list(untagged));
        objects.insert(oid(CURRENT, &[3, 0, vlan]), Value::Gauge32(n));
        objects.insert(oid(CURRENT, &[4, 0, vlan]), list(egress));
        objects.insert(oid(CURRENT, &[5, 0, vlan]), list(untagged));
        objects.insert(oid(CURRENT, &[6, 0, vlan]), Value::Integer(PERMANENT));
        objects.insert(oid(BASE_PORT, &[2, n]), Value::Integer(100 + number));
        objects.insert(oid(PORT_VLAN, &[1, n]), Value::Gauge32(10));
        objects.insert(oid(STP_PORT, &[3, n]), Value::Integer(PORT_FORWARDING));
        // `00:00:5e:00:53:0n` of RFC 7042's documentation range.
        let mac = [0x00, 0x00, 0x5e, 0x00, 0x53, n];
        let (table, index) = if q_bridge {
            (Q_FDB, oid(&[n], &mac))
        } else {
            (FDB, mac.to_vec())
        };
        objects.insert(oid(table, &oid(&[2], &index)), Value::Integer(number));
        objects.insert(oid(table, &oid(&[3], &index)), Value::Integer(LEARNED));
    }
    let root = vec![0x10, 0x00, 0x00, 0x00, 0x5e, 0x00, 0x53, 0x01];
    objects.insert(oid(STP, &[2, 0]), Value::Integer(32_768));
    objects.insert(oid(STP, &[5, 0]), Value::OctetString(root.into()));
    objects.insert(oid(STP, &[6, 0]), Value::Integer(4));
    objects.insert(oid(STP, &[7, 0]), Value::Integer(2));
    objects.insert(oid(STP, &[16, 0]), Value::Integer(RSTP));
    objects
}

/// The observations of the list of the step, each payload with whether it is complete.
fn list(batch: &Batch, step: &str) -> Vec<(Vec<u8>, bool)> {
    let (_, kind) = LISTS.into_iter().find(|(s, _)| *s == step).unwrap();
    of_kind(batch, kind)
        .iter()
        .map(|o| (o.payload.clone(), o.complete))
        .collect()
}

/// The rows of the bridge that an entry of the list of the step stands on, found by its payload.
/// A forwarding entry stands on its rows of the forwarding table; the maps give it values.
fn rows(objects: &Objects, step: &str, payload: &[u8]) -> Vec<Vec<u32>> {
    let of = |table: &[u32], column: u32, index: &dyn Fn(&[u32]) -> bool| {
        let column = oid(table, &[column]);
        let under = |o: &&Vec<u32>| o.starts_with(&column) && index(&o[column.len()..]);
        objects.keys().filter(under).cloned().collect::<Vec<_>>()
    };
    let port = |number: u32| {
        let index = |i: &[u32]| *i == [number];
        [
            of(BASE_PORT, 2, &index),
            of(PORT_VLAN, 1, &index),
            of(STP_PORT, 3, &index),
        ]
        .concat()
    };
    match step {
        FORWARDING => {
            let mac: Vec<u32> = Forwarding::decode(payload)
                .unwrap()
                .mac
                .split(':')
                .map(|octet| u32::from_str_radix(octet, 16).unwrap())
                .collect();
            let index = |i: &[u32]| i.ends_with(&mac);
            [(Q_FDB, 2), (Q_FDB, 3), (FDB, 2), (FDB, 3)]
                .into_iter()
                .flat_map(|(table, column)| of(table, column, &index))
                .collect()
        }
        VLANS => {
            let vlan = Vlan::decode(payload).unwrap().vlan;
            let current = |i: &[u32]| matches!(i, [_, v] if *v == vlan);
            let index = |i: &[u32]| *i == [vlan];
            [
                of(STATIC, 1, &index),
                of(CURRENT, 3, &current),
                of(CURRENT, 6, &current),
            ]
            .concat()
        }
        BRIDGE_PORTS => port(BridgePort::decode(payload).unwrap().bridge_port),
        _ => {
            let root = SpanningTree::decode(payload).unwrap().root_port;
            of(BASE_PORT, 2, &|i| *i == [root])
        }
    }
}

/// One cut of the walk: the bridge, the table, the row after which the agent stays unanswered,
/// and the steps of the lists the cut leaves incomplete.
struct Case {
    q_bridge: bool,
    table: &'static [u32],
    row: Vec<u32>,
    incomplete: Vec<&'static str>,
}

/// Checks clause 21 on what a query gave under the cut of the case, against the bridge's objects
/// and the batch of its query without a cut.
fn check(case: &Case, cut: &Cut, objects: &Objects, whole: &Batch) {
    let at = format!("the cut after {:?}", case.row);
    let failures = failures(&cut.batch);
    assert!(failures.iter().all(|f| f.answered), "{failures:?} {at}");
    let mut steps: Vec<&str> = failures.iter().map(|f| f.step.as_str()).collect();
    steps.sort_unstable();
    let mut incomplete = case.incomplete.clone();
    incomplete.sort_unstable();
    assert_eq!(steps, incomplete, "{at}");
    for (step, _) in LISTS {
        let sent = list(&cut.batch, step);
        if !case.incomplete.contains(&step) {
            assert_eq!(sent, list(whole, step), "{step} {at}");
            continue;
        }
        for (payload, complete) in sent {
            assert!(!complete, "{step} {at}");
            for row in rows(objects, step, &payload) {
                if !row.starts_with(case.table) {
                    continue;
                }
                let column = &row[..=case.table.len()];
                // A forwarding entry whose status the cut did not reach is sent with the status
                // `other`: the backlog entry
                // a-table-cut-off-in-a-later-column-sends-its-unread-values-by-default.md holds it.
                if step == FORWARDING && column.ends_with(&[3]) {
                    continue;
                }
                let answered = cut
                    .answered
                    .iter()
                    .any(|(asked, answer)| *answer == row && asked.starts_with(column));
                assert!(answered, "{step} sent {row:?} unanswered, {at}");
            }
        }
    }
    if VLAN_TABLES.contains(&case.table) {
        assert_eq!(list(&cut.batch, BRIDGE_PORTS), [], "{at}");
    }
}

// Verifies: API-bridge-and-resolution-entries G-11
#[test]
fn a_cut_of_any_bridge_table_leaves_each_list_it_feeds_incomplete_and_every_other_complete() {
    let mut cases = Vec::new();
    for q_bridge in [true, false] {
        let objects = bridge(q_bridge);
        for (table, number, steps) in COLUMNS {
            let Some(incomplete) = incomplete(q_bridge, (table, number, steps)) else {
                continue;
            };
            let column = oid(table, &[number]);
            for row in objects.keys().filter(|o| o.starts_with(&column)) {
                let (row, incomplete) = (row.clone(), incomplete.clone());
                cases.push(Case {
                    q_bridge,
                    table,
                    row,
                    incomplete,
                });
            }
        }
    }
    let wholes = [bridge(true), bridge(false)].map(|objects| dispatch(&Agent::start(objects)));
    for whole in &wholes {
        assert_eq!(failures(whole), []);
        for (step, _) in LISTS {
            let sent = list(whole, step);
            assert!(!sent.is_empty() && sent.iter().all(|(_, c)| *c), "{step}");
        }
    }
    for chunk in cases.chunks(AT_ONCE) {
        let cuts: Vec<Cut> = std::thread::scope(|scope| {
            let queries: Vec<_> = chunk
                .iter()
                .map(|case| scope.spawn(|| dispatch_cut(bridge(case.q_bridge), case.row.clone())))
                .collect();
            queries.into_iter().map(|q| q.join().unwrap()).collect()
        });
        for (case, cut) in chunk.iter().zip(&cuts) {
            let whole = &wholes[usize::from(!case.q_bridge)];
            check(case, cut, &bridge(case.q_bridge), whole);
        }
    }
    // Two rows per column: 12 columns on each bridge.
    assert_eq!(cases.len(), 48);
}
