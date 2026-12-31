use std::collections::HashMap;

use crate::Identifier;
use crate::kinds::identifier;
use crate::schema::inventory::aggregate_port::v1::AggregatePort;
use crate::schema::inventory::bridge_port::v1::BridgePort;
use crate::schema::inventory::component::v1::Component;
use crate::schema::inventory::interface::v1::Interface;
use crate::schema::inventory::spanning_tree::v1::SpanningTree;
use crate::schema::inventory::vlan::v1::Vlan;

/// The identifier of a derived device. A device gets it when it is first seen and keeps it
/// (API-subject-data-ends-after-absence): when it gains a stronger identifier, when a stack
/// gains a unit, and when another device is merged into it, whose identifier becomes an alias.
///
/// The inventory derives a new one from its scope and its best strong or medium identifier, an
/// engine ID first, then a serial number, a chassis ID, and a MAC address; or, known by weak
/// identifiers alone, from the first address it was asked at, or else the first identifier of its
/// subject, and its object identifier where known.
/// One already handed out is told apart by `~2`, `~3`, and so on.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DeviceId(pub String);

/// A device as the domain modules derive it from observations.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Device {
    /// Its identifier.
    pub id: DeviceId,
    /// The identifiers of the devices merged into it, by which it is found as well.
    pub aliases: Vec<Alias>,
    /// When it was first seen, in milliseconds since the Unix epoch: the earliest of the sightings
    /// it rests on and of the times first seen of the devices whose identifiers it holds. It
    /// outlasts the pruning of the observations it was founded on; 0 where a store of an earlier
    /// version did not keep it.
    pub first_seen_ms: i64,
    /// The scope it was observed in.
    pub scope: String,
    /// What it is recognized by: its strong and medium identifiers, its name, and the addresses it
    /// was asked at and holds.
    pub identifiers: Vec<Identifier>,
    /// The name of its vendor as its source names it, else the enterprise number of its vendor from
    /// its object identifier; empty if unknown.
    pub vendor: String,
    /// Its model, as its first chassis names it, else as its system answer names it; empty if
    /// unknown.
    pub model: String,
    /// What it does, from the layers it serves: `router`, `switch`, or empty if unknown.
    pub device_type: String,
    /// The serial numbers of its chassis, one per unit of a stack.
    pub serial_numbers: Vec<String>,
    /// The firmware its components report.
    pub firmware: Vec<String>,
    /// Its physical parts.
    pub components: Vec<Component>,
    /// Its interfaces, by index.
    pub interfaces: Vec<Interface>,
    /// Its VLANs, by number: the entries in force of the VLAN lists of its subjects, as its
    /// interfaces are (API-bridge-and-resolution-entries §32).
    pub vlans: Vec<Vlan>,
    /// Its bridge ports, by number: the entries in force of the bridge port lists of its subjects,
    /// as its interfaces are (API-bridge-and-resolution-entries §32). Whether one is a trunk is
    /// [`crate::bridge::trunk`] of it.
    pub bridge_ports: Vec<BridgePort>,
    /// Its aggregates, by the aggregate's interface index: the ports in force of the aggregate port
    /// lists of its subjects, as its interfaces are, grouped by the aggregate each is attached to.
    /// A port attached to none belongs to no aggregate (API-bridge-and-resolution-entries §32).
    pub aggregates: Vec<Aggregate>,
    /// Its spanning tree: the entry in force of the spanning tree lists of its subjects, as its
    /// interfaces are; none where no list in force names one (API-bridge-and-resolution-entries
    /// §32).
    pub spanning_tree: Option<SpanningTree>,
    /// The addresses it holds now: each address it was asked at that no other device was asked at
    /// later, and the addresses its latest answer lists of its own, as it lists them. A listed
    /// address recognizes no device, so several devices may list it. Its own list leaves out the
    /// unspecified and loopback addresses, their IPv4-mapped forms included, but not an address it
    /// was asked at (API-neighbours-end-at-their-endpoint §21).
    pub addresses: Vec<String>,
    /// The addresses that the resolution entries in force resolve to its MAC addresses, apart from
    /// the addresses it holds, by address and then MAC address. Such an address recognizes no
    /// device, and one outside the allowed ranges is listed too
    /// (API-endpoints-joined-by-one-device §9).
    pub resolved: Vec<Resolved>,
    /// Every address it was asked at.
    pub address_history: Vec<AddressSeen>,
    /// The observations it rests on.
    pub evidence: Vec<String>,
    /// How it came to be one device out of several sightings.
    pub merges: Vec<Merge>,
    /// The devices it shares an identifier with but was not merged with.
    pub conflicts: Vec<Conflict>,
}

