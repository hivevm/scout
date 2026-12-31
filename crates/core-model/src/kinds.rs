//! The observation kinds the core knows by name. A kind not listed here is stored unchanged and
//! derives nothing.
//!
//! The subject of an observation about a device names it by every identifier its source knew when
//! it asked: the address it asked, and the engine ID once the device gave one. The observations of
//! one query share the run of their source, and all but its failures, below, share that subject. An
//! address the device lists of its own goes into `net.address/1`, never into the subject: it
//! recognizes no device.
//!
//! A list, such as the components, interfaces, addresses, or neighbours of a device, is one
//! observation per entry. A list read to its end is complete: each of its observations is marked
//! complete, and it replaces the lists of its subject and kind stored before it. One cut off is
//! incomplete and only adds. The order stored decides which list is the later, and
//! [`lists::in_force`](crate::lists::in_force) selects the lists in force
//! (API-subject-data-ends-after-absence). A complete list with no entries is one complete
//! observation of
//! its kind that names no entry: an empty payload, or, where a list is also kept apart by a field
//! of its payload, such as the protocol of a neighbour, a payload that sets that field alone.
//!
//! The failures of one query are one complete list of `collect.failure/1` under the asked address
//! alone, empty where the query failed in nothing, and each says whether the target answered
//! (API-subject-data-ends-after-absence).

/// An address answered.
pub const REACHABLE: (&str, u32) = ("discovery.reachable", 1);

/// What a device answers about itself as a whole: name, description, object identifier, uptime.
pub const SYSTEM: (&str, u32) = ("inventory.system", 1);

/// One physical part of a device: module, class, model, serial number, firmware.
pub const COMPONENT: (&str, u32) = ("inventory.component", 1);

/// One interface of a device: index, name, type, MAC, speed, and its states.
pub const INTERFACE: (&str, u32) = ("inventory.interface", 1);

/// An IP address a device holds, with its interface.
pub const NET_ADDRESS: (&str, u32) = ("net.address", 1);

/// A merge or a split of devices set by hand.
pub const CORRECTION: (&str, u32) = ("inventory.correction", 1);

/// One neighbour a device reports: the local port it was seen at, the identifiers and the port it
/// announces, and the protocol that reported it. Its ports name their identifier by a type of
/// [`port_id`].
pub const NEIGHBOR: (&str, u32) = ("topology.neighbor", 1);

/// One entry of a device's forwarding table: the MAC address, the interface index and the bridge
/// port it was learned at, its VLAN, and its status, one of [`forwarding_status`]. A table read to
/// its end is a complete list (API-forwarding-and-resolution-entries).
pub const FORWARDING: (&str, u32) = ("topology.forwarding", 1);

/// The statuses of a `topology.forwarding/1` entry.
pub mod forwarding_status {
    /// The device learned the MAC address at the port, and uses it.
    pub const LEARNED: &str = "learned";
    /// The MAC address is one of the device's own.
    pub const SELF: &str = "self";
    /// The entry was set by management.
    pub const STATIC: &str = "static";
    /// The entry is no longer valid, but not yet flushed.
    pub const INVALID: &str = "invalid";
    /// Any other status.
    pub const OTHER: &str = "other";
}

/// One entry of a device's resolution table: the IP address, the MAC address it resolves to, the
/// interface index, and its type, one of [`resolution_type`]. A table read to its end is a complete
/// list (API-forwarding-and-resolution-entries).
pub const RESOLUTION: (&str, u32) = ("net.resolution", 1);

/// The types of a `net.resolution/1` entry.
pub mod resolution_type {
    /// The device resolved the address itself.
    pub const DYNAMIC: &str = "dynamic";
    /// The entry was set by management.
    pub const STATIC: &str = "static";
    /// The address is one of the device's own.
    pub const LOCAL: &str = "local";
    /// The entry is no longer valid, but not yet flushed.
    pub const INVALID: &str = "invalid";
    /// Any other type.
    pub const OTHER: &str = "other";
}

