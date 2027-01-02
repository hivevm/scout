//! The seam of the fuzz targets of `crates/fuzz` (OPS-rust-toolchain-gated-by-nuc §10): the
//! decoding of a device's answers into observations, fed with answers a script of bytes makes up.
//!
//! A target names one [`Path`], the decoding of one part of a query. The script answers the
//! requests of that path in their order. Every other request gets an empty answer, which ends its
//! column. The cargo feature `fuzzing` compiles this module, so a build of `app` alone leaves it
//! out. It names no type of `proto-snmp` or async-snmp (API-proto-snmp-on-the-release §1).
//!
//! # The script
//!
//! Each request of the path reads one answer from the bytes left. A script at its end answers
//! empty, so every query ends.
//!
//! - The first byte of an answer: `0xff` fails the request, any other gives its number of
//!   bindings, modulo 32.
//! - A binding: its identifier, then its value.
//! - An identifier, by its first byte modulo 3: 0, the asked one with up to 31 arcs more, enough
//!   for the 23 arcs of an index of an `ipv6z` row of `ipNetToPhysicalTable`; 1, the asked one
//!   with its last arc raised; 2, up to 31 arcs of its own.
//! - An arc: a byte below `0x80` is the arc; any other byte is followed by the arc in 4 bytes, big
//!   endian.
//! - A value, by its first byte modulo 14: an integer, an octet string, null, an object
//!   identifier, an IP address, a counter, a gauge, time ticks, an opaque, a 64-bit counter, no
//!   such object, no such instance, the end of the MIB view, or a value of another tag.
//! - Octets: a byte of their length, then as many octets as the script holds of that length.
//! - A number: as many bytes as its width, big endian, missing bytes as 0.

use std::cell::Cell;

use core_model::Observation;
use proto_snmp::{Oid, Operation, Value, VarBind};

use crate::mib::{
    addresses, bridge, cdp, entity, interfaces, lag, lldp, q_bridge, resolution, stack, stp,
};
use crate::read;
use crate::session::Agent;

/// The decoding of one part of a query, one per fuzz target.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Path {
    /// The system group of the first request, and the engine ID beside it.
    System,
    /// The components of ENTITY-MIB.
    Components,
    /// The interfaces of IF-MIB.
    Interfaces,
    /// The addresses of IP-MIB, and of its deprecated `ipAddrTable`.
    Addresses,
    /// The neighbours of LLDP-MIB.
    Lldp,
    /// The neighbours of CISCO-CDP-MIB.
    Cdp,
    /// The forwarding table of BRIDGE-MIB, and the map of its bridge ports.
    Forwarding,
    /// The forwarding table of Q-BRIDGE-MIB, its map of each VLAN to its filtering database, and
    /// the map of the bridge ports.
    VlanForwarding,
    /// The VLANs of Q-BRIDGE-MIB: the names of `dot1qVlanStaticTable`, and the filtering
    /// databases and statuses of `dot1qVlanCurrentTable`, on a bridge with no forwarding entry.
    Vlans,
    /// The bridge ports of BRIDGE-MIB and Q-BRIDGE-MIB: the map of the bridge ports, the port
    /// lists of `dot1qVlanCurrentTable` and `dot1qVlanStaticTable`, and the PVIDs of
    /// `dot1qPortVlanTable`, beside the VLAN columns read before them, on a bridge with no
    /// forwarding entry.
    BridgePorts,
    /// The aggregate ports of IEEE8023-LAG-MIB: the aggregate and the partner system of each row
    /// of `dot3adAggPortTable`.
    Aggregates,
    /// The aggregate ports of the stack table of IF-MIB, read where `dot3adAggPortTable` has no
    /// row: the types of the interfaces, and the rows of `ifStackTable`.
    StackedAggregates,
    /// The states of the bridge ports of `dot1dStpPortTable`, beside the map of the bridge ports
    /// read since the table has a row.
    SpanningTreePorts,
    /// The spanning tree of the group `dot1dStp` and of `dot1dStpVersion`, read in one Get where
    /// `dot1dStpPortTable` has a row.
    SpanningTree,
    /// The resolution table `ipNetToPhysicalTable` of IP-MIB.
    Resolution,
    /// The deprecated resolution table `ipNetToMediaTable` of IP-MIB, which the query reads where
    /// `ipNetToPhysicalTable` holds no IPv4 row; that table answers empty on this path.
    MediaResolution,
}

