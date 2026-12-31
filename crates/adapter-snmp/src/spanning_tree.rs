//! The spanning tree a bridge gives by BRIDGE-MIB and RSTP-MIB, one `inventory.spanning-tree/1`
//! observation (API-bridge-and-resolution-entries §20, §21, §28).
//!
//! The group `dot1dStp` and `dot1dStpVersion` are read, in one request, only where
//! `dot1dStpPortTable` has a row. The root port is mapped to its interface by the map of the
//! bridge ports. A device under MSTP or PVST+ shows the one instance the group shows; its other
//! instances, the roles of its ports, and RSTP's discarding state as a state of its own stay
//! unknown.

use core_model::kinds;
use core_model::schema::inventory::spanning_tree::v1::SpanningTree;
use proto_snmp::Value;

use crate::mib::stp;
use crate::read::{Query, Table, integer, mac, octets, unsigned};

/// The step of a query a failure of the spanning tree names.
pub(crate) const STEP: &str = "spanning-tree";

/// The objects of the one request of the spanning tree, in the order [`tree`] reads them.
const GROUP: [&[u32]; 5] = [
    stp::PRIORITY,
    stp::DESIGNATED_ROOT,
    stp::ROOT_COST,
    stp::ROOT_PORT,
    stp::VERSION,
];

impl Query<'_> {
    /// The spanning tree of the device, from the group, where `states`, the rows of
    /// `dot1dStpPortState`, has a row; and the empty complete list where it has none.
    ///
    /// - A port table cut off before its first row leaves it unknown whether the device has a
    ///   spanning tree: the list is incomplete, with no entry.
    /// - A request of the group that fails sends no entry, and the list is incomplete.
    /// - Where `ports`, the map of the bridge ports, was cut off, the list is incomplete, and the
    ///   spanning tree is sent only if the map's row of its root port was read or it has none.
    pub(crate) fn spanning_tree(&mut self, states: &Table, ports: &Table) {
        let empty = Some(SpanningTree::default());
        if states.rows.is_empty() {
            self.close(kinds::SPANNING_TREE, STEP, &[], empty, states.cut.clone());
            return;
        }
        let (found, cut) = match self.scalars(&GROUP) {
            Err(reason) => (Vec::new(), Some(reason)),
            Ok(values) => {
                let found = tree(&values, ports);
                let read = found.root_port == 0
                    || ports.cut.is_none()
                    || ports.rows.contains_key([found.root_port].as_slice());
                (
                    read.then_some(found).into_iter().collect(),
                    ports.cut.clone(),
                )
            }
        };
        self.close(kinds::SPANNING_TREE, STEP, &found, empty, cut);
    }
}

/// The spanning tree of the values of [`GROUP`], each in its place, with its root port mapped to
/// its interface by the rows of `dot1dBasePortIfIndex`.
fn tree(values: &[Option<Value>], ports: &Table) -> SpanningTree {
    let value = |n: usize| values.get(n).and_then(Option::as_ref);
    let number = |n: usize| value(n).map_or(0, unsigned);
    let root = value(1).map(octets).unwrap_or_default();
    let (root_priority, root_mac) = match root.as_slice() {
        [high, low, address @ ..] if root.len() == 8 => {
            (u32::from(u16::from_be_bytes([*high, *low])), mac(address))
        }
        _ => (0, String::new()),
    };
    let root_port = number(3);
    SpanningTree {
        version: value(4).map_or("", version).into(),
        priority: number(0),
        root_priority,
        root_mac,
        root_cost: number(2),
        root_port,
        root_interface_index: ports
            .rows
            .get([root_port].as_slice())
            .and_then(|row| row[0].as_ref())
            .map_or(0, unsigned),
    }
}

/// The version of a `dot1dStpVersion`; `other` where it is no INTEGER.
fn version(value: &Value) -> &'static str {
    match value {
        Value::Integer(_) => stp::version(integer(value)),
        _ => kinds::spanning_tree_version::OTHER,
    }
}