/// One VLAN of a device, a bridge: its number, its name, and its status, one of [`vlan_status`].
/// The VLANs of all tables that list them are one list, complete where each of those tables was
/// read to its end (API-bridge-and-resolution-entries).
pub const VLAN: (&str, u32) = ("inventory.vlan", 1);

/// The statuses of an `inventory.vlan/1` entry.
pub mod vlan_status {
    /// The VLAN is configured on the device, and in force.
    pub const PERMANENT: &str = "permanent";
    /// The VLAN was learned from the network, and is in force.
    pub const DYNAMIC: &str = "dynamic";
    /// The VLAN is configured on the device, but not in force.
    pub const INACTIVE: &str = "inactive";
    /// Any other status.
    pub const OTHER: &str = "other";
}

/// One bridge port of a device, a bridge: its number, its interface index, the VLANs of which it
/// is a tagged and an untagged member, its native VLAN, and its spanning tree state. The bridge
/// ports of all tables that name them are one list, complete where each of those tables was read
/// to its end (API-bridge-and-resolution-entries). [`crate::bridge::trunk`] decides a trunk.
pub const BRIDGE_PORT: (&str, u32) = ("inventory.bridge-port", 1);

/// The spanning tree states of an `inventory.bridge-port/1` entry.
pub mod port_state {
    /// The port is disabled.
    pub const DISABLED: &str = "disabled";
    /// The port discards frames and does not learn.
    pub const BLOCKING: &str = "blocking";
    /// The port prepares to learn, and discards frames.
    pub const LISTENING: &str = "listening";
    /// The port learns addresses, and discards frames.
    pub const LEARNING: &str = "learning";
    /// The port forwards frames.
    pub const FORWARDING: &str = "forwarding";
    /// The bridge found the port malfunctioning.
    pub const BROKEN: &str = "broken";
    /// Any other state.
    pub const OTHER: &str = "other";
}

/// The spanning tree of a device, a bridge: its version, one of [`spanning_tree_version`], its
/// priority, its designated root, its cost and its port toward the root, and that port's
/// interface. It is the one instance the standard tables show, one entry of its list
/// (API-bridge-and-resolution-entries).
pub const SPANNING_TREE: (&str, u32) = ("inventory.spanning-tree", 1);

/// The versions of an `inventory.spanning-tree/1` entry.
pub mod spanning_tree_version {
    /// The protocol of the original spanning tree, of IEEE 802.1D-1998.
    pub const COMPATIBLE: &str = "compatible";
    /// The rapid spanning tree protocol.
    pub const RAPID: &str = "rapid";
    /// Any other version.
    pub const OTHER: &str = "other";
}

/// One port of a device and the aggregate it is attached to, by their interface indexes, with the
/// MAC address of the partner's system. The ports of all tables that name them are one list,
/// complete where each of those tables was read to its end (API-bridge-and-resolution-entries).
pub const AGGREGATE_PORT: (&str, u32) = ("inventory.aggregate-port", 1);

/// A link set by hand between two ends, each a device or a placeholder and a port
/// (ARC-hand-set-links-are-corrections). Its subject holds both ends.
pub const LINK_CORRECTION: (&str, u32) = ("topology.correction", 1);

/// The kinds of a correction by hand: a merge or a split of devices, and a link
/// (ARC-hand-set-links-are-corrections). An observation of one shows no answer, and no end of its
/// subject deletes it (API-subject-data-ends-after-absence §33, §34, §36). Each kind here whose
/// name ends in `.correction` is in it; a test holds that.
pub const BY_HAND: [(&str, u32); 2] = [CORRECTION, LINK_CORRECTION];

/// One failure of a query of a target: the target, the step, the reason, and whether the target
/// answered. The failures of one query are one complete list under the asked address. It is no
/// proof that a device is gone.
pub const FAILURE: (&str, u32) = ("collect.failure", 1);

/// The steps a `collect.failure/1` names that the core tells apart.
pub mod step {
    /// The collector's own client did not open, so the target was not asked: a fault of the server,
    /// not of the target. A run stores nothing of such a query, so it does not count as the
    /// target's silence.
    pub const CLIENT: &str = "client";
}

