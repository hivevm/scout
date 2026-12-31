//! The objects the adapter reads, each with the MIB and the RFC that define it.

/// SNMPv2-MIB, RFC 3418, the system group `1.3.6.1.2.1.1`.
pub(crate) mod system {
    pub const DESCR: &[u32] = &[1, 3, 6, 1, 2, 1, 1, 1, 0];
    pub const OBJECT_ID: &[u32] = &[1, 3, 6, 1, 2, 1, 1, 2, 0];
    pub const UP_TIME: &[u32] = &[1, 3, 6, 1, 2, 1, 1, 3, 0];
    pub const NAME: &[u32] = &[1, 3, 6, 1, 2, 1, 1, 5, 0];
    pub const SERVICES: &[u32] = &[1, 3, 6, 1, 2, 1, 1, 7, 0];
}

/// SNMP-FRAMEWORK-MIB, RFC 3411: `snmpEngineID.0`.
pub(crate) const ENGINE_ID: &[u32] = &[1, 3, 6, 1, 6, 3, 10, 2, 1, 1, 0];

/// ENTITY-MIB, RFC 6933, the columns of `entPhysicalEntry` `1.3.6.1.2.1.47.1.1.1.1`.
pub(crate) mod entity {
    pub const CLASS: &[u32] = &[1, 3, 6, 1, 2, 1, 47, 1, 1, 1, 1, 5];
    pub const NAME: &[u32] = &[1, 3, 6, 1, 2, 1, 47, 1, 1, 1, 1, 7];
    pub const FIRMWARE_REV: &[u32] = &[1, 3, 6, 1, 2, 1, 47, 1, 1, 1, 1, 9];
    pub const SERIAL_NUM: &[u32] = &[1, 3, 6, 1, 2, 1, 47, 1, 1, 1, 1, 11];
    pub const MODEL_NAME: &[u32] = &[1, 3, 6, 1, 2, 1, 47, 1, 1, 1, 1, 13];

    /// The names of `PhysicalClass` of RFC 6933, by their number.
    pub fn class(number: i32) -> &'static str {
        match number {
            1 => "other",
            3 => "chassis",
            4 => "backplane",
            5 => "container",
            6 => "power-supply",
            7 => "fan",
            8 => "sensor",
            9 => "module",
            10 => "port",
            11 => "stack",
            12 => "cpu",
            13 => "energy-object",
            14 => "battery",
            15 => "storage-drive",
            _ => "unknown",
        }
    }
}

/// IF-MIB, RFC 2863: the columns of `ifEntry` `1.3.6.1.2.1.2.2.1` and `ifXEntry`
/// `1.3.6.1.2.1.31.1.1.1`.
pub(crate) mod interfaces {
    pub const DESCR: &[u32] = &[1, 3, 6, 1, 2, 1, 2, 2, 1, 2];
    pub const TYPE: &[u32] = &[1, 3, 6, 1, 2, 1, 2, 2, 1, 3];
    pub const SPEED: &[u32] = &[1, 3, 6, 1, 2, 1, 2, 2, 1, 5];
    pub const PHYS_ADDRESS: &[u32] = &[1, 3, 6, 1, 2, 1, 2, 2, 1, 6];
    pub const ADMIN_STATUS: &[u32] = &[1, 3, 6, 1, 2, 1, 2, 2, 1, 7];
    pub const OPER_STATUS: &[u32] = &[1, 3, 6, 1, 2, 1, 2, 2, 1, 8];
    pub const NAME: &[u32] = &[1, 3, 6, 1, 2, 1, 31, 1, 1, 1, 1];
    pub const HIGH_SPEED: &[u32] = &[1, 3, 6, 1, 2, 1, 31, 1, 1, 1, 15];
    pub const ALIAS: &[u32] = &[1, 3, 6, 1, 2, 1, 31, 1, 1, 1, 18];

    /// The value of `ifSpeed` that says the speed is larger than it holds; `ifHighSpeed` tells it
    /// in millions of bits per second then.
    pub const SPEED_OVERFLOW: u32 = u32::MAX;

