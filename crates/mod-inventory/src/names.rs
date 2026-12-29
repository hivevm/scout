//! The identifiers of the devices: each device keeps the one it got when it was first seen
//! (API-subject-data-ends-after-absence).
//!
//! Each earlier device holds names: its identifier and its aliases. Each name rests on the
//! evidence it came with: an alias on the evidence of the side merged in with it, the identifier
//! on the rest of the device's evidence. A sighting continues the names whose evidence holds one
//! of its observations; the evidence outlives pruning, which keeps the latest state of each
//! subject. A sighting of an endpoint also continues the identifier of the earlier device that
//! holds its `learned-mac`, where exactly one does (API-endpoints-continued-by-their-device §6):
//! the list
//! of a later run replaces the entries the endpoint was founded on, so its evidence is no longer
//! in force.
//!
//! A sighting of a query continues the identifier of the earlier device whose `learned-mac` one of
//! its interfaces lists, where exactly one earlier device holds such a `learned-mac`, that device
//! is known by weak identifiers alone, no split by hand keeps the device of the sighting and that
//! device apart, and the group of the sighting continues no other earlier device
//! (API-endpoints-continued-by-their-device §11). So an endpoint keeps its identifier once its
//! device answers, also where the list the endpoint was founded on is no longer in force.
//!
//! - Each name goes to the group whose sighting seen first continues it. A name that no sighting
//!   continues any more stays with its device: with the group of its identifier, or else of its
//!   first alias continued.
//! - A group that gets names keeps the one seen first as its identifier, by the time each earlier
//!   device or alias was first seen, not by the order of the earlier results. The others become its
//!   aliases. So a merge keeps the identifier of the device seen first, and after a split by hand
//!   an alias goes with the side whose evidence it came with, never to the other side.
//! - A group that gets none, new or split off without an alias of its own, gets a new identifier
//!   from its anchor, as `anchor` in `output.rs` states it, not from the sighting that founded
//!   it alone. One handed out before is told apart by `~2`, `~3`, and so on.
//!
//! An alias then rests on the observations of the sightings that continue it, and of each later
//! sighting of the same subject that continues no name of the group. A device was first seen at
//! the earliest of its sightings and of the times of its names.

use std::collections::{BTreeMap, BTreeSet};

use core_model::kinds::identifier::{self, Strength, strength};
use core_model::{Alias, Device, DeviceId};

use crate::identity::{self, Holds};
use crate::sighting::{Correction, Id, Sighting};

/// A group of sightings to name.
pub(crate) struct Unnamed<'a> {
    /// Its sightings, by their index in the order seen, ascending.
    pub sightings: &'a [usize],
    /// The identifier a new device of it gets, before it is told apart.
    pub anchor: String,
}

/// The names of one group.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Named {
    pub id: DeviceId,
    pub aliases: Vec<Alias>,
    /// When its device was first seen.
    pub first_seen_ms: i64,
}

/// One identifier an earlier device holds, its own or an alias, with the evidence it came with.
struct Name<'a> {
    id: &'a DeviceId,
    first_seen_ms: i64,
    evidence: BTreeSet<&'a str>,
    /// The earlier device that holds it, by its index.
    device: usize,
}

/// The names the earlier devices hold, by the time each device was first seen, the identifier of
/// a device before its aliases.
pub(crate) struct Earlier<'a> {
    devices: &'a [Device],
    /// The splits by hand, which keep a sighting from continuing an earlier endpoint.
    splits: Vec<&'a Correction>,
    names: Vec<Name<'a>>,
    resting_on: BTreeMap<&'a str, usize>,
    /// The identifier of the one earlier device that holds a `learned-mac`, by its value; `None`
    /// where several do.
    learned: BTreeMap<&'a str, Option<usize>>,
}