/// The identifier of a device merged into another, by which the other is found as well. It keeps
/// the evidence it came with, so that a split by hand hands it back to that side.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Alias {
    /// The identifier.
    pub id: DeviceId,
    /// When the device merged was first seen, in milliseconds since the Unix epoch.
    pub first_seen_ms: i64,
    /// The observations of the side it came with, as the merged device holds them now.
    pub evidence: Vec<String>,
}

/// An aggregate of a device: the ports attached to one aggregate, a link aggregation group.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Aggregate {
    /// The interface index of the aggregate.
    pub index: u32,
    /// Its member ports, by interface index, each with the partner system it names.
    pub ports: Vec<AggregatePort>,
}

/// An address that resolution entries resolve to a MAC address of a device.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Resolved {
    /// The address.
    pub address: String,
    /// The MAC address of the device it resolves to.
    pub mac: String,
    /// The resolution entries in force that resolve it so.
    pub evidence: Vec<String>,
}

/// An address a device was seen at, and when.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AddressSeen {
    /// The address.
    pub address: String,
    /// When it was first seen there, in milliseconds since the Unix epoch.
    pub first_seen_ms: i64,
    /// When it was last seen there.
    pub last_seen_ms: i64,
}

/// One merge: what the device held before, what joined it, and the identifier that decided it.
///
/// A split by hand of `held` against `joined` undoes it. It keeps apart what holds every identifier
/// of `held` and what holds every identifier of `joined`; what holds both counts for the side of
/// the stronger identifiers, then of more identifiers. Each side names what does not move with an
/// address: the strong and medium identifiers its side held at the merge. A side without any names
/// the addresses it held then, and so do both sides where they would be the same, such as one
/// serial number at two addresses; such an undo lasts while each device stays at its address. Each
/// side is thus contained in what its device held at the merge.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Merge {
    /// The identifier both sides shared; empty for a merge by hand.
    pub by: Option<Identifier>,
    /// What the device held before that does not move, or the addresses it held; for a merge by
    /// hand, the first side of the correction.
    pub held: Vec<Identifier>,
    /// What the joining side held that does not move, or the addresses it held; for a merge by
    /// hand, the second side of the correction, so that a split of the same two sides replaces it.
    pub joined: Vec<Identifier>,
    /// The observations the merge rests on.
    pub evidence: Vec<String>,
    /// Whether a correction by hand set it.
    pub by_hand: bool,
}

/// Two devices that share an identifier but that another strong identifier keeps apart.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Conflict {
    /// The identifier they share.
    pub identifier: Identifier,
    /// The other device.
    pub other: DeviceId,
    /// The observations on both sides.
    pub evidence: Vec<String>,
}

/// The devices derived already, found by a set of identifiers, such as those a report names of a
/// neighbour or the subject of an observation.
///
/// It names the one device the strongest of the identifiers names; an identifier several devices
/// hold names none, and the next weaker one is asked. A weaker identifier names a device only where
/// the device holds no identifier of a stronger kind the identifiers name, other than the one they
/// name. So a chassis ID no device holds and the name of a device that holds another chassis ID
/// name no device.
///
/// It finds among devices derived already, and merges none. The identity rules of the inventory,
/// which group sightings into devices, are not this lookup: they join a sighting to a device as it
/// is being built, merge where several devices share an identifier, recognize a sighting known by
/// weak identifiers alone by the device that holds its address now, and continue an earlier device
/// by the observations it rests on, not by its identifiers. A module that decides which device a
/// sighting is uses those rules; one that refers to a device derived already uses this lookup.
#[derive(Debug)]
pub struct Lookup<'a> {
    devices: &'a [Device],
    by_identifier: HashMap<(&'a str, &'a str), Vec<usize>>,
}

