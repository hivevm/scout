//! The forwarding table a bridge gives by Q-BRIDGE-MIB, or by BRIDGE-MIB where Q-BRIDGE-MIB gives
//! no row, each entry a `topology.forwarding/1` observation
//! (API-forwarding-and-resolution-entries).
//!
//! The table read to its end is a complete list. One read to its end with no rows, as of a device
//! that gives neither MIB, is one complete observation with an empty payload.

use std::collections::{BTreeMap, BTreeSet};

use core_model::kinds;
use core_model::schema::topology::forwarding::v1::Forwarding;
use proto_snmp::Value;

use crate::mib::{bridge, q_bridge};
use crate::read::{Query, Table, integer};

/// The step of a query a failure names.
const STEP: &str = "forwarding";

impl Query<'_> {
    pub(crate) fn forwarding(&mut self) {
        let (table, vlans) = self.forwarding_table();
        let mut cut = table.cut;
        // The map of the bridge ports serves only the rows of the table; without one it is not
        // asked for. Where the table was cut off, its rows are still mapped, and the list stays
        // incomplete by the table's cut.
        let ports = if table.rows.is_empty() {
            BTreeMap::new()
        } else {
            let map = self.table(&[bridge::BASE_PORT_IF_INDEX]);
            cut = cut.or(map.cut);
            map.rows
        };
        let found: Vec<Forwarding> = table
            .rows
            .iter()
            .map(|(index, row)| {
                let (vlan, address) = vlans
                    .as_ref()
                    .and_then(|vlans| {
                        let (database, address) = index.split_first()?;
                        Some((vlans.get(database).copied().unwrap_or(0), address))
                    })
                    .unwrap_or((0, index.as_slice()));
                let bridge_port = number(row[0].as_ref());
                Forwarding {
                    mac: mac_of_index(address),
                    interface_index: ports
                        .get([bridge_port].as_slice())
                        .map_or(0, |row| number(row[0].as_ref())),
                    bridge_port,
                    vlan,
                    status: bridge::status(row[1].as_ref().map_or(0, integer)).into(),
                }
            })
            .collect();
        let empty = Some(Forwarding::default());
        self.close(kinds::FORWARDING, STEP, &found, empty, cut);
    }

    /// The rows of `dot1qTpFdbTable`, each indexed by its filtering database and its MAC address,
    /// with the VLAN of each filtering database that exactly one VLAN maps to; or, where that table
    /// has no row, the rows of `dot1dTpFdbTable`, indexed by the MAC address alone, and no map.
    ///
    /// The map is read only where `dot1qTpFdbTable` has a row. A cut of a table read, or of the
    /// map, is the cut of the rows. A map cut off gives no filtering database a VLAN: a row it
    /// lacks may map a second VLAN to the database.
    fn forwarding_table(&self) -> (Table, Option<BTreeMap<u32, u32>>) {
        let vlan_aware = self.table(&[q_bridge::TP_FDB_PORT, q_bridge::TP_FDB_STATUS]);
        if vlan_aware.rows.is_empty() {
            let table = self.table(&[bridge::TP_FDB_PORT, bridge::TP_FDB_STATUS]);
            let cut = vlan_aware.cut.or(table.cut);
            return (Table { cut, ..table }, None);
        }
        let map = self.table(&[q_bridge::VLAN_FDB_ID]);
        let vlans = if map.cut.is_some() {
            BTreeMap::new()
        } else {
            vlans_of(&map.rows)
        };
        let cut = vlan_aware.cut.or(map.cut);
        (Table { cut, ..vlan_aware }, Some(vlans))
    }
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
