//! The inventory: derives devices from observations by their identifiers.
//!
//! It reads the observations of a scope into sightings, one per subject and run, assigns them to
//! devices by the identity rules of [`identity`], names each by the identifier it got when it was
//! first seen ([`names`]), and builds each device from its sightings.

mod identity;
mod names;
mod output;
mod sighting;

use core_app::{DeriveInput, Derived, Deriver};

/// The inventory module.
#[derive(Debug, Default, Clone, Copy)]
pub struct Inventory;

impl Deriver for Inventory {
    fn name(&self) -> &'static str {
        "inventory"
    }

    fn derive(&self, input: &DeriveInput) -> Derived {
        let mut read = sighting::read(&input.observations);
        let earlier = names::Earlier::new(&input.earlier.devices, &read.corrections);
        for sighting in &mut read.sightings {
            sighting.devices = earlier.devices_of(sighting);
        }
        let assigned = identity::assign(&read.sightings, &read.corrections);
        Derived {
            devices: output::devices(
                &input.scope,
                &input.observations,
                &read,
                &assigned,
                &earlier,
            ),
            ..Derived::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_model::schema::discovery::reachable::v1::Reachable;
    use core_model::{Identifier, Kind, Observation};
    use prost::Message;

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
            ..DeriveInput::default()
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