    /// The names of `ifAdminStatus` and `ifOperStatus`, by their number.
    pub fn status(number: i32) -> &'static str {
        match number {
            1 => "up",
            2 => "down",
            3 => "testing",
            5 => "dormant",
            6 => "not-present",
            7 => "lower-layer-down",
            _ => "unknown",
        }
    }
}

/// IP-MIB, RFC 4293: the columns of `ipAddressEntry` `1.3.6.1.2.1.4.34.1`, and of the deprecated
/// `ipAddrEntry` `1.3.6.1.2.1.4.20.1`, which devices without the first still serve.
pub(crate) mod addresses {
    pub const IF_INDEX: &[u32] = &[1, 3, 6, 1, 2, 1, 4, 34, 1, 3];
    pub const PREFIX: &[u32] = &[1, 3, 6, 1, 2, 1, 4, 34, 1, 5];
    pub const LEGACY_IF_INDEX: &[u32] = &[1, 3, 6, 1, 2, 1, 4, 20, 1, 2];
    pub const LEGACY_NET_MASK: &[u32] = &[1, 3, 6, 1, 2, 1, 4, 20, 1, 3];

    /// `InetAddressType` of RFC 4001: IPv4 and IPv6, and each with a zone index of four octets
    /// after the address, which the resolution table gives too.
    pub const IPV4: u32 = 1;
    pub const IPV6: u32 = 2;
    pub const IPV4Z: u32 = 3;
    pub const IPV6Z: u32 = 4;
}

/// LLDP-MIB of IEEE 802.1AB-2005, revision 200505060000Z, `lldpMIB` `1.0.8802.1.1.2`: the
/// columns of `lldpLocPortEntry` `1.0.8802.1.1.2.1.3.7.1`, of `lldpRemEntry`
/// `1.0.8802.1.1.2.1.4.1.1`, and of `lldpRemManAddrEntry` `1.0.8802.1.1.2.1.4.2.1`.
pub(crate) mod lldp {
    pub const LOC_PORT_ID_SUBTYPE: &[u32] = &[1, 0, 8802, 1, 1, 2, 1, 3, 7, 1, 2];
    pub const LOC_PORT_ID: &[u32] = &[1, 0, 8802, 1, 1, 2, 1, 3, 7, 1, 3];
    pub const LOC_PORT_DESC: &[u32] = &[1, 0, 8802, 1, 1, 2, 1, 3, 7, 1, 4];
    pub const REM_CHASSIS_ID_SUBTYPE: &[u32] = &[1, 0, 8802, 1, 1, 2, 1, 4, 1, 1, 4];
    pub const REM_CHASSIS_ID: &[u32] = &[1, 0, 8802, 1, 1, 2, 1, 4, 1, 1, 5];
    pub const REM_PORT_ID_SUBTYPE: &[u32] = &[1, 0, 8802, 1, 1, 2, 1, 4, 1, 1, 6];
    pub const REM_PORT_ID: &[u32] = &[1, 0, 8802, 1, 1, 2, 1, 4, 1, 1, 7];
    pub const REM_PORT_DESC: &[u32] = &[1, 0, 8802, 1, 1, 2, 1, 4, 1, 1, 8];
    pub const REM_SYS_NAME: &[u32] = &[1, 0, 8802, 1, 1, 2, 1, 4, 1, 1, 9];
    /// `lldpRemManAddrIfSubtype`, the first column of the table that its index does not hold;
    /// the adapter reads the management address from the index.
    pub const REM_MAN_ADDR_IF_SUBTYPE: &[u32] = &[1, 0, 8802, 1, 1, 2, 1, 4, 2, 1, 3];

    /// `LldpChassisIdSubtype`: the chassis ID is a MAC address, or a network address.
    pub const CHASSIS_MAC: i32 = 4;
    pub const CHASSIS_NETWORK_ADDRESS: i32 = 5;

    /// `LldpPortIdSubtype`: what the port ID names.
    pub const PORT_INTERFACE_ALIAS: i32 = 1;
    pub const PORT_COMPONENT: i32 = 2;
    pub const PORT_MAC: i32 = 3;
    pub const PORT_NETWORK_ADDRESS: i32 = 4;
    pub const PORT_INTERFACE_NAME: i32 = 5;
    pub const PORT_AGENT_CIRCUIT_ID: i32 = 6;
    pub const PORT_LOCAL: i32 = 7;

