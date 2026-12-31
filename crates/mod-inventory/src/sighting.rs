//! Sightings: the observations of one subject in one run, read into what they say about a device.

use std::collections::{BTreeMap, BTreeSet};

use core_model::kinds::{self, identifier};
use core_model::object_id::enterprise;
use core_model::schema::discovery::reachable::v1::Reachable;
use core_model::schema::inventory::aggregate_port::v1::AggregatePort;
use core_model::schema::inventory::bridge_port::v1::BridgePort;
use core_model::schema::inventory::component::v1::Component;
use core_model::schema::inventory::correction::v1::{Correction as Payload, correction::Action};
use core_model::schema::inventory::interface::v1::Interface;
use core_model::schema::inventory::spanning_tree::v1::SpanningTree;
use core_model::schema::inventory::system::v1::System;
use core_model::schema::inventory::vlan::v1::Vlan;
use core_model::schema::net::address::v1::Address;
use core_model::schema::net::resolution::v1::Resolution;
use core_model::schema::topology::forwarding::v1::Forwarding;
use core_model::{Identifier, Observation, lists};
use prost::Message;

/// An identifier as a kind and a value, ordered.
pub(crate) type Id = (String, String);

/// The component class whose serial numbers recognize a device.
const CHASSIS: &str = "chassis";

/// The kinds read as lists of a device, each keyed by its subject and kind. The lists in force
/// count (API-subject-data-ends-after-absence §29, §30). A complete list with no entries is one
/// complete
/// observation of its kind with an empty payload.
const LISTS: [(&str, u32); 7] = [
    kinds::COMPONENT,
    kinds::INTERFACE,
    kinds::NET_ADDRESS,
    kinds::VLAN,
    kinds::BRIDGE_PORT,
    kinds::AGGREGATE_PORT,
    kinds::SPANNING_TREE,
];

/// What the observations of one subject in one run say about a device.
#[derive(Debug, Default)]
pub(crate) struct Sighting {
    pub subject: Vec<Id>,
    pub run: String,
    pub first_ms: i64,
    pub last_ms: i64,
    pub observations: Vec<String>,
    /// The latest system answer of this subject up to this sighting.
    pub system: Option<System>,
    /// The components it read, by which a chassis recognizes the device.
    pub components: Vec<Component>,
    /// The observations of its lists, each by its place in the order stored, with the entry it
    /// names. A complete list with no entries names none.
    pub lists: Vec<(usize, Option<Entry>)>,
    /// What recognizes the device, except its addresses.
    pub identifiers: BTreeSet<Id>,
    /// The addresses the source asked, which recognize the device as weak identifiers.
    pub asked: BTreeSet<String>,
    /// The identifiers and aliases of the earlier devices it continues, by which a correction by
    /// hand names devices.
    pub devices: BTreeSet<String>,
    /// The MAC addresses of the interfaces it read that a list in force of its subject still
    /// lists (API-endpoints-joined-by-one-device §5, §8).
    pub interface_macs: BTreeSet<String>,
    /// The MAC addresses of the forwarding entries of the status `self` it read that a list in
    /// force of its subject still lists (API-endpoints-joined-by-one-device §5).
    pub self_macs: BTreeSet<String>,
}

impl Sighting {
    /// The object identifier of the device, empty if unknown. One leading dot is read as without
    /// it, as [`enterprise`] reads it; several leading dots stay as they came.
    pub fn object_id(&self) -> &str {
        let object_id = self.system.as_ref().map_or("", |s| s.object_id.as_str());
        object_id
            .strip_prefix('.')
            .filter(|rest| !rest.starts_with('.'))
            .unwrap_or(object_id)
    }

    /// The MAC addresses it holds as its own: those of its identifiers of an own kind, of its
    /// interfaces, and of its forwarding entries of the status `self`
    /// (API-endpoints-joined-by-one-device §5).
    pub fn own_mac_addresses(&self) -> impl Iterator<Item = &String> {
        self.identifiers
            .iter()
            .filter(|(kind, _)| identifier::is_own_mac(kind))
            .map(|(_, mac)| mac)
            .chain(&self.interface_macs)
            .chain(&self.self_macs)
    }

