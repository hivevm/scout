//! The latest location of each endpoint and its moves (ARC-moves-kept-by-the-topology §1 to §5).
//!
//! - The link in the state derived of an endpoint, listed in the topology, places the endpoint at
//!   its port: a location of now, with the VLAN its entries name where they name one, and the
//!   addresses its device lists as resolved to it (§1). No other link places it: neither one that
//!   reports give, nor one set by hand.
//! - Each device keeps its latest location from the earlier results, also where nothing places it
//!   now, marked left then; a location of now replaces it, marked placed (§2).
//! - While the forwarding device and the port stay, the latest location keeps every address it
//!   held, and the time it was first seen there (§2).
//! - A location of now that differs from the latest location in its forwarding device or port,
//!   in a VLAN where both are known, or in an address the latest location did not hold, records a
//!   move. Its time is the earliest `observed_at_ms` of the observations that show what differs,
//!   which are its evidence (§3, §4).
//! - A device without a location now records no move, and no move is dropped (§5, §6).

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use core_model::kinds;
use core_model::schema::topology::forwarding::v1::Forwarding;
use core_model::topology::{Location, Move, Place, PortRef, Topology};
use core_model::{DeviceId, Lookup, Observation};
use prost::Message;

use crate::forwarding::Placed;

/// An observation and its place in the order stored.
type Seen<'a> = (usize, &'a Observation);

/// Where a link of an endpoint places it now, and what shows it.
struct Now<'a> {
    device: DeviceId,
    place: Place,
    /// The forwarding entries that place it, each with the VLAN it names, 0 for none.
    entries: Vec<(Seen<'a>, u32)>,
    /// The resolution entries of each address resolved to it.
    resolutions: BTreeMap<String, Vec<Seen<'a>>>,
}

impl<'a> Now<'a> {
    fn entries(&self) -> impl Iterator<Item = Seen<'a>> + '_ {
        self.entries.iter().map(|&(seen, _)| seen)
    }
}

/// Adds to `topology` the latest location of each device and the moves, from the endpoints that
/// `placed` places where `topology` lists their link, and from the earlier results `earlier`.
pub(crate) fn record(
    topology: &mut Topology,
    placed: &[Placed<'_>],
    observations: &[Observation],
    devices: &Lookup<'_>,
    earlier: &Topology,
) {
    let by_id: HashMap<&str, Seen<'_>> = observations
        .iter()
        .enumerate()
        .map(|(order, o)| (o.id.as_str(), (order, o)))
        .collect();
    let evidence: HashSet<&[String]> = topology
        .links
        .iter()
        .map(|link| link.evidence.as_slice())
        .collect();
    let now: Vec<Now<'_>> = placed
        .iter()
        .filter(|p| p.far_interface.is_none())
        .map(|p| here(p, observations, devices, &by_id))
        .filter(|now| listed(&evidence, now))
        .collect();
    let mut latest: BTreeMap<DeviceId, Location> = earlier
        .locations
        .iter()
        .map(|l| {
            (
                l.device.clone(),
                Location {
                    placed: false,
                    ..l.clone()
                },
            )
        })
        .collect();
    topology.moves = earlier.moves.clone();
    for now in now {
        let location = match latest.get(&now.device) {
            None => Location {
                device: now.device.clone(),
                place: now.place.clone(),
                first_seen_ms: earliest(now.entries()),
                evidence: ids(now.entries()),
                placed: true,
                left_ms: None,
            },
            Some(before) => {
                let (location, shown) = after(before, &now);
                if !shown.is_empty() {
                    topology.moves.push(Move {
                        device: now.device.clone(),
                        before: before.place.clone(),
                        after: location.place.clone(),
                        at_ms: earliest(shown.iter().copied()),
                        evidence: ids(shown),
                    });
                }
                location
            }
        };
        latest.insert(now.device, location);
    }
    topology.locations = latest.into_values().collect();
}

/// The latest location after `now` placed the device whose latest location was `before`, and the
/// observations that show where it differs, empty where it does not, in the order stored.
fn after<'a>(before: &Location, now: &Now<'a>) -> (Location, Vec<Seen<'a>>) {
    // A port is its interface: a new name of the same interface is no move.
    let same_port = before.place.switch == now.place.switch
        && before.place.port.interface == now.place.port.interface;
    let mut shown: Vec<Seen<'a>> = Vec::new();
    if !same_port {
        shown.extend(now.entries());
    } else if let (Some(was), Some(is)) = (before.place.vlan, now.place.vlan)
        && was != is
    {
        shown.extend(
            now.entries
                .iter()
                .filter(|&&(_, vlan)| vlan == is)
                .map(|&(seen, _)| seen),
        );
    }
    for (address, resolutions) in &now.resolutions {
        if !before.place.addresses.contains(address) {
            shown.extend(resolutions);
        }
    }
    shown.sort_unstable_by_key(|&(order, _)| order);
    shown.dedup_by_key(|&mut (order, _)| order);
    let mut place = now.place.clone();
    let mut first_seen_ms = earliest(now.entries());
    if same_port {
        let held: BTreeSet<&String> = before
            .place
            .addresses
            .iter()
            .chain(&place.addresses)
            .collect();
        place.addresses = held.into_iter().cloned().collect();
        first_seen_ms = before.first_seen_ms;
    }
    let location = Location {
        device: now.device.clone(),
        place,
        first_seen_ms,
        evidence: ids(now.entries()),
        placed: true,
        left_ms: None,
    };
    (location, shown)
}

