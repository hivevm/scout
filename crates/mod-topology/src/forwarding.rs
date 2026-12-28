//! The links of forwarding entries (ARC-forwarding-links-only-beyond-doubt §2 to §9).
//!
//! - An endpoint: a forwarding device that learned it at a port that is no uplink, where no other
//!   forwarding device or port learned it at a port that is no uplink, and none learned it at an
//!   interface it does not have (§5).
//! - Two switches: facing ports at which no neighbour protocol reports, from either side, each of
//!   which learned the other switch, where the switches each learned there are disjoint and
//!   together every other forwarding device of the scope, neither port would link to a third port,
//!   and neither switch learned another at an interface it does not have (§7, §8).

use std::collections::{BTreeMap, BTreeSet, HashSet};

use core_model::kinds::{self, forwarding_status, identifier};
use core_model::schema::inventory::interface::v1::Interface;
use core_model::schema::topology::forwarding::v1::Forwarding;
use core_model::{Identifier, Lookup, MacLookup, Observation, lists};
use prost::Message;

/// A link at a port of a forwarding device, before it becomes a link.
pub(crate) struct Placed<'a> {
    /// The forwarding device, by its index.
    pub(crate) switch: usize,
    /// The interface of the switch the far end was learned at.
    pub(crate) interface: &'a Interface,
    /// The device at the far end, by its index: an endpoint, or another forwarding device.
    pub(crate) far: usize,
    /// The interface of the far end where it is a forwarding device (§7), else none (§5).
    pub(crate) far_interface: Option<&'a Interface>,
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

/// The links of endpoints and of two switches, in the order of their first entry stored.
/// `reported` holds each port, as a device index and an interface index, at which a neighbour
/// report of the device is in force, or that a report in force of another device names as the
/// port of its neighbour.
///
/// - The entries in force are the lists in force of `topology.forwarding/1` of each device, by
///   the order stored (§2).
/// - A forwarding device holds an entry in force that sets a MAC address (§3).
/// - An entry's MAC address names the one device that holds it as its own, by the lookup of
///   `core-model`, its interfaces and its entries in force of the status `self` among them; else
///   the one device that holds it as its `learned-mac` (§2).
/// - Only an entry of the status `learned` places a device, and only at an interface of its
///   reporter (§2).
/// - A port is an uplink where it is `reported`, or where its device learned another forwarding
///   device (§4).
/// - A device that is no forwarding device, learned at one port that is no uplink, at no other
///   such port of any forwarding device, and at no interface its reporter does not have, is linked
///   at that port (§5).
/// - Two forwarding devices are linked at their ports as [`joined`] says (§7, §8).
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
    // Each entry that places a forwarding device at an interface of its reporter.
    let switches: Vec<(&Entry<'_>, u32, usize)> = learned
        .iter()
        .copied()
        .filter(|&(e, interface, device)| {
            forwarding.contains(&device) && resolves(e.reporter, interface)
        })
        .collect();
    // A forwarding device that learned another at an interface it does not have: its sets are in
    // doubt, so it is linked to no switch (§7).
    let doubted: HashSet<usize> = learned
        .iter()
        .filter(|&&(e, interface, device)| {
            forwarding.contains(&device) && !resolves(e.reporter, interface)
        })
        .map(|(e, _, _)| e.reporter)
        .collect();
    let mut uplinks: HashSet<(usize, u32)> = reported.clone();
    uplinks.extend(
        switches
            .iter()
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
            Some(Placed {
                switch,
                interface: interface_of(devices, switch, index)?,
                far: endpoint,
                far_interface: None,
                evidence,
            })
        })
        .collect();
    placed.extend(joined(&switches, &forwarding, reported, &doubted, devices));
    placed.sort_by_key(|p| p.evidence[0].0);
    placed
}

/// The interface of a device by its index.
fn interface_of<'a>(devices: &Lookup<'a>, device: usize, index: u32) -> Option<&'a Interface> {
    devices.devices()[device]
        .interfaces
        .iter()
        .find(|i| i.index == index)
}

/// The links of two forwarding devices, A at its port p and B at its port q, from the entries
/// `switches` that place a forwarding device at an interface of their reporter (§7 to §9):
///
/// - neither p nor q is `reported`;
/// - A learned B at p, and B learned A at q;
/// - no forwarding device that A learned at p is one that B learned at q;
/// - every forwarding device but A and B is one that A learned at p or B learned at q;
/// - neither p nor q would be linked so to another port;
/// - neither A nor B is `doubted`: it learned another forwarding device at an interface it does
///   not have.
///
/// The evidence is the entries of p that name B and those of q that name A. The end listed first
/// is the one whose entry was stored first.
fn joined<'a>(
    switches: &[(&Entry<'_>, u32, usize)],
    forwarding: &HashSet<usize>,
    reported: &HashSet<(usize, u32)>,
    doubted: &HashSet<usize>,
    devices: &Lookup<'a>,
) -> Vec<Placed<'a>> {
    let mut learned_at: BTreeMap<(usize, u32), BTreeSet<usize>> = BTreeMap::new();
    for &(e, interface, device) in switches {
        learned_at
            .entry((e.reporter, interface))
            .or_default()
            .insert(device);
    }
    // The cover runs over every forwarding device, A and B included. No port learned its own
    // device, so the cover places B in p's set and A in q's: that A learned B at p and B learned
    // A at q needs no condition of its own.
    let complementary = |(_, at_p): (&(usize, u32), &BTreeSet<usize>),
                         (_, at_q): (&(usize, u32), &BTreeSet<usize>)| {
        at_p.is_disjoint(at_q)
            && forwarding
                .iter()
                .all(|d| at_p.contains(d) || at_q.contains(d))
    };
    let ports: Vec<_> = learned_at
        .iter()
        .filter(|(port, _)| !reported.contains(port) && !doubted.contains(&port.0))
        .collect();
    // Each pair once. A port is never paired with itself: no entry that names its reporter places.
    let mut pairs: Vec<((usize, u32), (usize, u32))> = Vec::new();
    for (n, &p) in ports.iter().enumerate() {
        for &q in &ports[n + 1..] {
            if complementary(p, q) {
                pairs.push((*p.0, *q.0));
            }
        }
    }
    let mut count: BTreeMap<(usize, u32), usize> = BTreeMap::new();
    for &(p, q) in &pairs {
        *count.entry(p).or_default() += 1;
        *count.entry(q).or_default() += 1;
    }
    let evidence = |(reporter, interface): (usize, u32), named: usize| {
        switches
            .iter()
            .filter(move |&&(e, i, d)| e.reporter == reporter && i == interface && d == named)
            .map(|(e, _, _)| (e.order, e.observation.id.clone()))
    };
    pairs
        .into_iter()
        .filter(|(p, q)| count[p] == 1 && count[q] == 1)
        .filter_map(|(p, q)| {
            let mut at_p: Vec<_> = evidence(p, q.0).collect();
            let mut at_q: Vec<_> = evidence(q, p.0).collect();
            let (near, far) = if at_p.iter().min() <= at_q.iter().min() {
                (p, q)
            } else {
                (q, p)
            };
            at_p.append(&mut at_q);
            at_p.sort_unstable();
            Some(Placed {
                switch: near.0,
                interface: interface_of(devices, near.0, near.1)?,
                far: far.0,
                far_interface: Some(interface_of(devices, far.0, far.1)?),
                evidence: at_p,
            })
        })
        .collect()
}