    /// The type of the port ID of an `LldpPortIdSubtype` as `topology.neighbor/1` names it.
    pub fn port_id_type(subtype: i32) -> &'static str {
        use core_model::kinds::port_id;
        match subtype {
            PORT_INTERFACE_ALIAS => port_id::INTERFACE_ALIAS,
            PORT_COMPONENT => port_id::PORT_COMPONENT,
            PORT_MAC => port_id::MAC,
            PORT_NETWORK_ADDRESS => port_id::NETWORK_ADDRESS,
            PORT_INTERFACE_NAME => port_id::INTERFACE_NAME,
            PORT_AGENT_CIRCUIT_ID => port_id::AGENT_CIRCUIT_ID,
            PORT_LOCAL => port_id::LOCAL,
            _ => "",
        }
    }

    /// The `AddressFamilyNumbers` of IANA that a network address of LLDP begins with, and that a
    /// management address is typed by: IPv4 and IPv6.
    pub const FAMILY_IPV4: u32 = 1;
    pub const FAMILY_IPV6: u32 = 2;
}

/// CISCO-CDP-MIB of Cisco's MIB documentation, revision 200503210000Z, `ciscoCdpMIB`
/// `1.3.6.1.4.1.9.9.23`: the columns of `cdpCacheEntry` `1.3.6.1.4.1.9.9.23.1.2.1.1`, indexed by
/// `cdpCacheIfIndex`, the interface index of the local port, and `cdpCacheDeviceIndex`.
pub(crate) mod cdp {
    pub const ADDRESS_TYPE: &[u32] = &[1, 3, 6, 1, 4, 1, 9, 9, 23, 1, 2, 1, 1, 3];
    pub const ADDRESS: &[u32] = &[1, 3, 6, 1, 4, 1, 9, 9, 23, 1, 2, 1, 1, 4];
    pub const DEVICE_ID: &[u32] = &[1, 3, 6, 1, 4, 1, 9, 9, 23, 1, 2, 1, 1, 6];
    pub const DEVICE_PORT: &[u32] = &[1, 3, 6, 1, 4, 1, 9, 9, 23, 1, 2, 1, 1, 7];

    /// `CiscoNetworkProtocol` of CISCO-TC, revision 201506090000Z: IPv4 of 4 octets, IPv6 of 16.
    pub const IP: i32 = 1;
    pub const IPV6: i32 = 20;
}

/// BRIDGE-MIB, RFC 4188, `dot1dBridge` `1.3.6.1.2.1.17`: the column of `dot1dBasePortEntry`
/// `1.3.6.1.2.1.17.1.4.1`, indexed by `dot1dBasePort`, and those of `dot1dTpFdbEntry`
/// `1.3.6.1.2.1.17.4.3.1`, indexed by `dot1dTpFdbAddress`, the six octets of a MAC address.
pub(crate) mod bridge {
    pub const BASE_PORT_IF_INDEX: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 1, 4, 1, 2];
    pub const TP_FDB_PORT: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 4, 3, 1, 2];
    pub const TP_FDB_STATUS: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 4, 3, 1, 3];

    /// The status of `topology.forwarding/1` for a `dot1dTpFdbStatus`, and for a
    /// `dot1qTpFdbStatus` of the same values: learned(3), self(4), mgmt(5) as `static`,
    /// invalid(2), and every other value as `other`.
    pub fn status(number: i32) -> &'static str {
        use core_model::kinds::forwarding_status;
        match number {
            2 => forwarding_status::INVALID,
            3 => forwarding_status::LEARNED,
            4 => forwarding_status::SELF,
            5 => forwarding_status::STATIC,
            _ => forwarding_status::OTHER,
        }
    }
}

