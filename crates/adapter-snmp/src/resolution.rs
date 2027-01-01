//! The resolution table a device gives by IP-MIB, IPv4 and IPv6, each entry a `net.resolution/1`
//! observation (API-bridge-and-resolution-entries).
//!
//! The reader reads `ipNetToPhysicalTable`, and also the deprecated `ipNetToMediaTable` where the
//! first holds no IPv4 row, which an agent of IP-MIB before RFC 4293 serves alone. The tables read
//! to their end are a complete list. Read to their end with no rows, as of a device that gives
//! neither, they are one complete observation with an empty payload.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use core_model::kinds;
use core_model::schema::net::resolution::v1::Resolution;
use proto_snmp::Value;

use crate::mib::addresses::{IPV4, IPV4Z, IPV6, IPV6Z};
use crate::mib::resolution as mib;
use crate::read::{Query, integer, mac, octets};

/// The step of a query a failure names.
pub(crate) const STEP: &str = "resolution";

impl Query<'_> {
    pub(crate) fn resolution(&mut self) {
        let physical = self.table(&[mib::PHYSICAL_PHYS_ADDRESS, mib::PHYSICAL_TYPE]);
        let mut cut = physical.cut;
        let mut found = Vec::new();
        let mut ipv4 = false;
        for (index, row) in &physical.rows {
            // An index of fewer than three arcs holds no address: its row names nothing.
            let [interface, address_type, length, ref arcs @ ..] = index[..] else {
                continue;
            };
            let address = inet_address(address_type, length, arcs);
            ipv4 |= matches!(address, Some(IpAddr::V4(_)));
            let address = address.map(|a| a.to_string()).unwrap_or_default();
            found.push(entry(interface, address, row));
        }
        if !ipv4 {
            let media = self.table(&[mib::MEDIA_PHYS_ADDRESS, mib::MEDIA_TYPE]);
            cut = cut.or(media.cut);
            for (index, row) in &media.rows {
                let Some((interface, address)) = index.split_first() else {
                    continue;
                };
                let address = octets_of(address)
                    .and_then(|octets| <[u8; 4]>::try_from(octets).ok())
                    .map(|octets| Ipv4Addr::from(octets).to_string())
                    .unwrap_or_default();
                found.push(entry(*interface, address, row));
            }
        }
        let empty = Some(Resolution::default());
        self.close(kinds::RESOLUTION, STEP, &found, empty, cut);
    }
}

/// The entry of a row of either table: its physical address stands in the row's first column,
/// its type in the second.
fn entry(interface_index: u32, address: String, row: &[Option<Value>]) -> Resolution {
    Resolution {
        address,
        mac: row[0].as_ref().map(|v| mac(&octets(v))).unwrap_or_default(),
        interface_index,
        r#type: mib::kind(row[1].as_ref().map_or(0, integer)).into(),
    }
}

/// The arcs of an index as octets; none where an arc is no octet.
fn octets_of(arcs: &[u32]) -> Option<Vec<u8>> {
    arcs.iter().map(|n| u8::try_from(*n).ok()).collect()
}

/// The `InetAddress` of the type that an index of `ipNetToPhysicalTable` gives by its length and
/// its arcs, its zone dropped (RFC 4001: a zone index is four octets after the address). None
/// where the arcs are not as many as the length says, where an arc is no octet, or where the
/// octets are neither an IPv4 nor an IPv6 address of their length.
fn inet_address(address_type: u32, length: u32, arcs: &[u32]) -> Option<IpAddr> {
    if usize::try_from(length).ok()? != arcs.len() {
        return None;
    }
    let octets = octets_of(arcs)?;
    match (address_type, octets.len()) {
        (IPV4, 4) | (IPV4Z, 8) => <[u8; 4]>::try_from(&octets[..4])
            .ok()
            .map(|o| Ipv4Addr::from(o).into()),
        (IPV6, 16) | (IPV6Z, 20) => <[u8; 16]>::try_from(&octets[..16])
            .ok()
            .map(|o| Ipv6Addr::from(o).into()),
        _ => None,
    }
}