impl<'a> Earlier<'a> {
    pub fn new(devices: &'a [Device], corrections: &'a [Correction]) -> Self {
        // A device of a store that kept no time holds 0 and comes first: it was derived before any
        // device that holds one.
        let mut by_time: Vec<usize> = (0..devices.len()).collect();
        by_time.sort_by_key(|&i| (devices[i].first_seen_ms, i));
        let mut names = Vec::new();
        let mut learned: BTreeMap<&str, Option<usize>> = BTreeMap::new();
        for i in by_time {
            let device = &devices[i];
            for id in &device.identifiers {
                if id.kind == identifier::LEARNED_MAC {
                    let own = names.len();
                    learned
                        .entry(id.value.as_str())
                        .and_modify(|held| *held = None)
                        .or_insert(Some(own));
                }
            }
            let of_aliases: BTreeSet<&str> = device
                .aliases
                .iter()
                .flat_map(|alias| alias.evidence.iter().map(String::as_str))
                .collect();
            names.push(Name {
                id: &device.id,
                first_seen_ms: device.first_seen_ms,
                evidence: device
                    .evidence
                    .iter()
                    .map(String::as_str)
                    .filter(|observation| !of_aliases.contains(observation))
                    .collect(),
                device: i,
            });
            names.extend(device.aliases.iter().map(|alias| Name {
                id: &alias.id,
                first_seen_ms: alias.first_seen_ms,
                evidence: alias.evidence.iter().map(String::as_str).collect(),
                device: i,
            }));
        }
        let mut resting_on = BTreeMap::new();
        for (n, name) in names.iter().enumerate() {
            for &observation in &name.evidence {
                resting_on.entry(observation).or_insert(n);
            }
        }
        Self {
            devices,
            splits: corrections.iter().filter(|c| c.split).collect(),
            names,
            resting_on,
            learned,
        }
    }

    /// The identifiers and aliases a sighting continues, by which a correction by hand names
    /// devices.
    pub fn devices_of(&self, sighting: &Sighting) -> BTreeSet<String> {
        self.continued_by(sighting)
            .into_iter()
            .map(|n| self.names[n].id.0.clone())
            .collect()
    }

    /// The names a sighting continues: those whose evidence holds one of its observations, and,
    /// of an endpoint's sighting, the identifier of the one earlier device that holds its
    /// `learned-mac`.
    fn continued_by(&self, sighting: &Sighting) -> BTreeSet<usize> {
        let learned = sighting
            .subject
            .iter()
            .filter(|(kind, _)| kind == identifier::LEARNED_MAC)
            .filter_map(|(_, value)| self.learned.get(value.as_str()).copied().flatten());
        sighting
            .observations
            .iter()
            .filter_map(|observation| self.resting_on.get(observation.as_str()).copied())
            .chain(learned)
            .collect()
    }

    /// The identifier of the earlier endpoint a sighting of a query continues by its interfaces,
    /// as far as the sighting decides it (API-endpoints-continued-by-their-device §11): one of its
    /// interfaces lists the `learned-mac` of exactly one earlier device, and that device is known
    /// by weak identifiers alone. Whether the group of the sighting continues no other earlier
    /// device, and whether a split by hand keeps the group and that device apart, [`name`]
    /// decides.
    fn endpoint_of(&self, sighting: &Sighting) -> Option<usize> {
        let mut held = BTreeSet::new();
        for mac in &sighting.interface_macs {
            match self.learned.get(mac.as_str()) {
                Some(Some(n)) => {
                    held.insert(*n);
                }
                Some(None) => return None,
                None => {}
            }
        }
        let mut held = held.into_iter();
        let n = held.next()?;
        if held.next().is_some() {
            return None;
        }
        let device = &self.devices[self.names[n].device];
        device
            .identifiers
            .iter()
            .all(|id| strength(&id.kind) < Strength::Medium)
            .then_some(n)
    }

    /// Whether a split by hand keeps what a group holds and the earlier device of a name apart.
    fn apart(&self, group: &Holds, n: usize) -> bool {
        let device = &self.devices[self.names[n].device];
        let of_device = Holds {
            ids: device
                .identifiers
                .iter()
                .map(|id| (id.kind.clone(), id.value.clone()))
                .collect(),
            devices: std::iter::once(&device.id)
                .chain(device.aliases.iter().map(|alias| &alias.id))
                .map(|id| id.0.clone())
                .collect(),
        };
        identity::split_forbids(&self.splits, group, &of_device)
    }
}

