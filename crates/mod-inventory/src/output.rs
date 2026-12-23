//! The devices as the inquiry lists them, built from their groups of sightings.

use std::collections::{BTreeMap, BTreeSet};

use core_model::kinds::{
    self,
    identifier::{self, Strength, strength},
};
use core_model::schema::inventory::component::v1::Component;
use core_model::schema::inventory::interface::v1::Interface;
use core_model::{AddressSeen, Conflict, Device, DeviceId, Identifier, Merge};

use crate::identity::{self, Assigned, Group};
use crate::names::{self, Earlier, Unnamed};
use crate::sighting::{Id, Sighting, enterprise, is_chassis};

/// The bit of the services of a system that routes packets.
const ROUTES: u32 = 4;
/// The bit of the services of a system that forwards frames.
const FORWARDS: u32 = 2;

fn identifier(id: &Id) -> Identifier {
    Identifier::of(&id.0, &id.1)
}

fn identifiers(ids: &[Id]) -> Vec<Identifier> {
    ids.iter().map(identifier).collect()
}

/// The order in which an identifier names a device: an engine ID first, then a serial number, a
/// chassis ID, and a MAC address.
fn rank(kind: &str) -> u8 {
    match kind {
        identifier::ENGINE_ID => 0,
        identifier::SERIAL => 1,
        identifier::CHASSIS_ID => 2,
        identifier::MAC => 3,
        _ => 4,
    }
}

/// The identifier a new device gets: its scope and its best identifier, or, known by weak
/// identifiers alone, the first address it was asked at and its object identifier.
fn anchor(scope: &str, group: &Group, sightings: &[Sighting]) -> String {
    let best = group
        .ids
        .iter()
        .filter(|(kind, _)| strength(kind) >= Strength::Medium)
        .min_by_key(|(kind, value)| (rank(kind), value.clone()));
    if let Some((kind, value)) = best {
        return format!("{scope}/{kind}={value}");
    }
    let first = &sightings[group.sightings[0]];
    let mut id = match first.asked.first() {
        Some(address) => format!("{scope}/{}={address}", identifier::ADDRESS),
        None => {
            let (kind, value) = first.subject.first().cloned().unwrap_or_default();
            format!("{scope}/{kind}={value}")
        }
    };
    if !group.object_id.is_empty() {
        id.push_str(&format!("/object={}", group.object_id));
    }
    id
}

/// The device type from the layers a system serves.
fn device_type(services: u32) -> &'static str {
    if services & ROUTES != 0 {
        "router"
    } else if services & FORWARDS != 0 {
        "switch"
    } else {
        ""
    }
}

/// The observations a group rests on: its sightings' and those of its merges.
fn evidence(group: &Group) -> BTreeSet<String> {
    let mut evidence: BTreeSet<String> = group.evidence.clone();
    evidence.extend(group.merges.iter().flat_map(|m| m.evidence.iter().cloned()));
    evidence
}

/// Builds the devices of one scope, each named as it was in the devices derived before
/// ([`names`](crate::names)), in the order founded.
pub(crate) fn devices(
    scope: &str,
    sightings: &[Sighting],
    assigned: &Assigned,
    earlier: &Earlier<'_>,
) -> Vec<Device> {
    let groups: Vec<(usize, &Group)> = assigned.devices().collect();
    let unnamed: Vec<Unnamed> = groups
        .iter()
        .map(|(_, group)| Unnamed {
            sightings: &group.sightings,
            anchor: anchor(scope, group, sightings),
        })
        .collect();
    let named = names::name(&unnamed, sightings, earlier);
    let ids: BTreeMap<usize, DeviceId> = groups
        .iter()
        .zip(&named)
        .map(|((g, _), n)| (*g, n.id.clone()))
        .collect();
    groups
        .iter()
        .zip(named)
        .map(|(&(g, group), n)| Device {
            aliases: n.aliases,
            first_seen_ms: n.first_seen_ms,
            ..device(scope, g, group, sightings, assigned, &ids)
        })
        .collect()
}

