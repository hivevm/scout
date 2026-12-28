//! The links of endpoints from forwarding entries (ARC-links-derived-from-forwarding-tables §2 to
//! §5): a forwarding device that learned an endpoint at a port that is no uplink, where no other
//! forwarding device or port learned it at a port that is no uplink, and none learned it at an
//! interface it does not have.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use core_model::kinds::{self, forwarding_status, identifier};
use core_model::schema::inventory::interface::v1::Interface;
use core_model::schema::topology::forwarding::v1::Forwarding;
use core_model::{Identifier, Lookup, MacLookup, Observation, lists};
use prost::Message;

/// A link of an endpoint at a port of a forwarding device, before it becomes a link.
pub(crate) struct Placed<'a> {
    /// The forwarding device, by its index.
    pub(crate) switch: usize,
    /// The interface of the switch it was learned at.
    pub(crate) interface: &'a Interface,
    /// The endpoint, by its index.
    pub(crate) endpoint: usize,
    /// The entries it rests on, with the place of each in the order stored.
    pub(crate) evidence: Vec<(usize, String)>,
}

/// One entry of a device's forwarding table.
struct Entry<'a> {
    order: usize,
    observation: &'a Observation,
    reporter: usize,
    entry: Forwarding,
}

/// The links of endpoints, in the order of their first entry stored. `reported` holds each port,
/// as a device index and an interface index, at which a neighbour report of the device is in
/// force.
///
/// - The entries in force are the lists in force of `topology.forwarding/1` of each device, by
///   the order stored (§2).
/// - A forwarding device holds an entry in force that sets a MAC address (§3).
/// - An entry's MAC address names the one device that holds it as its own, by the lookup of
///   `core-model`, its interfaces and its entries in force of the status `self` among them; else
///   the one device that holds it as its `learned-mac` (§2).
/// - Only an entry of the status `learned` places a device, and only at an interface of its
///   reporter (§2).
/// - A port is an uplink where a neighbour report is in force, or where its device learned another
///   forwarding device (§4).
/// - A device that is no forwarding device, learned at one port that is no uplink, at no other
///   such port of any forwarding device, and at no interface its reporter does not have, is linked
///   at that port (§5).
pub(crate) fn placed<'a>(
    observations: &[Observation],
    devices: &Lookup<'a>,
    reported: &HashSet<(usize, u32)>,
) -> Vec<Placed<'a>> {
    let entries: Vec<Entry<'_>> = observations
        .iter()
        .enumerate()
        .filter(|(_, o)| o.is(kinds::FORWARDING))
        .filter_map(|(order, observation)| {
            Some(Entry {
                order,
                reporter: devices.index_of(&observation.subject)?,
                entry: Forwarding::decode(observation.payload.as_slice()).ok()?,
                observation,
            })
        })
        .collect();
    let entries = lists::in_force(entries, |e| (e.reporter, e.observation));
    let forwarding: HashSet<usize> = entries
        .iter()
        .filter(|e| !e.entry.mac.is_empty())
        .map(|e| e.reporter)
        .collect();
    let mut own = MacLookup::default();
    for (index, device) in devices.devices().iter().enumerate() {
        own.hold_device(&index, device);
    }
    for e in entries
        .iter()
        .filter(|e| e.entry.status == forwarding_status::SELF)
    {
        own.hold(e.reporter, &e.entry.mac);
    }
    let named = |mac: &str| {
        own.holder(mac)
            .copied()
            .or_else(|| devices.index_of(&[Identifier::of(identifier::LEARNED_MAC, mac)]))
    };
    // Each entry that places a device: its reporter, its interface, and the device it names.
    let learned: Vec<(&Entry<'_>, u32, usize)> = entries
        .iter()
        .filter(|e| e.entry.status == forwarding_status::LEARNED)
        .filter_map(|e| Some((e, e.entry.interface_index, named(&e.entry.mac)?)))
        .filter(|&(e, _, device)| device != e.reporter)
        .collect();
    let resolves = |reporter: usize, interface: u32| {
        devices.devices()[reporter]
            .interfaces
            .iter()
            .any(|i| i.index == interface)
    };
    let mut uplinks: HashSet<(usize, u32)> = reported.clone();
    uplinks.extend(
        learned
            .iter()
            .filter(|&&(e, interface, device)| {
                forwarding.contains(&device) && resolves(e.reporter, interface)
            })
            .map(|(e, interface, _)| (e.reporter, *interface)),
    );
    // An entry at an interface its reporter does not have counts as a place of its device, which
    // it never links (§5).
    let mut at: BTreeMap<usize, BTreeSet<(usize, u32)>> = BTreeMap::new();
    let mut evidence: BTreeMap<(usize, u32, usize), Vec<(usize, String)>> = BTreeMap::new();
    for &(e, interface, device) in &learned {
        if uplinks.contains(&(e.reporter, interface)) {
            continue;
        }
        at.entry(device)
            .or_default()
            .insert((e.reporter, interface));
        evidence
            .entry((e.reporter, interface, device))
            .or_default()
            .push((e.order, e.observation.id.clone()));
    }
    let mut placed: Vec<Placed<'a>> = evidence
        .into_iter()
        .filter(|((_, _, device), _)| at[device].len() == 1)
        .filter_map(|((switch, index, endpoint), evidence)| {
            let interfaces = &devices.devices()[switch].interfaces;
            Some(Placed {
                switch,
                interface: interfaces.iter().find(|i| i.index == index)?,
                endpoint,
                evidence,
            })
        })
        .collect();
    placed.sort_by_key(|p| p.evidence[0].0);
    placed
}