impl Path {
    /// Every path, in the order of a query.
    pub const ALL: [Path; 16] = [
        Path::System,
        Path::Components,
        Path::Interfaces,
        Path::Addresses,
        Path::Lldp,
        Path::Cdp,
        Path::Forwarding,
        Path::VlanForwarding,
        Path::Vlans,
        Path::BridgePorts,
        Path::Aggregates,
        Path::StackedAggregates,
        Path::SpanningTreePorts,
        Path::SpanningTree,
        Path::Resolution,
        Path::MediaResolution,
    ];

    /// The name of the path's fuzz target, and of its directory of inputs.
    #[must_use]
    pub fn target(self) -> &'static str {
        match self {
            Path::System => "snmp_system",
            Path::Components => "snmp_components",
            Path::Interfaces => "snmp_interfaces",
            Path::Addresses => "snmp_addresses",
            Path::Lldp => "snmp_lldp",
            Path::Cdp => "snmp_cdp",
            Path::Forwarding => "snmp_forwarding",
            Path::VlanForwarding => "snmp_vlan_forwarding",
            Path::Vlans => "snmp_vlans",
            Path::BridgePorts => "snmp_bridge_ports",
            Path::Aggregates => "snmp_aggregates",
            Path::StackedAggregates => "snmp_stacked_aggregates",
            Path::SpanningTreePorts => "snmp_spanning_tree_ports",
            Path::SpanningTree => "snmp_spanning_tree",
            Path::Resolution => "snmp_resolution",
            Path::MediaResolution => "snmp_media_resolution",
        }
    }

    /// The columns whose requests the script answers.
    fn columns(self) -> &'static [&'static [u32]] {
        match self {
            Path::System => &[],
            Path::Components => &[
                entity::CLASS,
                entity::NAME,
                entity::FIRMWARE_REV,
                entity::SERIAL_NUM,
                entity::MODEL_NAME,
            ],
            Path::Interfaces => &[
                interfaces::DESCR,
                interfaces::TYPE,
                interfaces::SPEED,
                interfaces::PHYS_ADDRESS,
                interfaces::ADMIN_STATUS,
                interfaces::OPER_STATUS,
                interfaces::NAME,
                interfaces::HIGH_SPEED,
                interfaces::ALIAS,
            ],
            Path::Addresses => &[
                addresses::IF_INDEX,
                addresses::PREFIX,
                addresses::LEGACY_IF_INDEX,
                addresses::LEGACY_NET_MASK,
            ],
            Path::Lldp => &[
                lldp::REM_CHASSIS_ID_SUBTYPE,
                lldp::REM_CHASSIS_ID,
                lldp::REM_PORT_ID_SUBTYPE,
                lldp::REM_PORT_ID,
                lldp::REM_PORT_DESC,
                lldp::REM_SYS_NAME,
                lldp::LOC_PORT_ID_SUBTYPE,
                lldp::LOC_PORT_ID,
                lldp::LOC_PORT_DESC,
                lldp::REM_MAN_ADDR_IF_SUBTYPE,
            ],
            Path::Cdp => &[
                cdp::ADDRESS_TYPE,
                cdp::ADDRESS,
                cdp::DEVICE_ID,
                cdp::DEVICE_PORT,
            ],
            Path::Forwarding => &[
                bridge::TP_FDB_PORT,
                bridge::TP_FDB_STATUS,
                bridge::BASE_PORT_IF_INDEX,
            ],
            Path::VlanForwarding => &[
                q_bridge::TP_FDB_PORT,
                q_bridge::TP_FDB_STATUS,
                q_bridge::VLAN_FDB_ID,
                bridge::BASE_PORT_IF_INDEX,
            ],
            Path::Vlans => &[
                q_bridge::VLAN_STATIC_NAME,
                q_bridge::VLAN_FDB_ID,
                q_bridge::VLAN_STATUS,
            ],
            Path::BridgePorts => &[
                q_bridge::VLAN_STATIC_NAME,
                q_bridge::VLAN_FDB_ID,
                q_bridge::VLAN_STATUS,
                bridge::BASE_PORT_IF_INDEX,
                q_bridge::PVID,
                q_bridge::VLAN_CURRENT_EGRESS_PORTS,
                q_bridge::VLAN_CURRENT_UNTAGGED_PORTS,
                q_bridge::VLAN_STATIC_EGRESS_PORTS,
                q_bridge::VLAN_STATIC_UNTAGGED_PORTS,
            ],
            Path::Aggregates => &[lag::ATTACHED_AGG_ID, lag::PARTNER_OPER_SYSTEM_ID],
            Path::StackedAggregates => &[interfaces::TYPE, stack::STATUS],
            Path::SpanningTreePorts => &[stp::PORT_STATE, bridge::BASE_PORT_IF_INDEX],
            Path::SpanningTree => &[stp::PORT_STATE],
            Path::Resolution => &[resolution::PHYSICAL_PHYS_ADDRESS, resolution::PHYSICAL_TYPE],
            Path::MediaResolution => &[resolution::MEDIA_PHYS_ADDRESS, resolution::MEDIA_TYPE],
        }
    }
}

