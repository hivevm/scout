//! The devices as the inquiry lists them, built from their groups of sightings.

use std::collections::{BTreeMap, BTreeSet};

use core_model::kinds::identifier::{self, Strength, strength};
use core_model::object_id::enterprise;
use core_model::schema::inventory::aggregate_port::v1::AggregatePort;
use core_model::schema::inventory::bridge_port::v1::BridgePort;
use core_model::schema::inventory::component::v1::Component;
use core_model::schema::inventory::interface::v1::Interface;
use core_model::schema::inventory::spanning_tree::v1::SpanningTree;
use core_model::schema::inventory::vlan::v1::Vlan;
use core_model::{
    AddressSeen, Aggregate, Conflict, Device, DeviceId, Identifier, MacLookup, Merge, Observation,
    Resolved, lists,
};

use crate::identity::{self, Assigned, Group};
use crate::names::{self, Earlier, Unnamed};
use crate::sighting::{self, Entry, Id, Sighting, is_chassis, list_kind, subject_of};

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

/// The identifier a new device gets: its scope and its best strong or medium identifier, or, known
/// by weak identifiers alone, the first address it was asked at, or else the first identifier of
/// its subject, and its object identifier where known.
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

/// The addresses the resolution entries resolve to the MAC addresses of each device, by its group
/// (API-endpoints-joined-by-one-device §9).
///
/// - A device's MAC addresses are those it holds as its own, where no other device holds them, and
///   its `learned-mac` where no device holds that MAC address as its own and no other device holds
///   it as its `learned-mac`.
/// - It lists each address with its MAC address and the entries that resolve it so.
fn resolved(
    groups: &[(usize, &Group)],
    sightings: &[Sighting],
    entries: &[sighting::Resolved],
) -> BTreeMap<usize, Vec<Resolved>> {
    let mut own = MacLookup::default();
    let mut learned: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for &(g, group) in groups {
        for s in group.sightings.iter().map(|&s| &sightings[s]) {
            for mac in s.own_mac_addresses() {
                own.hold(g, mac);
            }
        }
        for (_, mac) in group
            .ids
            .iter()
            .filter(|(k, _)| k == identifier::LEARNED_MAC)
        {
            learned.entry(mac).or_default().push(g);
        }
    }
    let owner = |mac: &str| match own.holders(mac) {
        [] => match learned.get(mac).map(Vec::as_slice) {
            Some([g]) => Some(*g),
            _ => None,
        },
        [g] => Some(*g),
        _ => None,
    };
    let mut listed: BTreeMap<usize, BTreeMap<(&str, &str), BTreeSet<&str>>> = BTreeMap::new();
    for entry in entries {
        if let Some(g) = owner(&entry.mac) {
            listed
                .entry(g)
                .or_default()
                .entry((&entry.address, &entry.mac))
                .or_default()
                .insert(&entry.observation);
        }
    }
    listed
        .into_iter()
        .map(|(g, by)| {
            let resolved = by
                .into_iter()
                .map(|((address, mac), evidence)| Resolved {
                    address: address.to_owned(),
                    mac: mac.to_owned(),
                    evidence: evidence.into_iter().map(str::to_owned).collect(),
                })
                .collect();
            (g, resolved)
        })
        .collect()
}

/// Builds the devices of one scope from its sightings, the observations they were read from, and
/// the resolution entries in force, each named as it was in the devices derived before
/// ([`names`](crate::names)), in the order founded.
pub(crate) fn devices(
    scope: &str,
    observations: &[Observation],
    read: &sighting::Read,
    assigned: &Assigned,
    earlier: &Earlier<'_>,
) -> Vec<Device> {
    let sightings = read.sightings.as_slice();
    let groups: Vec<(usize, &Group)> = assigned.devices().collect();
    let mut by_group = resolved(&groups, sightings, &read.resolved);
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
            resolved: by_group.remove(&g).unwrap_or_default(),
            ..device(scope, observations, g, group, sightings, assigned, &ids)
        })
        .collect()
}

