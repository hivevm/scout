//! The tables of a bridge, and the four lists sent from them: the forwarding entries of
//! [`crate::forwarding`], the VLANs of [`crate::vlans`], the bridge ports of
//! [`crate::bridge_ports`], and the spanning tree of [`crate::spanning_tree`]
//! (API-bridge-and-resolution-entries).
//!
//! Each list decodes its entries from the tables it reads, and its cut is the first cut of those
//! tables; the forwarding entries, the VLANs, and the bridge ports take it by
//! [`crate::read::cut`]. Where a table of the VLANs, the bridge ports, or the spanning tree was
//! cut off, that list sends only the entries whose row of that table
//! [`crate::read::Table::read`] says was read (§21). A forwarding entry is sent whatever the
//! maps read of it, with interface 0 or VLAN 0 where a map gives none (§9, §10).

use core_model::kinds;
use core_model::schema::inventory::bridge_port::v1::BridgePort;
use core_model::schema::inventory::vlan::v1::Vlan;
use core_model::schema::topology::forwarding::v1::Forwarding;

use crate::mib::{bridge, q_bridge, stp};
use crate::read::{Query, Table};
use crate::{bridge_ports, forwarding, vlans};

impl Query<'_> {
    /// The tables of the bridge, and the lists sent from them: the forwarding table, the VLANs,
    /// the bridge ports, and the spanning tree (API-bridge-and-resolution-entries §9, §10, §22
    /// to §24, §27, §28).
    ///
    /// `dot1qVlanStaticName` and `dot1dStpPortState` are read on every device, and the port lists
    /// of `dot1qVlanStaticTable` only where its first column has a row. The map of the bridge
    /// ports, `dot1qVlanCurrentTable`, and `dot1qPortVlanTable` are read only where a table of the
    /// bridge has a row: the forwarding table, of either MIB, `dot1qVlanStaticTable`, or
    /// `dot1dStpPortTable`. The port lists of a VLAN table are read only where its columns before
    /// them were read to their end. A table left unread counts as read to its end with no row.
    pub(crate) fn bridge(&mut self) {
        let (table, vlan_aware) = self.forwarding_table();
        let names = self.table(&[q_bridge::VLAN_STATIC_NAME]);
        let states = self.table(&[stp::PORT_STATE]);
        let is_bridge = [&table, &names, &states]
            .into_iter()
            .any(|table| !table.rows.is_empty());
        let read = |query: &Self, read: bool, columns: &[&[u32]]| {
            if read {
                query.table(columns)
            } else {
                Table::default()
            }
        };
        let current = read(
            self,
            is_bridge,
            &[q_bridge::VLAN_FDB_ID, q_bridge::VLAN_STATUS],
        );
        let ports = read(self, is_bridge, &[bridge::BASE_PORT_IF_INDEX]);
        let pvids = read(self, is_bridge, &[q_bridge::PVID]);
        let current_lists = read(
            self,
            !current.rows.is_empty() && current.cut.is_none(),
            &[
                q_bridge::VLAN_CURRENT_EGRESS_PORTS,
                q_bridge::VLAN_CURRENT_UNTAGGED_PORTS,
            ],
        );
        let configured_lists = read(
            self,
            !names.rows.is_empty() && names.cut.is_none(),
            &[
                q_bridge::VLAN_STATIC_EGRESS_PORTS,
                q_bridge::VLAN_STATIC_UNTAGGED_PORTS,
            ],
        );
        // Each list a cut leaves incomplete sends a failure of its own step, a cut of a table
        // that another list read too included (§6, §21).
        let (found, cut) = forwarding::forwarding(&table, vlan_aware, &current, &ports);
        let empty = Some(Forwarding::default());
        self.close(kinds::FORWARDING, forwarding::STEP, &found, empty, cut);
        let (found, cut) = vlans::vlans(&names, &current);
        self.close(kinds::VLAN, vlans::STEP, &found, Some(Vlan::default()), cut);
        let (found, cut) = bridge_ports::bridge_ports(&bridge_ports::Tables {
            names: &names,
            statuses: &current,
            map: &ports,
            current: &current_lists,
            configured: &configured_lists,
            pvids: &pvids,
            states: &states,
        });
        let empty = Some(BridgePort::default());
        self.close(kinds::BRIDGE_PORT, bridge_ports::STEP, &found, empty, cut);
        self.spanning_tree(&states, &ports);
    }
}