/// BRIDGE-MIB, RFC 4188, `dot1dStp` `{ dot1dBridge 2 }` `1.3.6.1.2.1.17.2`: the scalars
/// `dot1dStpPriority`, `dot1dStpDesignatedRoot`, a `BridgeId` of eight octets, the priority in the
/// first two in network byte order and a MAC address in the last six, `dot1dStpRootCost`, and
/// `dot1dStpRootPort`, a bridge port; and the column `dot1dStpPortState` of `dot1dStpPortEntry`
/// `1.3.6.1.2.1.17.2.15.1`, indexed by `dot1dStpPort`, the bridge port. RSTP-MIB, RFC 4318, adds
/// the scalar `dot1dStpVersion` `{ dot1dStp 16 }` to the group.
pub(crate) mod stp {
    pub const PRIORITY: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 2, 2, 0];
    pub const DESIGNATED_ROOT: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 2, 5, 0];
    pub const ROOT_COST: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 2, 6, 0];
    pub const ROOT_PORT: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 2, 7, 0];
    pub const PORT_STATE: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 2, 15, 1, 3];
    pub const VERSION: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 2, 16, 0];

    /// The state of `inventory.bridge-port/1` for a `dot1dStpPortState`: disabled(1),
    /// blocking(2), listening(3), learning(4), forwarding(5), broken(6), and every other value as
    /// `other`.
    pub fn port_state(number: i32) -> &'static str {
        use core_model::kinds::port_state;
        match number {
            1 => port_state::DISABLED,
            2 => port_state::BLOCKING,
            3 => port_state::LISTENING,
            4 => port_state::LEARNING,
            5 => port_state::FORWARDING,
            6 => port_state::BROKEN,
            _ => port_state::OTHER,
        }
    }

    /// The version of `inventory.spanning-tree/1` for a `dot1dStpVersion`: stpCompatible(0) as
    /// `compatible`, rstp(2) as `rapid`, and every other value as `other`.
    pub fn version(number: i32) -> &'static str {
        use core_model::kinds::spanning_tree_version;
        match number {
            0 => spanning_tree_version::COMPATIBLE,
            2 => spanning_tree_version::RAPID,
            _ => spanning_tree_version::OTHER,
        }
    }
}

/// Q-BRIDGE-MIB, RFC 4363, `qBridgeMIB` `{ dot1dBridge 7 }` `1.3.6.1.2.1.17.7`: the columns of
/// `dot1qTpFdbEntry` `1.3.6.1.2.1.17.7.1.2.2.1`, indexed by `dot1qFdbId` and `dot1qTpFdbAddress`,
/// the filtering database and the six octets of a MAC address, with the statuses of
/// [`bridge::status`]; and the column `dot1qVlanFdbId` of `dot1qVlanCurrentEntry`
/// `1.3.6.1.2.1.17.7.1.4.2.1`, indexed by the `TimeFilter` `dot1qVlanTimeMark` and
/// `dot1qVlanIndex`, which maps each VLAN to its filtering database, and its column
/// `dot1qVlanStatus`, and its port lists `dot1qVlanCurrentEgressPorts` and
/// `dot1qVlanCurrentUntaggedPorts`; the columns `dot1qVlanStaticName`,
/// `dot1qVlanStaticEgressPorts`, and `dot1qVlanStaticUntaggedPorts` of `dot1qVlanStaticEntry`
/// `1.3.6.1.2.1.17.7.1.4.3.1`, indexed by `dot1qVlanIndex`; and the column `dot1qPvid` of
/// `dot1qPortVlanEntry` `1.3.6.1.2.1.17.7.1.4.5.1`, which augments `dot1dBasePortEntry` and so is
/// indexed by `dot1dBasePort`.
pub(crate) mod q_bridge {
    pub const TP_FDB_PORT: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 7, 1, 2, 2, 1, 2];
    pub const TP_FDB_STATUS: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 7, 1, 2, 2, 1, 3];
    pub const VLAN_FDB_ID: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 7, 1, 4, 2, 1, 3];
    pub const VLAN_STATUS: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 7, 1, 4, 2, 1, 6];
    pub const VLAN_CURRENT_EGRESS_PORTS: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 7, 1, 4, 2, 1, 4];
    pub const VLAN_CURRENT_UNTAGGED_PORTS: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 7, 1, 4, 2, 1, 5];
    pub const VLAN_STATIC_NAME: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 7, 1, 4, 3, 1, 1];
    pub const VLAN_STATIC_EGRESS_PORTS: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 7, 1, 4, 3, 1, 2];
    pub const VLAN_STATIC_UNTAGGED_PORTS: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 7, 1, 4, 3, 1, 4];
    pub const PVID: &[u32] = &[1, 3, 6, 1, 2, 1, 17, 7, 1, 4, 5, 1, 1];

    /// The status of `inventory.vlan/1` for a `dot1qVlanStatus`: other(1), permanent(2),
    /// dynamicGvrp(3) as `dynamic`, and every other value as `other`.
    pub fn vlan_status(number: i32) -> &'static str {
        use core_model::kinds::vlan_status;
        match number {
            2 => vlan_status::PERMANENT,
            3 => vlan_status::DYNAMIC,
            _ => vlan_status::OTHER,
        }
    }
}