impl<'a> Lookup<'a> {
    /// The lookup over the given devices.
    #[must_use]
    pub fn new(devices: &'a [Device]) -> Self {
        let mut by_identifier: HashMap<_, Vec<usize>> = HashMap::new();
        for (index, device) in devices.iter().enumerate() {
            for id in &device.identifiers {
                let found = by_identifier
                    .entry((id.kind.as_str(), id.value.as_str()))
                    .or_default();
                if !found.contains(&index) {
                    found.push(index);
                }
            }
        }
        Self {
            devices,
            by_identifier,
        }
    }

    /// The devices it finds among, in the order given.
    #[must_use]
    pub fn devices(&self) -> &'a [Device] {
        self.devices
    }

    /// The index of the one device the identifiers name, by the rule of [`Lookup`].
    #[must_use]
    pub fn index_of(&self, ids: &[Identifier]) -> Option<usize> {
        let mut sorted: Vec<&Identifier> = ids.iter().collect();
        sorted.sort_by_key(|id| std::cmp::Reverse(identifier::strength(&id.kind)));
        sorted.iter().find_map(|id| {
            let found = match self
                .by_identifier
                .get(&(id.kind.as_str(), id.value.as_str()))
            {
                Some(found) if found.len() == 1 => found[0],
                _ => return None,
            };
            let strength = identifier::strength(&id.kind);
            let contradicts = |kind: &str| {
                let held: Vec<&Identifier> = self.devices[found]
                    .identifiers
                    .iter()
                    .filter(|h| h.kind == kind)
                    .collect();
                !held.is_empty()
                    && !held
                        .iter()
                        .any(|h| ids.iter().any(|i| i.kind == kind && i.value == h.value))
            };
            let contradicted = ids
                .iter()
                .filter(|stronger| identifier::strength(&stronger.kind) > strength)
                .any(|stronger| contradicts(&stronger.kind));
            (!contradicted).then_some(found)
        })
    }

    /// The one device the identifiers name, by the rule of [`Lookup`].
    #[must_use]
    pub fn device(&self, ids: &[Identifier]) -> Option<&'a Device> {
        self.index_of(ids).map(|i| &self.devices[i])
    }
}

/// The lookup by a MAC address (API-endpoints-joined-by-one-device §5): the device that holds
/// a MAC
/// address as its own, where exactly one does. Its caller names each device by a key of its own,
/// such as its index.
///
/// - A device holds a MAC address as its own as its base MAC address or its chassis ID, as the MAC
///   address of one of its interfaces, or by a forwarding entry of the status `self` in its own
///   lists in force. [`MacLookup::hold_device`] reads the first two from a [`Device`]; the caller
///   gives the entries, which a device does not keep, by [`MacLookup::hold`].
/// - A MAC address that names no device, by
///   [`mac_names_no_device`](identifier::mac_names_no_device), is held by none.
/// - A MAC address several devices hold names none of them.
///
/// It is a lookup, not a merge of two devices: a forwarding or a resolution entry of such a MAC
/// address names that device, and founds no endpoint.
#[derive(Clone, Debug)]
pub struct MacLookup<K> {
    holders: HashMap<String, Vec<K>>,
}

impl<K> Default for MacLookup<K> {
    fn default() -> Self {
        Self {
            holders: HashMap::new(),
        }
    }
}

impl<K: Clone + PartialEq> MacLookup<K> {
    /// Records that the device of the key holds the MAC address as its own.
    pub fn hold(&mut self, key: K, mac: &str) {
        if identifier::mac_names_no_device(mac) {
            return;
        }
        let holders = self.holders.entry(mac.to_owned()).or_default();
        if !holders.contains(&key) {
            holders.push(key);
        }
    }

