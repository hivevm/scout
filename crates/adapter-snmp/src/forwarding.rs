//! The forwarding table a bridge gives by Q-BRIDGE-MIB, or by BRIDGE-MIB where Q-BRIDGE-MIB gives
//! no row, each entry a `topology.forwarding/1` observation
//! (API-forwarding-and-resolution-entries), read beside the other tables of the bridge, of which
//! [`crate::vlans`] decodes the VLANs, [`crate::bridge_ports`] the bridge ports, and
//! [`crate::spanning_tree`] the spanning tree (API-bridge-and-resolution-entries).
//!
//! The table read to its end is a complete list. One read to its end with no rows, as of a device
//! that gives neither MIB, is one complete observation with an empty payload.

use std::collections::{BTreeMap, BTreeSet};

use core_model::kinds;
use core_model::schema::inventory::bridge_port::v1::BridgePort;
use core_model::schema::inventory::vlan::v1::Vlan;
use core_model::schema::topology::forwarding::v1::Forwarding;
use proto_snmp::Value;

use crate::mib::{bridge, q_bridge, stp};
use crate::read::{Query, Table, integer};
use crate::{bridge_ports, vlans};

/// The step of a query a failure names.
const STEP: &str = "forwarding";

impl Query<'_> {
    /// The tables of the bridge, and the lists sent from them: the forwarding table, the VLANs,
    /// the bridge ports, and the spanning tree (API-bridge-and-resolution-entries §9, §10, §22
    /// to §24, §27, §28).
    ///
    /// `dot1qVlanStaticName` and `dot1dStpPortState` are read on every device, and the port lists
    /// of `dot1qVlanStaticTable` only where its first column has a row. The map of the bridge
    /// ports, `dot1qVlanCurrentTable`, and `dot1qPortVlanTable` are read only where a table of the
    /// bridge has a row: the forwarding table, of either MIB, `dot1qVlanStaticTable`, or
    /// `dot1dStpPortTable`. The port
    /// lists of a VLAN table are read only where its columns before them were read to their end.
    pub(crate) fn bridge(&mut self) {
        let (table, vlan_aware) = self.forwarding_table();
        let names = self.table(&[q_bridge::VLAN_STATIC_NAME]);
        let states = self.table(&[stp::PORT_STATE]);
        let unread = || Table {
            rows: BTreeMap::new(),
            cut: None,
        };
        let bridge = [&table, &names, &states]
            .into_iter()
            .any(|table| !table.rows.is_empty());
        let (current, ports, pvids) = if !bridge {
            (unread(), unread(), unread())
        } else {
            (
                self.table(&[q_bridge::VLAN_FDB_ID, q_bridge::VLAN_STATUS]),
                self.table(&[bridge::BASE_PORT_IF_INDEX]),
                self.table(&[q_bridge::PVID]),
            )
        };
        let lists = |query: &Self, read: bool, columns: &[&[u32]]| {
            if read { query.table(columns) } else { unread() }
        };
        let current_lists = lists(
            self,
            !current.rows.is_empty() && current.cut.is_none(),
            &[
                q_bridge::VLAN_CURRENT_EGRESS_PORTS,
                q_bridge::VLAN_CURRENT_UNTAGGED_PORTS,
            ],
        );
        let configured_lists = lists(
            self,
            !names.rows.is_empty() && names.cut.is_none(),
            &[
                q_bridge::VLAN_STATIC_EGRESS_PORTS,
                q_bridge::VLAN_STATIC_UNTAGGED_PORTS,
            ],
        );
        // The map of the bridge ports serves the rows of the forwarding table, and the map of the
        // VLANs those of Q-BRIDGE-MIB. Where the table was cut off, its rows are still mapped, and
        // the list stays incomplete by the table's cut. A VLAN map cut off gives no filtering
        // database a VLAN: a row it lacks may map a second VLAN to the database.
        let mapped = !table.rows.is_empty();
        let by_vlans = mapped && vlan_aware;
        let databases = (by_vlans && current.cut.is_none()).then(|| vlans_of(&current.rows));
        let found = entries(&table, vlan_aware, databases.as_ref(), &ports);
        let mut cut = table.cut;
        if mapped {
            cut = cut.or(ports.cut.clone());
        }
        if by_vlans {
            cut = cut.or(current.cut.clone());
        }
        let empty = Some(Forwarding::default());
        self.close(kinds::FORWARDING, STEP, &found, empty, cut);
        // Each list a cut leaves incomplete sends a failure of its own step, a cut of the current
        // table that the forwarding list read too included (§6, §21).
        let vlans = vlans::vlans(
            &names.rows,
            names.cut.is_some(),
            &current.rows,
            current.cut.is_some(),
        );
        let vlan_cut = [&names, &current, &current_lists, &configured_lists]
            .into_iter()
            .find_map(|table| table.cut.clone());
        let found = bridge_ports::bridge_ports(&bridge_ports::Tables {
            map: &ports,
            current: &current_lists,
            configured: &configured_lists,
            pvids: &pvids,
            states: &states,
            vlans_cut: vlan_cut.is_some(),
        });
        let empty = Some(Vlan::default());
        let cut = names.cut.or(current.cut);
        self.close(kinds::VLAN, vlans::STEP, &vlans, empty, cut);
        let empty = Some(BridgePort::default());
        let cut = [&ports, &pvids, &states]
            .into_iter()
            .find_map(|table| table.cut.clone());
        self.close(
            kinds::BRIDGE_PORT,
            bridge_ports::STEP,
            &found,
            empty,
            vlan_cut.or(cut),
        );
        self.spanning_tree(&states, &ports);
    }

    /// The rows of `dot1qTpFdbTable`, each indexed by its filtering database and its MAC address,
    /// and that they are; or, where that table has no row, the rows of `dot1dTpFdbTable`, indexed
    /// by the MAC address alone. A cut of a table read is the cut of the rows.
    fn forwarding_table(&self) -> (Table, bool) {
        let vlan_aware = self.table(&[q_bridge::TP_FDB_PORT, q_bridge::TP_FDB_STATUS]);
        if vlan_aware.rows.is_empty() {
            let table = self.table(&[bridge::TP_FDB_PORT, bridge::TP_FDB_STATUS]);
            let cut = vlan_aware.cut.or(table.cut);
            return (Table { cut, ..table }, false);
        }
        (vlan_aware, true)
    }
}