/// The kinds of identifier the core names.
pub mod identifier {
    /// An address in its textual form, a weak identifier.
    pub const ADDRESS: &str = "address";
    /// The name a device gives itself, a weak identifier.
    pub const NAME: &str = "name";
    /// The engine ID of a device's management agent, in hexadecimal, a strong identifier.
    pub const ENGINE_ID: &str = "engine-id";
    /// A vendor's enterprise number and a serial number of a chassis, as `<enterprise>:<serial>`,
    /// a strong identifier.
    pub const SERIAL: &str = "serial";
    /// The chassis ID a device announces to its neighbours, a medium identifier.
    pub const CHASSIS_ID: &str = "chassis-id";
    /// The base MAC address of a device, six lowercase hexadecimal pairs separated by colons, a
    /// medium identifier.
    pub const MAC: &str = "mac";
    /// A MAC address that a forwarding or a resolution entry names, in the form of [`MAC`], a weak
    /// identifier (API-endpoints-joined-by-one-device §1). It names an endpoint, not the base
    /// MAC address
    /// of a device.
    pub const LEARNED_MAC: &str = "learned-mac";

    /// Whether an identifier of the kind is a MAC address its device holds as its own: a base MAC
    /// address or a chassis ID (API-endpoints-joined-by-one-device §5).
    #[must_use]
    pub fn is_own_mac(kind: &str) -> bool {
        kind == MAC || kind == CHASSIS_ID
    }

    /// How much an identifier says about which device it names.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub enum Strength {
        /// It never merges two devices alone.
        Weak,
        /// It merges unless a strong identifier contradicts.
        Medium,
        /// It merges unless another strong identifier contradicts.
        Strong,
    }

    /// The strength of an identifier of the given kind; an unknown kind is weak.
    #[must_use]
    pub fn strength(kind: &str) -> Strength {
        match kind {
            ENGINE_ID | SERIAL => Strength::Strong,
            CHASSIS_ID | MAC => Strength::Medium,
            _ => Strength::Weak,
        }
    }

    /// An address without its zone: the part before the `%` where that part is an IPv6 address,
    /// else the value as it is. A zone is local to the device that announces the address, so it
    /// names nothing elsewhere.
    fn unzoned(address: &str) -> &str {
        match address.split_once('%') {
            Some((ip, _)) if ip.parse::<std::net::Ipv6Addr>().is_ok() => ip,
            _ => address,
        }
    }

    /// An address in its canonical form: an IPv6 address without its zone, and an IPv4-mapped
    /// address as its IPv4 address. A value that is no IP address stays as it is.
    #[must_use]
    pub fn canonical(address: &str) -> String {
        unzoned(address)
            .parse::<std::net::IpAddr>()
            .map_or_else(|_| address.to_owned(), |ip| ip.to_canonical().to_string())
    }

    /// Whether an address names no device, as an identifier of a neighbour or as an address of a
    /// report in a run (API-neighbours-end-at-their-endpoint §21): in its canonical form, the
    /// unspecified address or a link-local address, in IPv4 and in IPv6, an IPv6 address read
    /// without its zone. A loopback address names its device, and so does a value that is no IP
    /// address.
    #[must_use]
    pub fn names_no_device(address: &str) -> bool {
        match unzoned(address)
            .parse::<std::net::IpAddr>()
            .map(|ip| ip.to_canonical())
        {
            Ok(std::net::IpAddr::V4(ip)) => ip.is_unspecified() || ip.is_link_local(),
            Ok(std::net::IpAddr::V6(ip)) => ip.is_unspecified() || ip.is_unicast_link_local(),
            Err(_) => false,
        }
    }

    /// Whether a MAC address is the virtual address of a router group, which several devices
    /// share, and so names no device as a MAC address or as a chassis ID
    /// (API-neighbours-end-at-their-endpoint §2 and §21): VRRP for IPv4 and IPv6 (RFC 5798
    /// §7.3), HSRP version 1 (RFC 2281 §6.1), and HSRP version 2, `0000.0c9f.f000`–`ffff` for
    /// IPv4 and `0005.73a0.0000`–`0fff` for IPv6 (Cisco, *Configuring HSRP* and *HSRP for IPv6*).
    #[must_use]
    pub fn is_virtual_router_mac(value: &str) -> bool {
        let digits: String = value
            .chars()
            .filter(char::is_ascii_hexdigit)
            .map(|c| c.to_ascii_lowercase())
            .collect();
        digits.len() == 12
            && [
                "00005e0001",
                "00005e0002",
                "00000c07ac",
                "00000c9ff",
                "000573a00",
            ]
            .iter()
            .any(|prefix| digits.starts_with(prefix))
    }

    /// Whether a MAC address that an entry names names no device
    /// (API-endpoints-joined-by-one-device
    /// §2): one that is no six hexadecimal pairs separated by colons, the empty one among them;
    /// the all-zero one; one with the group bit of RFC 7042 §2.1 set, the broadcast address among
    /// them; and a virtual MAC address of a router group, by [`is_virtual_router_mac`].
    #[must_use]
    pub fn mac_names_no_device(mac: &str) -> bool {
        let octets: Option<Vec<u8>> = mac
            .split(':')
            .map(|pair| {
                let hex = pair.len() == 2 && pair.bytes().all(|b| b.is_ascii_hexdigit());
                hex.then(|| u8::from_str_radix(pair, 16).ok()).flatten()
            })
            .collect();
        match octets.as_deref() {
            Some(octets @ [first, _, _, _, _, _]) => {
                octets.iter().all(|&o| o == 0) || first & 1 == 1 || is_virtual_router_mac(mac)
            }
            _ => true,
        }
    }

    /// Whether a device's own list of addresses leaves an address out
    /// (API-neighbours-end-at-their-endpoint §21): the unspecified or a loopback address, in
    /// IPv4 and in IPv6, an IPv4-mapped address read as its IPv4 address. It keeps a link-local
    /// address. It drops no zone, so it reads a value with a zone as no address and keeps it.
    #[must_use]
    pub fn left_out_of_own(address: &str) -> bool {
        address
            .parse::<std::net::IpAddr>()
            .map(|ip| ip.to_canonical())
            .is_ok_and(|ip| ip.is_unspecified() || ip.is_loopback())
    }
}

