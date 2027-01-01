//! The forwarding table a bridge gives by Q-BRIDGE-MIB, or by BRIDGE-MIB where Q-BRIDGE-MIB gives
//! no row, each entry a `topology.forwarding/1` observation, read beside the other tables of the
//! bridge in [`crate::bridge`] (API-bridge-and-resolution-entries).
//!
//! The table read to its end is a complete list. One read to its end with no rows, as of a device
//! that gives neither MIB, is one complete observation with an empty payload.

use std::collections::{BTreeMap, BTreeSet};

use core_model::schema::topology::forwarding::v1::Forwarding;
use proto_snmp::Value;

use crate::mib::{bridge, q_bridge};
use crate::read::{self, Query, Table, integer};

/// The step of a query a failure names.
pub(crate) const STEP: &str = "forwarding";

impl Query<'_> {
    /// The rows of `dot1qTpFdbTable`, each indexed by its filtering database and its MAC address,
    /// and that they are; or, where that table has no row, the rows of `dot1dTpFdbTable`, indexed
    /// by the MAC address alone. A cut of a table read is the cut of the rows.
    pub(crate) fn forwarding_table(&self) -> (Table, bool) {
        let vlan_aware = self.table(&[q_bridge::TP_FDB_PORT, q_bridge::TP_FDB_STATUS]);
        if vlan_aware.rows.is_empty() {
            let table = self.table(&[bridge::TP_FDB_PORT, bridge::TP_FDB_STATUS]);
            let cut = vlan_aware.cut.or(table.cut);
            return (Table { cut, ..table }, false);
        }
        (vlan_aware, true)
    }
}

/// The forwarding entries of the forwarding table, of Q-BRIDGE-MIB where `vlan_aware`, and why
/// their list is incomplete, if it is.
///
/// The map of the bridge ports, `ports`, serves the rows of the forwarding table, and the map of
/// the VLANs, `current`, those of Q-BRIDGE-MIB. Where the table was cut off, its rows are still
/// mapped, and the list stays incomplete by the table's cut. A VLAN map cut off gives no filtering
/// database a VLAN: a row it lacks may map a second VLAN to the database.
pub(crate) fn forwarding(
    table: &Table,
    vlan_aware: bool,
    current: &Table,
    ports: &Table,
) -> (Vec<Forwarding>, Option<String>) {
    let tables: &[&Table] = match (table.rows.is_empty(), vlan_aware) {
        (true, _) => &[table],
        (false, false) => &[table, ports],
        (false, true) => &[table, ports, current],
    };
    let databases = (vlan_aware && current.cut.is_none()).then(|| vlans_of(&current.rows));
    let found = entries(table, vlan_aware, databases.as_ref(), ports);
    (found, read::cut(tables.iter().copied()))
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
