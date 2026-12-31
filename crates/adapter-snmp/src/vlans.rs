//! The VLANs a bridge gives by Q-BRIDGE-MIB, each an `inventory.vlan/1` observation
//! (API-bridge-and-resolution-entries §17, §22).
//!
//! The VLANs of a device are those of `dot1qVlanCurrentTable` and of `dot1qVlanStaticTable`, each
//! once. A VLAN takes its name from `dot1qVlanStaticName`, and its status from `dot1qVlanStatus`;
//! one the static table lists and the current table does not is `inactive`.

use std::collections::BTreeMap;

use core_model::kinds::vlan_status;
use core_model::schema::inventory::vlan::v1::Vlan;
use proto_snmp::Value;

use crate::mib::q_bridge;
use crate::read::{integer, row_text};

/// The step of a query a failure of the VLANs names.
pub(crate) const STEP: &str = "vlans";

/// The VLANs of the rows of `dot1qVlanStaticName`, each indexed by its VLAN, and of the rows of
/// `dot1qVlanCurrentTable` whose second column is `dot1qVlanStatus`, each indexed by a time mark
/// and its VLAN, in the order of their numbers.
///
/// - A VLAN counts once, however many time marks the current table gives it under; the status of
///   its last row stands.
/// - A row of the current table without a status gives the status `other`.
/// - A row whose index is not of its table's form names no VLAN.
pub(crate) fn vlans(
    names: &BTreeMap<Vec<u32>, Vec<Option<Value>>>,
    current: &BTreeMap<Vec<u32>, Vec<Option<Value>>>,
) -> Vec<Vlan> {
    let mut found: BTreeMap<u32, Vlan> = BTreeMap::new();
    for (index, row) in names {
        let [vlan] = index.as_slice() else { continue };
        found.insert(
            *vlan,
            Vlan {
                vlan: *vlan,
                name: row_text(row, 0),
                status: vlan_status::INACTIVE.into(),
            },
        );
    }
    for (index, row) in current {
        let [_, vlan] = index.as_slice() else {
            continue;
        };
        let status = row
            .get(1)
            .and_then(Option::as_ref)
            .map_or(vlan_status::OTHER, |v| q_bridge::vlan_status(integer(v)));
        found
            .entry(*vlan)
            .or_insert_with(|| Vlan {
                vlan: *vlan,
                ..Vlan::default()
            })
            .status = status.into();
    }
    found.into_values().collect()
}