fn device(
    scope: &str,
    observations: &[Observation],
    g: usize,
    group: &Group,
    sightings: &[Sighting],
    assigned: &Assigned,
    ids: &BTreeMap<usize, DeviceId>,
) -> Device {
    let seen: Vec<&Sighting> = group.sightings.iter().map(|&s| &sightings[s]).collect();
    let system = seen.iter().rev().find_map(|s| s.system.as_ref());

    let mut lists = Lists::default();
    for (place, entry) in in_force(&seen, observations) {
        lists.add(place, entry);
    }
    let mut history: BTreeMap<String, AddressSeen> = BTreeMap::new();
    for s in &seen {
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
    let components: Vec<Component> = lists.components.into_values().map(|(_, c)| c).collect();
    let chassis: Vec<&Component> = components.iter().filter(|c| is_chassis(c)).collect();
    let held: Vec<String> = history
        .keys()
        .filter(|a| assigned.holders.get(*a) == Some(&g))
        .cloned()
        .collect();
    let mut addresses: BTreeSet<String> = held.iter().cloned().collect();
    addresses.extend(
        lists
            .listed
            .into_iter()
            .filter(|a| !identifier::left_out_of_own(a)),
    );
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
        // The source names a vendor and a model where it knows them (Q-4); the inventory keeps the
        // enterprise number of a vendor it names not, and a chassis that names a model wins.
        vendor: named(system.map(|s| s.vendor.as_str()))
            .map(str::to_owned)
            .or_else(|| enterprise(&group.object_id).map(|n| n.to_string()))
            .unwrap_or_default(),
        model: named(chassis.first().map(|c| c.model.as_str()))
            .or_else(|| named(system.map(|s| s.model.as_str())))
            .unwrap_or_default()
            .to_owned(),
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
        vlans: lists.vlans.into_values().map(|(_, v)| v).collect(),
        bridge_ports: lists.bridge_ports.into_values().map(|(_, p)| p).collect(),
        aggregates: aggregates(lists.aggregate_ports.into_values().map(|(_, p)| p)),
        spanning_tree: lists.spanning_tree.map(|(_, t)| t),
        components,
        addresses,
        resolved: Vec::new(),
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

/// The entries of the lists in force of a device's sightings, each with its place in the order
/// stored. A list is keyed by its subject and kind within the device
/// (API-subject-data-ends-after-absence §30), so that a device at an address another device held
/// before keeps its own lists.
fn in_force<'a>(seen: &[&'a Sighting], observations: &'a [Observation]) -> Vec<(usize, &'a Entry)> {
    let mut listed: Vec<(usize, Option<&Entry>)> = seen
        .iter()
        .flat_map(|s| {
            s.lists
                .iter()
                .map(|(place, entry)| (*place, entry.as_ref()))
        })
        .collect();
    listed.sort_by_key(|(place, _)| *place);
    lists::in_force(listed, |(place, _)| {
        let observation = &observations[*place];
        (
            (subject_of(observation), list_kind(observation)),
            observation,
        )
    })
    .into_iter()
    .filter_map(|(place, entry)| Some((place, entry?)))
    .collect()
}

/// The entries in force of the lists of a device, those of its subjects together
/// (API-subject-data-ends-after-absence §29): each component, interface, VLAN, bridge port, and
/// aggregate port by its key, and the spanning tree, as the entry of the latest place in the order
/// stored named it, and the addresses it lists.
#[derive(Default)]
struct Lists {
    components: BTreeMap<(String, String, String), (usize, Component)>,
    interfaces: BTreeMap<u32, (usize, Interface)>,
    vlans: BTreeMap<u32, (usize, Vlan)>,
    bridge_ports: BTreeMap<u32, (usize, BridgePort)>,
    aggregate_ports: BTreeMap<u32, (usize, AggregatePort)>,
    spanning_tree: Option<(usize, SpanningTree)>,
    listed: BTreeSet<String>,
}

impl Lists {
    fn add(&mut self, place: usize, entry: &Entry) {
        fn later<K: Ord, V: Clone>(
            into: &mut BTreeMap<K, (usize, V)>,
            key: K,
            place: usize,
            value: &V,
        ) {
            if into.get(&key).is_none_or(|(p, _)| *p < place) {
                into.insert(key, (place, value.clone()));
            }
        }
        match entry {
            Entry::Component(c) => {
                let key = (c.name.clone(), c.class.clone(), c.serial_number.clone());
                later(&mut self.components, key, place, c);
            }
            Entry::Interface(i) => later(&mut self.interfaces, i.index, place, i),
            Entry::Vlan(v) => later(&mut self.vlans, v.vlan, place, v),
            Entry::BridgePort(p) => later(&mut self.bridge_ports, p.bridge_port, place, p),
            Entry::AggregatePort(p) => {
                later(&mut self.aggregate_ports, p.interface_index, place, p);
            }
            Entry::SpanningTree(t) => {
                if self.spanning_tree.as_ref().is_none_or(|(p, _)| *p < place) {
                    self.spanning_tree = Some((place, t.clone()));
                }
            }
            Entry::Address(address) => {
                self.listed.insert(address.clone());
            }
        }
    }
}

/// The aggregates of the ports in force, each by the aggregate's interface index with its ports in
/// the order given. A port attached to the aggregate 0 belongs to none
/// (API-bridge-and-resolution-entries §32).
fn aggregates(ports: impl Iterator<Item = AggregatePort>) -> Vec<Aggregate> {
    let mut aggregates: BTreeMap<u32, Vec<AggregatePort>> = BTreeMap::new();
    for port in ports.filter(|p| p.aggregate_index != 0) {
        aggregates
            .entry(port.aggregate_index)
            .or_default()
            .push(port);
    }
    aggregates
        .into_iter()
        .map(|(index, ports)| Aggregate { index, ports })
        .collect()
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

/// A name, if it is not empty.
fn named(name: Option<&str>) -> Option<&str> {
    name.filter(|n| !n.is_empty())
}