    /// Its identifiers and the addresses asked together.
    pub fn all_ids(&self) -> BTreeSet<Id> {
        let mut all = self.identifiers.clone();
        all.extend(self.asked.iter().map(|a| address_id(a)));
        all
    }
}

/// An entry of a list of a device.
#[derive(Debug)]
pub(crate) enum Entry {
    Component(Component),
    Interface(Interface),
    /// An address the device lists of its own. It recognizes nothing: several devices may list one
    /// address, such as a virtual router address.
    Address(String),
    /// A VLAN the device lists, by its number (API-bridge-and-resolution-entries §32).
    Vlan(Vlan),
    /// A bridge port the device lists, by its number (API-bridge-and-resolution-entries §32).
    BridgePort(BridgePort),
    /// A port the device lists with the aggregate it is attached to, by its interface index
    /// (API-bridge-and-resolution-entries §32).
    AggregatePort(AggregatePort),
    /// The spanning tree of the device, its one entry (API-bridge-and-resolution-entries §32).
    SpanningTree(SpanningTree),
}

/// A merge or a split set by hand.
#[derive(Debug)]
pub(crate) struct Correction {
    pub observation: String,
    pub split: bool,
    pub first: Side,
    pub second: Side,
}

/// One side of a correction by hand: identifiers, and devices by their identifiers or aliases.
#[derive(Debug, Default)]
pub(crate) struct Side {
    pub ids: BTreeSet<Id>,
    pub devices: BTreeSet<String>,
}

impl Side {
    pub fn is_empty(&self) -> bool {
        self.ids.is_empty() && self.devices.is_empty()
    }
}

/// An entry of the type `dynamic` or `static` of a resolution list in force: the address, the MAC
/// address it resolves to, and its observation (API-endpoints-joined-by-one-device §3, §9).
#[derive(Debug)]
pub(crate) struct Resolved {
    pub address: String,
    pub mac: String,
    pub observation: String,
}

/// The sightings in the order they were seen, the corrections in force, and the resolution entries
/// in force that resolve an address to a MAC address that may name a device.
pub(crate) struct Read {
    pub sightings: Vec<Sighting>,
    pub corrections: Vec<Correction>,
    pub resolved: Vec<Resolved>,
}

pub(crate) fn address_id(address: &str) -> Id {
    (identifier::ADDRESS.to_owned(), address.to_owned())
}

fn id_of(identifier: &Identifier) -> Id {
    (identifier.kind.clone(), identifier.value.clone())
}

/// One observation's payload, if it is of a kind the inventory reads and decodes.
enum Fact {
    Reachable(Reachable),
    System(System),
    Component(Component),
    /// An entry of a list that the sighting keeps as it is: an interface, a VLAN, a bridge port,
    /// an aggregate port, or a spanning tree.
    Listed(Entry),
    Address(Address),
    Correction(Payload),
    /// A complete list of its kind that names no entry.
    NoEntry,
}

fn fact(observation: &Observation) -> Option<Fact> {
    let bytes = observation.payload.as_slice();
    if bytes.is_empty() && list_kind(observation).is_some() {
        return Some(Fact::NoEntry);
    }
    let fact = if observation.is(kinds::REACHABLE) {
        Fact::Reachable(Reachable::decode(bytes).ok()?)
    } else if observation.is(kinds::SYSTEM) {
        Fact::System(System::decode(bytes).ok()?)
    } else if observation.is(kinds::COMPONENT) {
        Fact::Component(Component::decode(bytes).ok()?)
    } else if observation.is(kinds::INTERFACE) {
        Fact::Listed(Entry::Interface(Interface::decode(bytes).ok()?))
    } else if observation.is(kinds::NET_ADDRESS) {
        Fact::Address(Address::decode(bytes).ok()?)
    } else if observation.is(kinds::VLAN) {
        Fact::Listed(Entry::Vlan(Vlan::decode(bytes).ok()?))
    } else if observation.is(kinds::BRIDGE_PORT) {
        Fact::Listed(Entry::BridgePort(BridgePort::decode(bytes).ok()?))
    } else if observation.is(kinds::AGGREGATE_PORT) {
        Fact::Listed(Entry::AggregatePort(AggregatePort::decode(bytes).ok()?))
    } else if observation.is(kinds::SPANNING_TREE) {
        Fact::Listed(Entry::SpanningTree(SpanningTree::decode(bytes).ok()?))
    } else if observation.is(kinds::CORRECTION) {
        Fact::Correction(Payload::decode(bytes).ok()?)
    } else {
        return None;
    };
    Some(fact)
}

