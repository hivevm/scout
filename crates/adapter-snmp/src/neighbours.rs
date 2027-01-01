//! The neighbours a device reports by LLDP and by CDP, each a `topology.neighbor/1` observation.
//!
//! Each protocol's table read to its end is a complete list. One read to its end with no rows is a
//! complete list with no entries: one complete observation that sets the protocol alone, so that
//! it replaces the device's earlier list of that protocol and names no neighbour.

use std::collections::BTreeMap;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use core_model::kinds::{self, port_id};
use core_model::schema::topology::neighbor::v1::{Neighbor, Port};
use proto_snmp::Value;

use crate::mib::{cdp, lldp};
use crate::read::{Query, hex, integer, mac, octets, row_identifier, row_text, text_or_hex};

/// The protocols as `topology.neighbor/1` names them, and the steps of a query a failure names.
pub(crate) const LLDP: &str = "lldp";
pub(crate) const CDP: &str = "cdp";

impl Query<'_> {
    pub(crate) fn neighbours(&mut self) {
        self.lldp();
        self.cdp();
    }

    fn lldp(&mut self) {
        let remote = self.table(&[
            lldp::REM_CHASSIS_ID_SUBTYPE,
            lldp::REM_CHASSIS_ID,
            lldp::REM_PORT_ID_SUBTYPE,
            lldp::REM_PORT_ID,
            lldp::REM_PORT_DESC,
            lldp::REM_SYS_NAME,
        ]);
        // A neighbour table cut off leaves the other two unasked: a device that stopped answering
        // would cost a wait of the timeout for each, and the list is incomplete either way. The
        // neighbours read before the cut thus keep their local port by its number alone and no
        // management address. The forwarding reading differs: it maps the rows read before its
        // cut, because API-bridge-and-resolution-entries §9 asks it to map each bridge port.
        // No clause asks the LLDP reading for its local ports or addresses after a cut, so it
        // keeps a silent device cheap.
        let stopped = remote.cut.is_some();
        let mut cut = remote.cut.or_else(|| unreadable(&remote.rows, 3));
        // The local ports and the management addresses serve only the rows of the neighbours;
        // without one, they are not asked for either.
        let (ports, addresses) = if remote.rows.is_empty() || stopped {
            Default::default()
        } else {
            let ports = self.table(&[
                lldp::LOC_PORT_ID_SUBTYPE,
                lldp::LOC_PORT_ID,
                lldp::LOC_PORT_DESC,
            ]);
            let addresses = self.table(&[lldp::REM_MAN_ADDR_IF_SUBTYPE]);
            cut = cut.or(ports.cut).or(addresses.cut);
            (ports.rows, addresses.rows)
        };
        // A neighbour by its local port number and its own index. The time mark before them in
        // the index filters rows by their last change and is no part of the neighbour: of a
        // neighbour served under several marks, the row of the latest mark stands for it.
        let mut by_neighbour: BTreeMap<[u32; 2], &Vec<Option<Value>>> = BTreeMap::new();
        let mut found = Vec::new();
        for (index, row) in &remote.rows {
            if let [_, number, own] = index.as_slice() {
                by_neighbour.insert([*number, *own], row);
            }
        }
        for ([number, own], row) in by_neighbour {
            let local_port = ports.get([number].as_slice()).map_or_else(
                || Port {
                    number,
                    ..Port::default()
                },
                |port| Port {
                    number,
                    ..lldp_port(port.as_slice(), 0, 1, 2)
                },
            );
            // The index of an address: its own time mark, the neighbour's local port number and
            // index, and the address.
            let mut management_addresses: Vec<String> = Vec::new();
            for key in addresses.keys() {
                if let [_, n, o, rest @ ..] = key.as_slice()
                    && [*n, *o] == [number, own]
                    && let Some(address) = management_address(rest)
                    && !management_addresses.contains(&address)
                {
                    management_addresses.push(address);
                }
            }
            found.push(Neighbor {
                management_addresses,
                protocol: LLDP.into(),
                local_port: Some(local_port),
                chassis_id: chassis_id(row[0].as_ref(), row[1].as_ref()),
                port: Some(lldp_port(row, 2, 3, 4)),
                name: row_identifier(row, 5),
            });
        }
        self.close(kinds::NEIGHBOR, LLDP, &found, Some(marker(LLDP)), cut);
    }

    fn cdp(&mut self) {
        let table = self.table(&[
            cdp::ADDRESS_TYPE,
            cdp::ADDRESS,
            cdp::DEVICE_ID,
            cdp::DEVICE_PORT,
        ]);
        let cut = table.cut.or_else(|| unreadable(&table.rows, 2));
        let mut found = Vec::new();
        for (index, row) in &table.rows {
            // The index of a neighbour: the interface index of its local port, and its own index.
            let [interface, _] = index.as_slice() else {
                continue;
            };
            let address = match (&row[0], &row[1]) {
                (Some(kind), Some(address)) => cdp_address(integer(kind), &octets(address)),
                _ => None,
            };
            found.push(Neighbor {
                management_addresses: address.iter().map(IpAddr::to_string).collect(),
                protocol: CDP.into(),
                local_port: Some(Port {
                    id: interface.to_string(),
                    id_type: port_id::INTERFACE_INDEX.into(),
                    ..Port::default()
                }),
                chassis_id: String::new(),
                port: Some(Port {
                    id: row_identifier(row, 3),
                    id_type: port_id::INTERFACE_NAME.into(),
                    ..Port::default()
                }),
                name: row_identifier(row, 2),
            });
        }
        self.close(kinds::NEIGHBOR, CDP, &found, Some(marker(CDP)), cut);
    }
}

