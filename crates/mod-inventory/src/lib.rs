//! The inventory: derives devices from observations by their identifiers.
//!
//! So far it knows one rule: an address that answered in a scope is a device, recognized by
//! that address alone, a weak identifier.

use std::collections::BTreeMap;

use core_app::{DeriveInput, Derived, Deriver};
use core_model::kinds::{self, identifier};
use core_model::schema::discovery::reachable::v1::Reachable;
use core_model::{Device, DeviceId, Identifier, Observation};
use prost::Message;

/// The inventory module.
#[derive(Debug, Default, Clone, Copy)]
pub struct Inventory;

impl Deriver for Inventory {
    fn name(&self) -> &'static str {
        "inventory"
    }

    fn derive(&self, input: &DeriveInput) -> Derived {
        let mut devices = BTreeMap::new();
        for address in input.observations.iter().filter_map(reachable_address) {
            let id = DeviceId(format!("{}/{}={address}", input.scope, identifier::ADDRESS));
            devices.entry(id.clone()).or_insert_with(|| Device {
                id,
                scope: input.scope.clone(),
                identifiers: vec![Identifier::of(identifier::ADDRESS, &address)],
            });
        }
        Derived {
            devices: devices.into_values().collect(),
        }
    }
}

/// The address of a `discovery.reachable/1` observation, if it is one and its payload decodes.
fn reachable_address(observation: &Observation) -> Option<String> {
    let kind = observation.kind.as_ref()?;
    if (kind.name.as_str(), kind.version) != kinds::REACHABLE {
        return None;
    }
    let reachable = Reachable::decode(observation.payload.as_slice()).ok()?;
    (!reachable.address.is_empty()).then_some(reachable.address)
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_model::Kind;

    fn observation(kind: Kind, payload: Vec<u8>) -> Observation {
        Observation {
            id: "o".into(),
            scope: "lab".into(),
            kind: Some(kind),
            payload,
            ..Observation::default()
        }
    }

    fn input(observations: Vec<Observation>) -> DeriveInput {
        DeriveInput {
            scope: "lab".into(),
            observations,
        }
    }

    #[test]
    fn an_address_that_answered_is_one_device_recognized_by_it() {
        let payload = Reachable {
            address: "192.0.2.10".into(),
        }
        .encode_to_vec();
        let reachable = observation(Kind::of("discovery.reachable", 1), payload);
        let derived = Inventory.derive(&input(vec![reachable.clone(), reachable]));
        assert_eq!(derived.devices.len(), 1);
        assert_eq!(derived.devices[0].scope, "lab");
        assert_eq!(
            derived.devices[0].identifiers,
            vec![Identifier::of("address", "192.0.2.10")]
        );
    }

    #[test]
    fn another_kind_or_version_derives_nothing() {
        let payload = Reachable {
            address: "192.0.2.10".into(),
        }
        .encode_to_vec();
        let later = observation(Kind::of("discovery.reachable", 2), payload.clone());
        let unknown = observation(Kind::of("vendor.unknown", 1), payload);
        assert!(
            Inventory
                .derive(&input(vec![later, unknown]))
                .devices
                .is_empty()
        );
    }

    #[test]
    fn a_payload_that_does_not_decode_derives_nothing() {
        let broken = observation(Kind::of("discovery.reachable", 1), vec![0x0a, 0xff]);
        assert!(Inventory.derive(&input(vec![broken])).devices.is_empty());
    }
}