/// IEEE8023-LAG-MIB of IEEE 802.3ad, `lagMIB` `1.2.840.10006.300.43`: the columns
/// `dot3adAggPortPartnerOperSystemID`, a `MacAddress`, and `dot3adAggPortAttachedAggID`, an
/// `InterfaceIndex`, of `dot3adAggPortEntry` `1.2.840.10006.300.43.1.2.1.1`, indexed by
/// `dot3adAggPortIndex`, the interface index of the port.
pub(crate) mod lag {
    pub const PARTNER_OPER_SYSTEM_ID: &[u32] = &[1, 2, 840, 10_006, 300, 43, 1, 2, 1, 1, 9];
    pub const ATTACHED_AGG_ID: &[u32] = &[1, 2, 840, 10_006, 300, 43, 1, 2, 1, 1, 13];
}

/// IF-MIB, RFC 2863: the column `ifStackStatus` of `ifStackEntry` `1.3.6.1.2.1.31.1.2.1`, indexed
/// by `ifStackHigherLayer` and `ifStackLowerLayer`, each an interface index or 0 for none; and
/// `ieee8023adLag(161)` of IANA's `IANAifType`, the type of an aggregate's interface.
pub(crate) mod stack {
    pub const STATUS: &[u32] = &[1, 3, 6, 1, 2, 1, 31, 1, 2, 1, 3];
    pub const IEEE8023AD_LAG: u32 = 161;
}

/// IP-MIB, RFC 4293: the columns `ipNetToPhysicalPhysAddress` and `ipNetToPhysicalType` of
/// `ipNetToPhysicalEntry` `1.3.6.1.2.1.4.35.1`, indexed by `ipNetToPhysicalIfIndex`,
/// `ipNetToPhysicalNetAddressType`, and `ipNetToPhysicalNetAddress`, an `InetAddress` given by its
/// length and its octets; and `ipNetToMediaPhysAddress` and `ipNetToMediaType` of the deprecated
/// `ipNetToMediaEntry` `1.3.6.1.2.1.4.22.1`, indexed by `ipNetToMediaIfIndex` and the four octets
/// of `ipNetToMediaNetAddress`.
pub(crate) mod resolution {
    pub const PHYSICAL_PHYS_ADDRESS: &[u32] = &[1, 3, 6, 1, 2, 1, 4, 35, 1, 4];
    pub const PHYSICAL_TYPE: &[u32] = &[1, 3, 6, 1, 2, 1, 4, 35, 1, 6];
    pub const MEDIA_PHYS_ADDRESS: &[u32] = &[1, 3, 6, 1, 2, 1, 4, 22, 1, 2];
    pub const MEDIA_TYPE: &[u32] = &[1, 3, 6, 1, 2, 1, 4, 22, 1, 4];

    /// The type of `net.resolution/1` for an `ipNetToPhysicalType` or an `ipNetToMediaType`:
    /// other(1), invalid(2), dynamic(3), static(4), local(5), and every other value as `other`.
    /// The media table names no local(5); a 5 there is sent as `local` all the same.
    pub fn kind(number: i32) -> &'static str {
        use core_model::kinds::resolution_type;
        match number {
            2 => resolution_type::INVALID,
            3 => resolution_type::DYNAMIC,
            4 => resolution_type::STATIC,
            5 => resolution_type::LOCAL,
            _ => resolution_type::OTHER,
        }
    }
}
