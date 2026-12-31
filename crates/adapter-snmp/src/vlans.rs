//! The VLANs a bridge gives by Q-BRIDGE-MIB, each an `inventory.vlan/1` observation
//! (API-bridge-and-resolution-entries §17, §22).
//!
//! The VLANs of a device are those of `dot1qVlanCurrentTable` and of `dot1qVlanStaticTable`, each
//! once. A VLAN takes its name from `dot1qVlanStaticName`, and its status from `dot1qVlanStatus`;
//! one the static table lists and the current table does not is `inactive`.

use std::collections::{BTreeMap, BTreeSet};

use core_model::kinds::vlan_status;
use core_model::schema::inventory::vlan::v1::Vlan;
use proto_snmp::Value;

use crate::mib::q_bridge;
use crate::read::{integer, row_text};

/// The step of a query a failure of the VLANs names.
pub(crate) const STEP: &str = "vlans";

/// The VLANs of the rows of `dot1qVlanStaticName`, each indexed by its VLAN, and of the rows of
/// `dot1qVlanCurrentTable` whose second column is `dot1qVlanStatus`, each indexed by a time mark
/// and its VLAN, in the order of their numbers. `names_cut` and `current_cut` say whether each
/// table was cut off.
///
/// - A VLAN counts once, however many time marks the current table gives it under; the status of
///   its last row stands.
/// - A row of the current table without a status gives the status `other`, where the table was
///   read to its end. Where a table was cut off, a VLAN is sent only if its row of that table was
///   read: its status of the current table, its row of the static table.
/// - A row whose index is not of its table's form names no VLAN.
pub(crate) fn vlans(
    names: &BTreeMap<Vec<u32>, Vec<Option<Value>>>,
    names_cut: bool,
    current: &BTreeMap<Vec<u32>, Vec<Option<Value>>>,
    current_cut: bool,
) -> Vec<Vlan> {
    let mut named: BTreeMap<u32, String> = BTreeMap::new();
    for (index, row) in names {
        let [vlan] = index.as_slice() else { continue };
        named.insert(*vlan, row_text(row, 0));
    }
    let mut statuses: BTreeMap<u32, &str> = BTreeMap::new();
    for (index, row) in current {
        let [_, vlan] = index.as_slice() else {
            continue;
        };
        match row.get(1).and_then(Option::as_ref) {
            Some(value) => statuses.insert(*vlan, q_bridge::vlan_status(integer(value))),
            None if !current_cut => statuses.insert(*vlan, vlan_status::OTHER),
            None => continue,
        };
    }
    let numbers: BTreeSet<u32> = named.keys().chain(statuses.keys()).copied().collect();
    numbers
        .into_iter()
        .filter(|vlan| !names_cut || named.contains_key(vlan))
        .filter(|vlan| !current_cut || statuses.contains_key(vlan))
        .map(|vlan| Vlan {
            vlan,
            name: named.get(&vlan).cloned().unwrap_or_default(),
            status: statuses
                .get(&vlan)
                .copied()
                .unwrap_or(vlan_status::INACTIVE)
                .into(),
        })
        .collect()
}