/// Names the groups from the names of the earlier devices; returns one per group, in order.
pub(crate) fn name(
    groups: &[Unnamed<'_>],
    sightings: &[Sighting],
    earlier: &Earlier<'_>,
) -> Vec<Named> {
    let names = &earlier.names;
    let mut continued: Vec<Vec<BTreeSet<usize>>> = groups
        .iter()
        .map(|group| {
            group
                .sightings
                .iter()
                .map(|&s| earlier.continued_by(&sightings[s]))
                .collect()
        })
        .collect();

    // A sighting of a query continues the earlier endpoint its interfaces name, where its group
    // continues no other earlier device and no split by hand keeps what the group's sightings
    // hold together and that endpoint apart (API-endpoints-continued-by-their-device §11).
    for (g, group) in groups.iter().enumerate() {
        let holds = holds_of(group, sightings);
        let by_interfaces: Vec<(usize, usize)> = group
            .sightings
            .iter()
            .enumerate()
            .filter_map(|(k, &s)| earlier.endpoint_of(&sightings[s]).map(|n| (k, n)))
            .filter(|&(_, n)| !earlier.apart(&holds, n))
            .collect();
        let devices: BTreeSet<usize> = continued[g]
            .iter()
            .flatten()
            .chain(by_interfaces.iter().map(|(_, n)| n))
            .map(|&n| names[n].device)
            .collect();
        if devices.len() == 1 {
            for (k, n) in by_interfaces {
                continued[g][k].insert(n);
            }
        }
    }

    // Each name to the group whose sighting seen first continues it.
    let mut first: Vec<Option<(usize, usize)>> = vec![None; names.len()];
    for (g, group) in groups.iter().enumerate() {
        for (k, &s) in group.sightings.iter().enumerate() {
            for &n in &continued[g][k] {
                if first[n].is_none_or(|seen| (s, g) < seen) {
                    first[n] = Some((s, g));
                }
            }
        }
    }
    let mut got: Vec<Vec<usize>> = vec![Vec::new(); groups.len()];
    for n in 0..names.len() {
        let holder = first[n].or_else(|| {
            (0..names.len())
                .filter(|&m| names[m].device == names[n].device)
                .find_map(|m| first[m])
        });
        if let Some((_, g)) = holder {
            got[g].push(n);
        }
    }

    let mut taken: BTreeSet<DeviceId> = names.iter().map(|name| name.id.clone()).collect();
    groups
        .iter()
        .enumerate()
        .map(|(g, group)| {
            let seen = sightings[group.sightings[0]].first_ms;
            let Some(&own) = got[g].iter().min_by_key(|&&n| (names[n].first_seen_ms, n)) else {
                return Named {
                    id: fresh(&group.anchor, &mut taken),
                    aliases: Vec::new(),
                    first_seen_ms: seen,
                };
            };
            let mut aliases: Vec<(usize, Vec<String>)> =
                sides(group, sightings, &continued[g], &got[g])
                    .into_iter()
                    .filter(|&(n, _)| n != own)
                    .collect();
            aliases.sort_by_key(|(n, _)| (names[*n].first_seen_ms, *n));
            Named {
                id: names[own].id.clone(),
                aliases: aliases
                    .into_iter()
                    .map(|(n, evidence)| Alias {
                        id: names[n].id.clone(),
                        first_seen_ms: names[n].first_seen_ms,
                        evidence,
                    })
                    .collect(),
                first_seen_ms: got[g]
                    .iter()
                    .map(|&n| names[n].first_seen_ms)
                    .filter(|&ms| ms != 0)
                    .fold(seen, i64::min),
            }
        })
        .collect()
}

/// What the sightings of a group hold together, as a correction by hand matches it.
fn holds_of(group: &Unnamed<'_>, sightings: &[Sighting]) -> Holds {
    Holds {
        ids: group
            .sightings
            .iter()
            .flat_map(|&s| sightings[s].all_ids())
            .collect(),
        devices: group
            .sightings
            .iter()
            .flat_map(|&s| sightings[s].devices.iter().cloned())
            .collect(),
    }
}

/// The observations on the side of each name a group got, empty where no sighting is: a sighting
/// that continues one of them is on its side, and any other on the side of the latest sighting of
/// its subject before it, if any.
fn sides(
    group: &Unnamed<'_>,
    sightings: &[Sighting],
    continued: &[BTreeSet<usize>],
    got: &[usize],
) -> BTreeMap<usize, Vec<String>> {
    let mut evidence: BTreeMap<usize, BTreeSet<String>> =
        got.iter().map(|&n| (n, BTreeSet::new())).collect();
    let mut latest: BTreeMap<&Vec<Id>, Option<usize>> = BTreeMap::new();
    for (k, &s) in group.sightings.iter().enumerate() {
        let sighting = &sightings[s];
        let side = continued[k]
            .iter()
            .copied()
            .find(|n| got.contains(n))
            .or_else(|| latest.get(&sighting.subject).copied().flatten());
        latest.insert(&sighting.subject, side);
        if let Some(observations) = side.and_then(|n| evidence.get_mut(&n)) {
            observations.extend(sighting.observations.iter().cloned());
        }
    }
    evidence
        .into_iter()
        .map(|(n, observations)| (n, observations.into_iter().collect()))
        .collect()
}

/// A new identifier from an anchor: the anchor, or, where handed out before, the anchor with `~2`,
/// `~3`, and so on.
fn fresh(anchor: &str, taken: &mut BTreeSet<DeviceId>) -> DeviceId {
    let mut id = DeviceId(anchor.to_owned());
    let mut n = 1;
    while taken.contains(&id) {
        n += 1;
        id = DeviceId(format!("{anchor}~{n}"));
    }
    taken.insert(id.clone());
    id
}