/// The observations the adapter makes of the answers the script gives on the path.
#[must_use]
pub fn observe(path: Path, script: &[u8]) -> Vec<Observation> {
    let agent = Scripted {
        path,
        script: Cell::new(script),
    };
    read::observe(&agent, "192.0.2.1").unwrap_or_default()
}

/// An agent that answers the requests of its path from a script.
struct Scripted<'a> {
    path: Path,
    script: Cell<&'a [u8]>,
}

impl Agent for Scripted<'_> {
    fn request(&self, operation: &Operation) -> Result<Vec<VarBind>, String> {
        let (asked, scripted) = match operation {
            Operation::Get(oids) => {
                let asked = oids.first();
                let group = asked.is_some_and(|oid| oid.arcs() == stp::PRIORITY);
                let scripted = match self.path {
                    Path::System => true,
                    Path::SpanningTree => group,
                    _ => false,
                };
                (asked, scripted)
            }
            Operation::GetBulk { oids, .. } => {
                let asked = oids.first();
                let owned = asked.is_some_and(|oid| {
                    self.path
                        .columns()
                        .iter()
                        .any(|column| oid.arcs().starts_with(column))
                });
                (asked, owned)
            }
            Operation::GetNext(_) | Operation::Walk(_) => (None, false),
        };
        match asked {
            Some(asked) if scripted => self.answer(asked.arcs()),
            _ => Ok(Vec::new()),
        }
    }

    fn repetitions(&self) -> u32 {
        20
    }
}

impl Scripted<'_> {
    fn answer(&self, asked: &[u32]) -> Result<Vec<VarBind>, String> {
        let Some(head) = self.byte() else {
            return Ok(Vec::new());
        };
        if head == 0xff {
            return Err("the script failed the request".into());
        }
        Ok((0..head % 32)
            .map(|_| VarBind {
                oid: self.oid(asked),
                value: self.value(),
            })
            .collect())
    }

    fn oid(&self, asked: &[u32]) -> Oid {
        let mut arcs = asked.to_vec();
        match self.byte().unwrap_or(0) % 3 {
            0 => {
                let more = self.byte().unwrap_or(0) % 32;
                arcs.extend((0..more).map(|_| self.arc()));
            }
            1 => {
                let step = self.arc().saturating_add(1);
                match arcs.last_mut() {
                    Some(last) => *last = last.saturating_add(step),
                    None => arcs.push(step),
                }
            }
            _ => {
                let length = self.byte().unwrap_or(0) % 32;
                arcs = (0..length).map(|_| self.arc()).collect();
            }
        }
        Oid::new(arcs)
    }

    fn value(&self) -> Value {
        match self.byte().unwrap_or(0) % 14 {
            0 => Value::Integer(i32::from_be_bytes(self.array())),
            1 => Value::OctetString(self.octets()),
            2 => Value::Null,
            3 => {
                let length = self.byte().unwrap_or(0) % 32;
                Value::ObjectIdentifier(Oid::new((0..length).map(|_| self.arc()).collect()))
            }
            4 => Value::IpAddress(self.array()),
            5 => Value::Counter32(u32::from_be_bytes(self.array())),
            6 => Value::Gauge32(u32::from_be_bytes(self.array())),
            7 => Value::TimeTicks(u32::from_be_bytes(self.array())),
            8 => Value::Opaque(self.octets()),
            9 => Value::Counter64(u64::from_be_bytes(self.array())),
            10 => Value::NoSuchObject,
            11 => Value::NoSuchInstance,
            12 => Value::EndOfMibView,
            _ => Value::Other {
                tag: self.byte().unwrap_or(0),
                data: self.octets(),
            },
        }
    }

    fn arc(&self) -> u32 {
        match self.byte().unwrap_or(0) {
            small @ 0..0x80 => u32::from(small),
            _ => u32::from_be_bytes(self.array()),
        }
    }

    fn octets(&self) -> Vec<u8> {
        let length = usize::from(self.byte().unwrap_or(0));
        let script = self.script.get();
        let (octets, rest) = script.split_at(length.min(script.len()));
        self.script.set(rest);
        octets.to_vec()
    }

    fn array<const N: usize>(&self) -> [u8; N] {
        let mut array = [0; N];
        for slot in &mut array {
            *slot = self.byte().unwrap_or(0);
        }
        array
    }

    fn byte(&self) -> Option<u8> {
        let (first, rest) = self.script.get().split_first()?;
        self.script.set(rest);
        Some(*first)
    }
}