/// The kind of list of an observation, if it is one of [`LISTS`].
pub(crate) fn list_kind(observation: &Observation) -> Option<(&'static str, u32)> {
    LISTS.into_iter().find(|&kind| observation.is(kind))
}

/// The subject of an observation, its identifiers sorted and each once.
pub(crate) fn subject_of(observation: &Observation) -> Vec<Id> {
    let mut subject: Vec<Id> = observation.subject.iter().map(id_of).collect();
    subject.sort();
    subject.dedup();
    subject
}

/// Reads the observations of one scope, in the order stored, into sightings and corrections.
pub(crate) fn read(observations: &[Observation]) -> Read {
    let mut sightings: BTreeMap<(Vec<Id>, String), Sighting> = BTreeMap::new();
    let mut systems: BTreeMap<(Vec<Id>, String), (i64, System)> = BTreeMap::new();
    let mut corrections: BTreeMap<Vec<Id>, (i64, String, Correction)> = BTreeMap::new();
    for (place, observation) in observations.iter().enumerate() {
        let Some(fact) = fact(observation) else {
            continue;
        };
        let subject = subject_of(observation);
        if let Fact::Correction(payload) = fact {
            let split = match payload.action() {
                Action::Merge => false,
                Action::Split => true,
                Action::Unspecified => continue,
            };
            let correction = Correction {
                observation: observation.id.clone(),
                split,
                first: Side {
                    ids: payload.first.iter().map(id_of).collect(),
                    devices: payload.first_devices.iter().cloned().collect(),
                },
                second: Side {
                    ids: payload.second.iter().map(id_of).collect(),
                    devices: payload.second_devices.iter().cloned().collect(),
                },
            };
            let at = (observation.observed_at_ms, observation.id.clone());
            let later = corrections
                .get(&subject)
                .is_none_or(|(ms, id, _)| (*ms, id.clone()) <= at);
            if later {
                corrections.insert(subject, (at.0, at.1, correction));
            }
            continue;
        }
        let run = observation.run().to_owned();
        let key = (subject.clone(), run.clone());
        let sighting = sightings.entry(key.clone()).or_insert_with(|| Sighting {
            subject,
            run,
            first_ms: observation.observed_at_ms,
            last_ms: observation.observed_at_ms,
            ..Sighting::default()
        });
        sighting.first_ms = sighting.first_ms.min(observation.observed_at_ms);
        sighting.last_ms = sighting.last_ms.max(observation.observed_at_ms);
        sighting.observations.push(observation.id.clone());
        match fact {
            Fact::Reachable(reachable) if !reachable.address.is_empty() => {
                sighting.asked.insert(reachable.address);
            }
            Fact::Address(address) => {
                let entry =
                    (!address.address.is_empty()).then_some(Entry::Address(address.address));
                sighting.lists.push((place, entry));
            }
            Fact::System(system) => {
                let latest = systems
                    .get(&key)
                    .is_none_or(|(ms, _)| *ms <= observation.observed_at_ms);
                if latest {
                    systems.insert(key, (observation.observed_at_ms, system));
                }
            }
            Fact::Component(component) => {
                let entry = Entry::Component(component.clone());
                sighting.lists.push((place, Some(entry)));
                sighting.components.push(component);
            }
            Fact::Listed(entry) => sighting.lists.push((place, Some(entry))),
            Fact::NoEntry => sighting.lists.push((place, None)),
            _ => {}
        }
    }
    for (key, (_, system)) in systems {
        if let Some(sighting) = sightings.get_mut(&key) {
            sighting.system = Some(system);
        }
    }
    let forwarding = in_force_of(observations, kinds::FORWARDING);
    own_macs(observations, &forwarding, &mut sightings);
    let resolution = read_resolution(&in_force_of(observations, kinds::RESOLUTION));
    let mut sightings: Vec<Sighting> = sightings.into_values().collect();
    sightings.extend(endpoints(&forwarding, &resolution));
    sightings
        .sort_by(|a, b| (a.first_ms, &a.run, &a.subject).cmp(&(b.first_ms, &b.run, &b.subject)));
    carry_systems_forward(&mut sightings);
    for sighting in &mut sightings {
        recognize(sighting);
    }
    Read {
        sightings,
        corrections: corrections.into_values().map(|(_, _, c)| c).collect(),
        resolved: resolved(resolution),
    }
}