/// How the identifier of a port in a `topology.neighbor/1` report names the port.
pub mod port_id {
    /// The index of an interface of the device, in decimal.
    pub const INTERFACE_INDEX: &str = "interface-index";
    /// The name of an interface.
    pub const INTERFACE_NAME: &str = "interface-name";
    /// The MAC address of an interface, six lowercase hexadecimal pairs separated by colons.
    pub const MAC: &str = "mac";
    /// A name or number the device assigns locally.
    pub const LOCAL: &str = "local";
    /// The alias of an interface, as `ifAlias` holds it.
    pub const INTERFACE_ALIAS: &str = "interface-alias";
    /// A component of the device that is the port.
    pub const PORT_COMPONENT: &str = "port-component";
    /// A network address of the port, in its textual form if it is an IP address, otherwise in
    /// hexadecimal with its address family first.
    pub const NETWORK_ADDRESS: &str = "network-address";
    /// An agent circuit ID of DHCP's relay agent information, in hexadecimal.
    pub const AGENT_CIRCUIT_ID: &str = "agent-circuit-id";
}

#[cfg(test)]
mod tests {
    use super::identifier::mac_names_no_device;

    // Verifies: API-endpoints-joined-by-one-device
    #[test]
    fn a_mac_address_of_one_unicast_device_names_it_and_no_other_does() {
        assert!(!mac_names_no_device("00:00:5e:00:53:01"));
        assert!(!mac_names_no_device("02:00:5e:00:53:01"));
        for none in [
            "",
            "00:00:00:00:00:00",
            "01:00:5e:00:00:01",
            "ff:ff:ff:ff:ff:ff",
            "00:00:5e:00:01:01",
            "00:00:5e:00:53",
            "00:00:5e:00:53:01:02",
            "00:00:5e:00:53:+1",
            "00-00-5e-00-53-01",
        ] {
            assert!(mac_names_no_device(none), "{none:?}");
        }
    }
}
