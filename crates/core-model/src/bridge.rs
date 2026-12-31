//! The concepts of a bridge that the core decides from its bridge ports: a trunk and its native
//! VLAN (API-bridge-and-resolution-entries §33).

use crate::schema::inventory::bridge_port::v1::BridgePort;

/// The native VLAN of the bridge port where it is a trunk, a tagged member of at least one VLAN;
/// `None` where it is no trunk. The native VLAN is the port's PVID, 0 where it is not known.
#[must_use]
pub fn trunk(port: &BridgePort) -> Option<u32> {
    (!port.tagged.is_empty()).then_some(port.native_vlan)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Verifies: API-bridge-and-resolution-entries G-11
    #[test]
    fn a_port_tagged_in_a_vlan_is_a_trunk_with_its_pvid_and_one_untagged_alone_is_none() {
        let tagged = BridgePort {
            bridge_port: 4,
            tagged: vec![20],
            untagged: vec![10],
            native_vlan: 10,
            ..BridgePort::default()
        };
        assert_eq!(trunk(&tagged), Some(10));
        // The native VLAN is the PVID, not the VLAN of which the port is an untagged member.
        let elsewhere = BridgePort {
            native_vlan: 30,
            ..tagged.clone()
        };
        assert_eq!(trunk(&elsewhere), Some(30));
        let access = BridgePort {
            bridge_port: 1,
            untagged: vec![10],
            native_vlan: 10,
            ..BridgePort::default()
        };
        assert_eq!(trunk(&access), None);
    }
}
