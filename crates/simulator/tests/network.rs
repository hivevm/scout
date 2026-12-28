//! The tables of the generated network: each device with endpoints serves a forwarding and a
//! resolution table made from the seed, and a device without endpoints serves neither.
//!
//! The identifiers of the tables are written out here from their MIBs, so that the tests share no
//! constant with the agents that serve them.

use std::collections::BTreeSet;
use std::net::Ipv4Addr;

use adapter_snmp::simulator::Objects;

const FIRST: Ipv4Addr = Ipv4Addr::new(127, 0, 0, 1);

/// `dot1dBridge` of BRIDGE-MIB, RFC 4188, `1.3.6.1.2.1.17`, Q-BRIDGE-MIB within it.
const BRIDGE: &[u32] = &[1, 3, 6, 1, 2, 1, 17];
/// `ipNetToPhysicalTable` of IP-MIB, RFC 4293, `1.3.6.1.2.1.4.35`.
const NET_TO_PHYSICAL: &[u32] = &[1, 3, 6, 1, 2, 1, 4, 35];
/// `ipNetToMediaTable` of IP-MIB, `1.3.6.1.2.1.4.22`.
const NET_TO_MEDIA: &[u32] = &[1, 3, 6, 1, 2, 1, 4, 22];

/// The objects of each device of the network under the prefix.
fn under(objects: &[(Ipv4Addr, Objects)], prefix: &[u32]) -> Vec<Objects> {
    objects
        .iter()
        .map(|(_, o)| {
            o.iter()
                .filter(|(oid, _)| oid.starts_with(prefix))
                .map(|(oid, value)| (oid.clone(), value.clone()))
                .collect()
        })
        .collect()
}

/// The IPv4 addresses of the resolution tables of the network, the last four sub-identifiers of
/// each index of `ipNetToPhysicalTable`.
fn resolved(objects: &[(Ipv4Addr, Objects)]) -> BTreeSet<Vec<u32>> {
    under(objects, NET_TO_PHYSICAL)
        .iter()
        .flat_map(|t| t.keys().map(|oid| oid[oid.len() - 4..].to_vec()))
        .collect()
}

// Verifies: G-9 G-10 API-forwarding-and-resolution-entries
/// Two networks of one seed serve the same tables, each device a forwarding and a resolution table;
/// another seed serves other ones, which resolve other addresses.
#[test]
fn the_same_seed_gives_the_same_tables() {
    let one = simulator::network(6, FIRST, 7, 2).unwrap().objects();
    let two = simulator::network(6, FIRST, 7, 2).unwrap().objects();
    let other = simulator::network(6, FIRST, 8, 2).unwrap().objects();
    for prefix in [BRIDGE, NET_TO_PHYSICAL] {
        let tables = under(&one, prefix);
        assert!(tables.iter().all(|t| !t.is_empty()), "{prefix:?}");
        assert_eq!(tables, under(&two, prefix), "{prefix:?}");
        assert_ne!(tables, under(&other, prefix), "{prefix:?}");
    }
    assert_eq!(resolved(&one).len(), 12);
    assert_ne!(resolved(&one), resolved(&other));
}

// Verifies: G-9 G-10 API-forwarding-and-resolution-entries
/// A network of no endpoints serves no forwarding and no resolution table, at any device.
#[test]
fn no_endpoints_serve_no_tables() {
    let objects = simulator::network(6, FIRST, 7, 0).unwrap().objects();
    assert_eq!(objects.len(), 6);
    for prefix in [BRIDGE, NET_TO_PHYSICAL, NET_TO_MEDIA] {
        assert!(
            under(&objects, prefix).iter().all(Objects::is_empty),
            "{prefix:?}"
        );
    }
}