/// The entries of [`read_resolution`] that name an address, each as what it resolves.
fn resolved(resolution: Vec<(&Observation, Resolution)>) -> Vec<Resolved> {
    resolution
        .into_iter()
        .filter(|(_, entry)| !entry.address.is_empty())
        .map(|(o, entry)| Resolved {
            address: entry.address,
            mac: entry.mac,
            observation: o.id.clone(),
        })
        .collect()
}

/// The observations of the kind of the lists in force, each list keyed by its subject.
fn in_force_of<'a>(observations: &'a [Observation], kind: (&str, u32)) -> Vec<&'a Observation> {
    lists::in_force(of_kind(observations, kind), |o| (subject_of(o), *o))
}

/// Fills in the MAC addresses each sighting holds as its own by its interfaces and its forwarding
/// entries of the status `self` (API-endpoints-joined-by-one-device §5). A sighting holds such
/// a MAC
/// address it read for as long as a list in force of its subject still lists it, so a later
/// query of the device does not take the MAC address from the sighting that read it first.
fn own_macs(
    observations: &[Observation],
    forwarding: &[&Observation],
    sightings: &mut BTreeMap<(Vec<Id>, String), Sighting>,
) {
    let interface_mac = |o: &Observation| Some(Interface::decode(o.payload.as_slice()).ok()?.mac);
    let self_mac = |o: &Observation| {
        let entry = Forwarding::decode(o.payload.as_slice()).ok()?;
        (entry.status == kinds::forwarding_status::SELF).then_some(entry.mac)
    };
    let interfaces = held(
        &of_kind(observations, kinds::INTERFACE),
        &in_force_of(observations, kinds::INTERFACE),
        interface_mac,
    );
    for (key, mac) in interfaces {
        if let Some(sighting) = sightings.get_mut(&key) {
            sighting.interface_macs.insert(mac);
        }
    }
    let selfs = held(
        &of_kind(observations, kinds::FORWARDING),
        forwarding,
        self_mac,
    );
    for (key, mac) in selfs {
        if let Some(sighting) = sightings.get_mut(&key) {
            sighting.self_macs.insert(mac);
        }
    }
}

/// The observations of the kind, in the order stored.
fn of_kind<'a>(observations: &'a [Observation], kind: (&str, u32)) -> Vec<&'a Observation> {
    observations.iter().filter(|o| o.is(kind)).collect()
}

/// The MAC address each observation read names, keyed by its subject and run, where an
/// observation in force of that subject names it too.
fn held(
    read: &[&Observation],
    in_force: &[&Observation],
    mac_of: impl Fn(&Observation) -> Option<String>,
) -> Vec<((Vec<Id>, String), String)> {
    let listed: BTreeSet<(Vec<Id>, String)> = in_force
        .iter()
        .filter_map(|&o| Some((subject_of(o), mac_of(o)?)))
        .collect();
    read.iter()
        .filter_map(|&o| {
            let held = (subject_of(o), mac_of(o)?);
            listed
                .contains(&held)
                .then(|| ((held.0, o.run().to_owned()), held.1))
        })
        .collect()
}

/// The learned forwarding entries that decode and whose MAC address may name a device, each with
/// its observation (API-endpoints-joined-by-one-device §2, §3).
fn learned<'a>(forwarding: &[&'a Observation]) -> Vec<(&'a Observation, String)> {
    forwarding
        .iter()
        .filter_map(|&o| Some((o, Forwarding::decode(o.payload.as_slice()).ok()?)))
        .filter(|(_, entry)| entry.status == kinds::forwarding_status::LEARNED)
        .filter(|(_, entry)| !identifier::mac_names_no_device(&entry.mac))
        .map(|(o, entry)| (o, entry.mac))
        .collect()
}