    /// Records the MAC addresses the device holds as its own by its identifiers and its
    /// interfaces, under the key.
    pub fn hold_device(&mut self, key: &K, device: &Device) {
        let identifiers = device
            .identifiers
            .iter()
            .filter(|id| identifier::is_own_mac(&id.kind))
            .map(|id| id.value.as_str());
        let interfaces = device.interfaces.iter().map(|i| i.mac.as_str());
        for mac in identifiers.chain(interfaces) {
            self.hold(key.clone(), mac);
        }
    }

    /// The keys of the devices that hold the MAC address as their own, each once, in the order
    /// recorded.
    #[must_use]
    pub fn holders(&self, mac: &str) -> &[K] {
        self.holders.get(mac).map_or(&[], Vec::as_slice)
    }

    /// The key of the one device that holds the MAC address as its own; none where no device or
    /// several do.
    #[must_use]
    pub fn holder(&self, mac: &str) -> Option<&K> {
        match self.holders(mac) {
            [one] => Some(one),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn device(identifiers: &[(&str, &str)], interface_macs: &[&str]) -> Device {
        Device {
            identifiers: identifiers
                .iter()
                .map(|(kind, value)| Identifier::of(kind, value))
                .collect(),
            interfaces: interface_macs
                .iter()
                .map(|mac| Interface {
                    mac: (*mac).into(),
                    ..Interface::default()
                })
                .collect(),
            ..Device::default()
        }
    }

    // Verifies: API-endpoints-joined-by-one-device G-5
    #[test]
    fn a_mac_address_names_the_one_device_that_holds_it_as_its_own() {
        let devices = [
            device(&[("mac", "00:00:5e:00:53:01")], &["00:00:5e:00:53:01"]),
            device(&[("chassis-id", "00:00:5e:00:53:02")], &[]),
            device(&[("address", "192.0.2.10")], &["00:00:5e:00:53:03"]),
            device(&[("learned-mac", "00:00:5e:00:53:05")], &[]),
            device(&[("address", "192.0.2.11")], &["00:00:5e:00:53:06"]),
            device(&[("name", "00:00:5e:00:53:07")], &["00:00:5e:00:53:06"]),
        ];
        let mut lookup = MacLookup::default();
        for (key, device) in devices.iter().enumerate() {
            lookup.hold_device(&key, device);
        }
        lookup.hold(4, "00:00:5e:00:53:04");
        // A base MAC address that is also an interface's is held once.
        assert_eq!(lookup.holders("00:00:5e:00:53:01"), [0]);
        assert_eq!(lookup.holder("00:00:5e:00:53:01"), Some(&0));
        assert_eq!(lookup.holder("00:00:5e:00:53:02"), Some(&1));
        assert_eq!(lookup.holder("00:00:5e:00:53:03"), Some(&2));
        assert_eq!(lookup.holder("00:00:5e:00:53:04"), Some(&4));
        // A learned MAC address, and a name that looks like one, are not held as its own.
        assert_eq!(lookup.holder("00:00:5e:00:53:05"), None);
        assert_eq!(lookup.holder("00:00:5e:00:53:07"), None);
        // Several devices hold it: it names none.
        assert_eq!(lookup.holders("00:00:5e:00:53:06"), [4, 5]);
        assert_eq!(lookup.holder("00:00:5e:00:53:06"), None);
    }

    // Verifies: API-endpoints-joined-by-one-device G-5
    #[test]
    fn a_mac_address_that_names_no_device_is_held_by_none() {
        let mut lookup = MacLookup::default();
        let none = [
            "",
            "00:00:00:00:00:00",
            "ff:ff:ff:ff:ff:ff",
            "00:00:5e:00:01:01",
        ];
        for mac in none {
            lookup.hold_device(&0, &device(&[("mac", mac)], &[mac]));
            lookup.hold(1, mac);
            assert!(lookup.holders(mac).is_empty(), "{mac:?}");
        }
    }
}
