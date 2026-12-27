//! The forwarding table a bridge gives by BRIDGE-MIB, each entry a `topology.forwarding/1`
//! observation (API-forwarding-and-resolution-entries).
//!
//! The table read to its end is a complete list. One read to its end with no rows, as of a device
//! that gives no BRIDGE-MIB, is one complete observation with an empty payload.

use std::collections::BTreeMap;

use core_model::kinds;
use core_model::schema::topology::forwarding::v1::Forwarding;
use proto_snmp::Value;

use crate::mib::bridge;
use crate::read::{Query, integer};

/// The step of a query a failure names.
const STEP: &str = "forwarding";

impl Query<'_> {
    pub(crate) fn forwarding(&mut self) {
        let table = self.table(&[bridge::TP_FDB_PORT, bridge::TP_FDB_STATUS]);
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
                let bridge_port = number(row[0].as_ref());
                Forwarding {
                    mac: mac_of_index(index),
                    interface_index: ports
                        .get([bridge_port].as_slice())
                        .map_or(0, |row| number(row[0].as_ref())),
                    bridge_port,
                    vlan: 0,
                    status: bridge::status(row[1].as_ref().map_or(0, integer)).into(),
                }
            })
            .collect();
        let empty = Some(Forwarding::default());
        self.close(kinds::FORWARDING, STEP, &found, empty, cut);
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