/// The resolution entries of the type `dynamic` or `static` that decode and whose MAC address may
/// name a device, each with its observation (API-endpoints-joined-by-one-device §2, §3).
fn read_resolution<'a>(resolution: &[&'a Observation]) -> Vec<(&'a Observation, Resolution)> {
    let counts = |kind: &str| {
        kind == kinds::resolution_type::DYNAMIC || kind == kinds::resolution_type::STATIC
    };
    resolution
        .iter()
        .filter_map(|&o| Some((o, Resolution::decode(o.payload.as_slice()).ok()?)))
        .filter(|(_, entry)| counts(&entry.r#type))
        .filter(|(_, entry)| !identifier::mac_names_no_device(&entry.mac))
        .collect()
}

/// The sightings of the endpoints: one per MAC address and run that the learned forwarding entries
/// and the dynamic or static resolution entries in force name, where the MAC address names a
/// device (API-endpoints-joined-by-one-device §2 to §4).
///
/// - The lists in force are those given, selected by [`lists::in_force`], keyed by the reporting
///   device's subject.
/// - Its subject is the `learned-mac` of the MAC address, and it is asked at no address.
/// - Its evidence is the entries of its run that name the MAC address, and it was seen first at the
///   earliest of their times. Its last time stays unset: it serves only the history of the
///   addresses a sighting was asked at.
fn endpoints(
    forwarding: &[&Observation],
    resolution: &[(&Observation, Resolution)],
) -> Vec<Sighting> {
    let resolved = resolution.iter().map(|(o, entry)| (*o, entry.mac.clone()));
    let mut sightings: BTreeMap<(String, String), Sighting> = BTreeMap::new();
    for (observation, mac) in learned(forwarding).into_iter().chain(resolved) {
        let run = observation.run().to_owned();
        let at = observation.observed_at_ms;
        let sighting = sightings
            .entry((mac.clone(), run.clone()))
            .or_insert_with(|| Sighting {
                subject: vec![(identifier::LEARNED_MAC.to_owned(), mac)],
                run,
                first_ms: at,
                ..Sighting::default()
            });
        sighting.first_ms = sighting.first_ms.min(at);
        sighting.observations.push(observation.id.clone());
    }
    sightings.into_values().collect()
}

/// A sighting without a system answer keeps the last one of its subject: the repository does not
/// store an answer again that did not change.
fn carry_systems_forward(sightings: &mut [Sighting]) {
    let mut last: BTreeMap<Vec<Id>, System> = BTreeMap::new();
    for sighting in sightings {
        match &sighting.system {
            Some(system) => {
                last.insert(sighting.subject.clone(), system.clone());
            }
            None => sighting.system = last.get(&sighting.subject).cloned(),
        }
    }
}

/// Fills in what recognizes the device of a sighting.
fn recognize(sighting: &mut Sighting) {
    for (kind, value) in &sighting.subject {
        if value.is_empty() {
            continue;
        }
        match kind.as_str() {
            identifier::ADDRESS => {
                sighting.asked.insert(value.clone());
            }
            identifier::MAC | identifier::CHASSIS_ID
                if identifier::is_virtual_router_mac(value) => {}
            _ => {
                sighting.identifiers.insert((kind.clone(), value.clone()));
            }
        }
    }
    let Some(system) = &sighting.system else {
        return;
    };
    if !system.name.is_empty() {
        sighting
            .identifiers
            .insert((identifier::NAME.to_owned(), system.name.clone()));
    }
    if let Some(vendor) = enterprise(&system.object_id) {
        for component in &sighting.components {
            if component.class == CHASSIS && !component.serial_number.is_empty() {
                sighting.identifiers.insert((
                    identifier::SERIAL.to_owned(),
                    format!("{vendor}:{}", component.serial_number),
                ));
            }
        }
    }
}

/// Whether a component is a chassis, one unit of the device.
pub(crate) fn is_chassis(component: &Component) -> bool {
    component.class == CHASSIS
}
