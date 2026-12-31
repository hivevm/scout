//! The ports a device attaches to aggregates, by IEEE8023-LAG-MIB, or by the stack table of IF-MIB
//! where that MIB gives no row, each an `inventory.aggregate-port/1` observation
//! (API-bridge-and-resolution-entries §19, §21, §25, §26).
//!
//! `dot3adAggPortAttachedAggID` is read on every device, and `dot3adAggPortPartnerOperSystemID`
//! only where that column has a row and was read to its end. Every row of the aggregate port table
//! is sent, whatever its aggregate. Where that table has no row, `ifStackStatus` is read, but only
//! where the interface table gave an interface of type `ieee8023adLag(161)`: a row whose higher
//! interface is of that type stacks its lower interface, the port, under the aggregate, with no
//! partner. A row whose lower interface is 0 names no port. Where the aggregate port table has no
//! row, a cut of the interface table makes the list incomplete: the types that decide the stack
//! table were not all read, and the failure of that table names the cut. A static aggregate that
//! only a vendor's table shows stays unknown.

use std::collections::BTreeMap;

use core_model::kinds;
use core_model::schema::inventory::aggregate_port::v1::AggregatePort;

use crate::mib::{lag, stack};
use crate::read::{Query, Table, integer, mac, octets};

/// The step of a query a failure of the aggregate ports names.
pub(crate) const STEP: &str = "aggregates";

impl Query<'_> {
    /// The aggregate ports of the device, from the aggregate port table or else the stack table.
    ///
    /// A cut of either table makes the list incomplete, with a failure of the step `aggregates`.
    /// Where the attached column was cut off, no port is sent; where the partner column was cut
    /// off, a port is sent only if its partner was read. Where the aggregate port table has no
    /// row, a cut of the interface table makes the list incomplete too, since the types that
    /// decide the stack table were not all read: the ports found are sent incomplete, and the
    /// failure of the step `interfaces` names the cut
    /// (API-bridge-and-resolution-entries §6, §21).
    pub(crate) fn aggregates(&mut self) {
        let attached = self.table(&[lag::ATTACHED_AGG_ID]);
        let by_stack = attached.rows.is_empty() && attached.cut.is_none();
        let (found, cut) = if attached.cut.is_some() {
            (Vec::new(), attached.cut)
        } else if !by_stack {
            let partners = self.table(&[lag::PARTNER_OPER_SYSTEM_ID]);
            (attached_ports(&attached, &partners), partners.cut)
        } else if self.aggregate_interfaces.is_empty() {
            (Vec::new(), None)
        } else {
            let stacked = self.table(&[stack::STATUS]);
            (self.stacked_ports(&stacked), stacked.cut)
        };
        if by_stack && cut.is_none() && self.interfaces_cut {
            for port in &found {
                self.push(kinds::AGGREGATE_PORT, false, port);
            }
            return;
        }
        let empty = Some(AggregatePort::default());
        self.close(kinds::AGGREGATE_PORT, STEP, &found, empty, cut);
    }

    /// The ports of the rows of `ifStackStatus`, each indexed by its higher and its lower
    /// interface, whose higher interface is of type `ieee8023adLag(161)` and whose lower interface
    /// is one, in the order of their indexes. A port stacked under two aggregates stands under the
    /// later.
    fn stacked_ports(&self, stacked: &Table) -> Vec<AggregatePort> {
        let mut ports: BTreeMap<u32, AggregatePort> = BTreeMap::new();
        for index in stacked.rows.keys() {
            let [higher, lower] = index.as_slice() else {
                continue;
            };
            if *lower == 0 || !self.aggregate_interfaces.contains(higher) {
                continue;
            }
            ports.insert(
                *lower,
                AggregatePort {
                    interface_index: *lower,
                    aggregate_index: *higher,
                    partner_system: String::new(),
                },
            );
        }
        ports.into_values().collect()
    }
}

/// The ports of the rows of `dot3adAggPortAttachedAggID`, each indexed by its interface, with the
/// partner systems of `dot3adAggPortPartnerOperSystemID`, in the order of their indexes. Where the
/// partner column was cut off, a port whose partner was not read is not sent: its row may lie
/// beyond the cut.
fn attached_ports(attached: &Table, partners: &Table) -> Vec<AggregatePort> {
    attached
        .rows
        .iter()
        .filter_map(|(index, row)| {
            let [interface] = index.as_slice() else {
                return None;
            };
            let partner = partners.rows.get(index).and_then(|row| row[0].as_ref());
            if partners.cut.is_some() && partner.is_none() {
                return None;
            }
            Some(AggregatePort {
                interface_index: *interface,
                aggregate_index: row[0]
                    .as_ref()
                    .map_or(0, |v| u32::try_from(integer(v)).unwrap_or(0)),
                partner_system: partner.map(|v| system(&octets(v))).unwrap_or_default(),
            })
        })
        .collect()
}

/// The partner system of a `MacAddress`, in the form of `kinds::identifier::MAC`; empty where it
/// has not six bytes, or where each is zero, as of a port with no partner.
fn system(bytes: &[u8]) -> String {
    if bytes.iter().all(|b| *b == 0) {
        return String::new();
    }
    mac(bytes)
}