fn device(
    scope: &str,
    g: usize,
    group: &Group,
    sightings: &[Sighting],
    assigned: &Assigned,
    ids: &BTreeMap<usize, DeviceId>,
) -> Device {
    let seen: Vec<&Sighting> = group.sightings.iter().map(|&s| &sightings[s]).collect();
    let system = seen.iter().rev().find_map(|s| s.system.as_ref());

    let mut lists: BTreeMap<&[Id], Lists> = BTreeMap::new();
    let mut history: BTreeMap<String, AddressSeen> = BTreeMap::new();
    for (n, s) in seen.iter().enumerate() {
        lists.entry(&s.subject).or_default().read(n, s);
        for address in &s.asked {
            let entry = history.entry(address.clone()).or_insert(AddressSeen {
                address: address.clone(),
                first_seen_ms: s.first_ms,
                last_seen_ms: s.last_ms,
            });
            entry.first_seen_ms = entry.first_seen_ms.min(s.first_ms);
            entry.last_seen_ms = entry.last_seen_ms.max(s.last_ms);
        }
    }
    let lists = Lists::union(lists.into_values());
    let components: Vec<Component> = lists.components.into_values().map(|(_, c)| c).collect();
    let chassis: Vec<&Component> = components.iter().filter(|c| is_chassis(c)).collect();
    let held: Vec<String> = history
        .keys()
        .filter(|a| assigned.holders.get(*a) == Some(&g))
        .cloned()
        .collect();
    let mut addresses: BTreeSet<String> = held.iter().cloned().collect();
    addresses.extend(lists.listed.into_keys());
    let addresses: Vec<String> = addresses.into_iter().collect();

    let mut identifiers: Vec<Identifier> = group
        .ids
        .iter()
        .filter(|(kind, _)| kind != identifier::ADDRESS)
        .map(identifier)
        .collect();
    identifiers.extend(held.iter().map(|a| Identifier::of(identifier::ADDRESS, a)));
    identifiers.sort_by(|a, b| (&a.kind, &a.value).cmp(&(&b.kind, &b.value)));

    Device {
        id: ids[&g].clone(),
        aliases: Vec::new(),
        first_seen_ms: 0,
        scope: scope.to_owned(),
        identifiers,
        vendor: enterprise(&group.object_id).unwrap_or_default().to_owned(),
        model: chassis.first().map(|c| c.model.clone()).unwrap_or_default(),
        device_type: system.map_or("", |s| device_type(s.services)).to_owned(),
        serial_numbers: chassis
            .iter()
            .map(|c| c.serial_number.clone())
            .filter(|s| !s.is_empty())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect(),
        firmware: components
            .iter()
            .map(|c| c.firmware.clone())
            .filter(|f| !f.is_empty())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect(),
        interfaces: lists.interfaces.into_values().map(|(_, i)| i).collect(),
        components,
        addresses,
        address_history: history.into_values().collect(),
        evidence: evidence(group).into_iter().collect(),
        merges: group.merges.iter().map(merge).collect(),
        conflicts: group
            .conflicts
            .iter()
            .map(|(id, other, evidence)| Conflict {
                identifier: identifier(id),
                other: ids[other].clone(),
                evidence: evidence.iter().cloned().collect(),
            })
            .collect(),
    }
}

/// The components, interfaces, and listed addresses of one subject, or of a device, each by its
/// key with the position of the sighting that last named it.
#[derive(Default)]
struct Lists {
    components: BTreeMap<(String, String, String), (usize, Component)>,
    interfaces: BTreeMap<u32, (usize, Interface)>,
    listed: BTreeMap<String, usize>,
}

impl Lists {
    /// Reads the `n`th sighting of a device into the lists of its subject: a list it read to its
    /// end replaces the earlier one of its kind, and an incomplete one only adds.
    fn read(&mut self, n: usize, s: &Sighting) {
        if s.complete.contains(&kinds::COMPONENT) {
            self.components.clear();
        }
        if s.complete.contains(&kinds::INTERFACE) {
            self.interfaces.clear();
        }
        if s.complete.contains(&kinds::NET_ADDRESS) {
            self.listed.clear();
        }
        for c in &s.components {
            let key = (c.name.clone(), c.class.clone(), c.serial_number.clone());
            self.components.insert(key, (n, c.clone()));
        }
        for i in &s.interfaces {
            self.interfaces.insert(i.index, (n, i.clone()));
        }
        for address in &s.listed {
            self.listed.insert(address.clone(), n);
        }
    }

    /// The lists of a device: those of its subjects together, each entry as its latest sighting
    /// named it.
    fn union(subjects: impl Iterator<Item = Self>) -> Self {
        fn later<K: Ord, V>(into: &mut BTreeMap<K, (usize, V)>, from: BTreeMap<K, (usize, V)>) {
            for (key, (n, value)) in from {
                if into.get(&key).is_none_or(|(m, _)| *m < n) {
                    into.insert(key, (n, value));
                }
            }
        }
        let mut all = Self::default();
        for lists in subjects {
            later(&mut all.components, lists.components);
            later(&mut all.interfaces, lists.interfaces);
            all.listed.extend(lists.listed);
        }
        all
    }
}

fn merge(merge: &identity::Merge) -> Merge {
    Merge {
        by: merge.by.as_ref().map(identifier),
        held: identifiers(&merge.held),
        joined: identifiers(&merge.joined),
        evidence: merge.evidence.iter().cloned().collect(),
        by_hand: merge.by_hand,
    }
}