/// The forwarding entries of the rows of the forwarding table, each with the VLAN of its
/// filtering database where the table is of Q-BRIDGE-MIB and `databases` maps it, and the
/// interface of its bridge port where the map `ports` gives one.
fn entries(
    table: &Table,
    vlan_aware: bool,
    databases: Option<&BTreeMap<u32, u32>>,
    ports: &Table,
) -> Vec<Forwarding> {
    table
        .rows
        .iter()
        .map(|(index, row)| {
            let (vlan, address) = if vlan_aware {
                index
                    .split_first()
                    .map_or((0, index.as_slice()), |(database, address)| {
                        let vlan = databases.and_then(|d| d.get(database).copied());
                        (vlan.unwrap_or(0), address)
                    })
            } else {
                (0, index.as_slice())
            };
            let bridge_port = number(row[0].as_ref());
            Forwarding {
                mac: mac_of_index(address),
                interface_index: ports
                    .rows
                    .get([bridge_port].as_slice())
                    .map_or(0, |row| number(row[0].as_ref())),
                bridge_port,
                vlan,
                status: bridge::status(row[1].as_ref().map_or(0, integer)).into(),
            }
        })
        .collect()
}

/// The VLAN of each filtering database that exactly one VLAN maps to, from the rows of
/// `dot1qVlanCurrentTable`. A row is indexed by a time mark and a VLAN; a VLAN counts once however
/// many time marks it stands under. A row whose filtering database is no number is skipped.
fn vlans_of(rows: &BTreeMap<Vec<u32>, Vec<Option<Value>>>) -> BTreeMap<u32, u32> {
    let mut by_database: BTreeMap<u32, BTreeSet<u32>> = BTreeMap::new();
    for (index, row) in rows {
        let [_, vlan] = index.as_slice() else {
            continue;
        };
        let Some(database) = row[0].as_ref().and_then(database) else {
            continue;
        };
        by_database.entry(database).or_default().insert(*vlan);
    }
    by_database
        .into_iter()
        .filter_map(|(database, vlans)| match (vlans.len(), vlans.first()) {
            (1, Some(vlan)) => Some((database, *vlan)),
            _ => None,
        })
        .collect()
}

/// The filtering database of `dot1qVlanFdbId`, an Unsigned32; none where the value is no number
/// or a negative INTEGER.
fn database(value: &Value) -> Option<u32> {
    match value {
        Value::Gauge32(n) | Value::Counter32(n) | Value::TimeTicks(n) => Some(*n),
        Value::Integer(n) => u32::try_from(*n).ok(),
        _ => None,
    }
}

/// A number of an Integer32 column, 0 where it is absent or negative.
fn number(value: Option<&Value>) -> u32 {
    value.map_or(0, |v| u32::try_from(integer(v)).unwrap_or(0))
}

/// The MAC address of an index of six arcs, each an octet, in the form of `kinds::identifier::MAC`;
/// empty where the index gives no MAC address of six bytes.
fn mac_of_index(index: &[u32]) -> String {
    let octets: Option<Vec<u8>> = index.iter().map(|n| u8::try_from(*n).ok()).collect();
    octets
        .map(|octets| crate::read::mac(&octets))
        .unwrap_or_default()
}