/// The one entry of a protocol's empty list, which sets the protocol alone.
fn marker(protocol: &str) -> Neighbor {
    Neighbor {
        protocol: protocol.into(),
        ..Neighbor::default()
    }
}

/// Why a table is not known whole when a row's index has another number of arcs than the MIB
/// gives: the adapter cannot read that row, so the table's list is incomplete.
fn unreadable(rows: &BTreeMap<Vec<u32>, Vec<Option<Value>>>, arcs: usize) -> Option<String> {
    rows.keys()
        .any(|index| index.len() != arcs)
        .then(|| format!("a row whose index does not have the {arcs} arcs the MIB gives"))
}

/// A port of LLDP from the columns of its subtype, its identifier, and its description.
fn lldp_port(row: &[Option<Value>], subtype: usize, id: usize, description: usize) -> Port {
    let subtype = row[subtype].as_ref().map_or(0, integer);
    let id = row[id].as_ref().map(octets).unwrap_or_default();
    let id = match subtype {
        lldp::PORT_MAC => mac_or_hex(&id),
        lldp::PORT_NETWORK_ADDRESS => network_address(&id),
        lldp::PORT_AGENT_CIRCUIT_ID => hex(&id),
        _ => text_or_hex(&id),
    };
    Port {
        id,
        id_type: lldp::port_id_type(subtype).into(),
        description: row_text(row, description),
        number: 0,
    }
}

/// The chassis ID of LLDP by its subtype: a MAC address in its colon form, a network address in
/// its textual form, and any other as text, or in hexadecimal if it is no UTF-8.
fn chassis_id(subtype: Option<&Value>, id: Option<&Value>) -> String {
    let id = id.map(octets).unwrap_or_default();
    match subtype.map_or(0, integer) {
        lldp::CHASSIS_MAC => mac_or_hex(&id),
        lldp::CHASSIS_NETWORK_ADDRESS => network_address(&id),
        _ => text_or_hex(&id),
    }
}

fn mac_or_hex(bytes: &[u8]) -> String {
    let mac = mac(bytes);
    if mac.is_empty() { hex(bytes) } else { mac }
}

/// A network address of LLDP, its family first, in its textual form; in hexadecimal if it is not
/// an IP address.
fn network_address(bytes: &[u8]) -> String {
    bytes
        .split_first()
        .and_then(|(family, address)| ip(u32::from(*family), address))
        .map_or_else(|| hex(bytes), |ip| ip.to_string())
}

/// The management address of the rest of an index of `lldpRemManAddrTable` after the neighbour's:
/// its family, its length, and its octets. The unspecified address is none, by `of_neighbour`.
fn management_address(rest: &[u32]) -> Option<String> {
    let (family, rest) = rest.split_first()?;
    let (length, octets) = rest.split_first()?;
    let octets: Vec<u8> = octets
        .iter()
        .map(|n| u8::try_from(*n).ok())
        .collect::<Option<_>>()?;
    if usize::try_from(*length).ok()? != octets.len() {
        return None;
    }
    of_neighbour(ip(*family, &octets)?).map(|ip| ip.to_string())
}

/// A management address a neighbour announces, unless it is the unspecified address, which names
/// no device and would join every two neighbours that announce it. A loopback address stays, unlike
/// one of a device's own addresses: the devices of the simulator live on `127.0.0.0/8` and announce
/// their neighbours there.
fn of_neighbour(ip: IpAddr) -> Option<IpAddr> {
    (!ip.is_unspecified()).then_some(ip)
}

/// An IP address of an address family of IANA.
fn ip(family: u32, octets: &[u8]) -> Option<IpAddr> {
    match family {
        lldp::FAMILY_IPV4 => Some(IpAddr::V4(Ipv4Addr::from(
            <[u8; 4]>::try_from(octets).ok()?,
        ))),
        lldp::FAMILY_IPV6 => Some(IpAddr::V6(Ipv6Addr::from(
            <[u8; 16]>::try_from(octets).ok()?,
        ))),
        _ => None,
    }
}

/// The address of a CDP neighbour by its `CiscoNetworkProtocol` and its length: IPv4 of 4 octets,
/// IPv6 of 16. The unspecified address is none, by `of_neighbour`.
fn cdp_address(kind: i32, octets: &[u8]) -> Option<IpAddr> {
    let ip = match kind {
        cdp::IP => <[u8; 4]>::try_from(octets).ok().map(IpAddr::from),
        cdp::IPV6 => <[u8; 16]>::try_from(octets).ok().map(IpAddr::from),
        _ => None,
    };
    of_neighbour(ip?)
}