/// Where the link in the state derived of an endpoint places it.
fn here<'a>(
    placed: &Placed<'_>,
    observations: &'a [Observation],
    devices: &Lookup<'_>,
    by_id: &HashMap<&str, Seen<'a>>,
) -> Now<'a> {
    let device = &devices.devices()[placed.far];
    let entries: Vec<(Seen<'a>, u32)> = placed
        .evidence
        .iter()
        .map(|&(order, _)| {
            let observation = &observations[order];
            let vlan = Forwarding::decode(observation.payload.as_slice()).map_or(0, |e| e.vlan);
            ((order, observation), vlan)
        })
        .collect();
    let vlans: BTreeSet<u32> = entries
        .iter()
        .map(|&(_, vlan)| vlan)
        .filter(|&vlan| vlan != 0)
        .collect();
    let mut resolutions: BTreeMap<String, Vec<Seen<'a>>> = BTreeMap::new();
    for resolved in &device.resolved {
        let shown = resolutions.entry(resolved.address.clone()).or_default();
        shown.extend(
            resolved
                .evidence
                .iter()
                .filter_map(|id| by_id.get(id.as_str()).copied())
                .filter(|(_, o)| o.is(kinds::RESOLUTION)),
        );
    }
    Now {
        device: device.id.clone(),
        place: Place {
            switch: devices.devices()[placed.switch].id.clone(),
            port: PortRef {
                interface: Some(placed.interface.index),
                name: placed.interface.name.clone(),
            },
            vlan: (vlans.len() == 1).then(|| vlans.first().copied()).flatten(),
            addresses: resolutions.keys().cloned().collect(),
        },
        entries,
        resolutions,
    }
}

/// Whether the topology lists the link in the state derived of `now`, the one link whose evidence
/// is the forwarding entries that place it, by `evidence`, the evidence of each link it lists. A
/// link that reports give between the switch and the device stands instead of it, and a link set
/// by hand at its port hides it; then no link places the device (§1).
fn listed(evidence: &HashSet<&[String]>, now: &Now<'_>) -> bool {
    #[cfg(test)]
    crate::probes::count(&crate::probes::LISTED);
    evidence.contains(ids(now.entries()).as_slice())
}

/// The earliest `observed_at_ms` of the observations.
fn earliest<'a>(observations: impl IntoIterator<Item = Seen<'a>>) -> i64 {
    observations
        .into_iter()
        .map(|(_, o)| o.observed_at_ms)
        .min()
        .unwrap_or_default()
}

/// The identifiers of the observations.
fn ids<'a>(observations: impl IntoIterator<Item = Seen<'a>>) -> Vec<String> {
    observations
        .into_iter()
        .map(|(_, o)| o.id.clone())
        .collect()
}
