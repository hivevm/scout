//! The bridge ports a bridge gives by BRIDGE-MIB and Q-BRIDGE-MIB, each an
//! `inventory.bridge-port/1` observation (API-bridge-and-resolution-entries §18, §21, §23, §24,
//! §27).
//!
//! A bridge port is one entry, however many of the map of the bridge ports, the port lists of the
//! VLAN tables, `dot1qPortVlanTable`, and `dot1dStpPortTable` name it. A VLAN's member ports come
//! from `dot1qVlanCurrentEgressPorts` and `dot1qVlanCurrentUntaggedPorts`, or, where the current
//! table gives no egress list for the VLAN, from `dot1qVlanStaticEgressPorts` and
//! `dot1qVlanStaticUntaggedPorts`. A port in the egress list and not in the untagged list is a
//! tagged member; one in both is an untagged member. A port in the untagged list alone is no
//! member. A VLAN whose current table gives an egress list and no untagged list has every member
//! tagged: the static untagged list does not stand beside a current egress list. A port's native
//! VLAN is its `dot1qPvid`, and its state its `dot1dStpPortState`, empty where the port table
//! does not list it.

use std::collections::{BTreeMap, BTreeSet};

use core_model::schema::inventory::bridge_port::v1::BridgePort;
use proto_snmp::Value;

use crate::mib::stp;
use crate::read::{self, Table, integer, octets, unsigned};

/// The step of a query a failure of the bridge ports names.
pub(crate) const STEP: &str = "bridge-ports";

/// The tables the bridge ports are read from.
pub(crate) struct Tables<'a> {
    /// `dot1qVlanStaticName`, indexed by a VLAN.
    pub(crate) names: &'a Table,
    /// `dot1qVlanFdbId` and `dot1qVlanStatus`, indexed by a time mark and a VLAN.
    pub(crate) statuses: &'a Table,
    /// `dot1dBasePortIfIndex`, indexed by the bridge port.
    pub(crate) map: &'a Table,
    /// The egress and untagged lists of `dot1qVlanCurrentTable`, indexed by a time mark and a VLAN.
    pub(crate) current: &'a Table,
    /// The egress and untagged lists of `dot1qVlanStaticTable`, indexed by a VLAN.
    pub(crate) configured: &'a Table,
    /// `dot1qPvid`, indexed by the bridge port.
    pub(crate) pvids: &'a Table,
    /// `dot1dStpPortState`, indexed by the bridge port.
    pub(crate) states: &'a Table,
}

/// The bridge ports of the tables, in the order of their numbers, and why their list is
/// incomplete, if it is.
///
/// - A VLAN table cut off gives no bridge port: a list it did not read may name any port.
/// - Where the map, the PVID table, or the port table of the spanning tree was cut off, a port is
///   sent only if its row of that table was read.
/// - The lists of a VLAN under several time marks are those of its last row that gives an egress
///   list. A row whose index is not of its table's form names nothing.
pub(crate) fn bridge_ports(tables: &Tables<'_>) -> (Vec<BridgePort>, Option<String>) {
    let vlans = [
        tables.names,
        tables.statuses,
        tables.current,
        tables.configured,
    ];
    let by_port = [tables.map, tables.pvids, tables.states];
    let cut = read::cut(vlans.into_iter().chain(by_port));
    if read::cut(vlans).is_some() {
        return (Vec::new(), cut);
    }
    let mut lists: BTreeMap<u32, (&Value, Option<&Value>)> = BTreeMap::new();
    for (index, row) in &tables.current.rows {
        let [_, vlan] = index.as_slice() else {
            continue;
        };
        if let Some(egress) = &row[0] {
            lists.insert(*vlan, (egress, row[1].as_ref()));
        }
    }
    for (index, row) in &tables.configured.rows {
        let [vlan] = index.as_slice() else { continue };
        if let Some(egress) = &row[0] {
            lists.entry(*vlan).or_insert((egress, row[1].as_ref()));
        }
    }
    let mut ports: BTreeMap<u32, BridgePort> = BTreeMap::new();
    for (vlan, (egress, untagged)) in lists {
        let untagged: BTreeSet<u32> = untagged.map(members).unwrap_or_default();
        for number in members(egress) {
            let port = entry(&mut ports, number);
            if untagged.contains(&number) {
                port.untagged.push(vlan);
            } else {
                port.tagged.push(vlan);
            }
        }
    }
    for (index, row) in &tables.map.rows {
        let [number] = index.as_slice() else { continue };
        entry(&mut ports, *number).interface_index = row[0]
            .as_ref()
            .map_or(0, |v| u32::try_from(integer(v)).unwrap_or(0));
    }
    for (index, row) in &tables.pvids.rows {
        let [number] = index.as_slice() else { continue };
        entry(&mut ports, *number).native_vlan = row[0].as_ref().map_or(0, unsigned);
    }
    for (index, row) in &tables.states.rows {
        let [number] = index.as_slice() else { continue };
        entry(&mut ports, *number).state = row[0]
            .as_ref()
            .map(|v| stp::port_state(integer(v)).to_owned())
            .unwrap_or_default();
    }
    let found = ports
        .into_values()
        .filter(|port| by_port.iter().all(|table| table.read(&[port.bridge_port])))
        .collect();
    (found, cut)
}

/// The bridge port of the number, a new one where the ports hold none yet.
fn entry(ports: &mut BTreeMap<u32, BridgePort>, number: u32) -> &mut BridgePort {
    ports.entry(number).or_insert_with(|| BridgePort {
        bridge_port: number,
        ..BridgePort::default()
    })
}

/// The bridge ports of a `PortList`, in ascending order: the most significant bit of the first
/// octet is bridge port 1.
fn members(list: &Value) -> BTreeSet<u32> {
    (1u32..)
        .zip(
            octets(list)
                .into_iter()
                .flat_map(|octet| (0..8).map(move |bit| octet & (0x80 >> bit) != 0)),
        )
        .filter_map(|(number, set)| set.then_some(number))
        .collect()
}
