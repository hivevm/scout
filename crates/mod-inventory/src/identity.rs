//! The identity rules: which sightings are one device.
//!
//! Sightings are taken in the order they were seen. A strong or a medium identifier joins a
//! sighting to the device that holds it, unless a strong identifier contradicts or a split by hand
//! forbids it. A sighting with weak identifiers alone is recognized as the device that holds an
//! address it was asked at now, if their object identifiers agree or one is unknown, or else as
//! the device founded last of all those known by weak identifiers alone that were asked at one
//! of its addresses; it never joins two devices. A sighting of an endpoint, known by its
//! `learned-mac` alone, joins the device that holds that `learned-mac`, where exactly one does
//! (API-endpoints-joined-by-one-device §6).
//! A sighting with a stronger identifier claims only a device known by weak identifiers alone that
//! holds its address now. A merge by hand comes last and wins.
//!
//! A MAC address a device holds as its own names that device, by the [`MacLookup`] of
//! `core-model` (API-endpoints-joined-by-one-device §5): the sighting of an endpoint of that
//! MAC address
//! founds no device and joins none, where a sighting seen before it or of its run holds it. A
//! sighting holds a MAC address it read as its own for as long as a list in force of its subject
//! still lists it, so a later query of the device does not take it away. The times within one run
//! are those of its queries, which say nothing of which device came first. A
//! sighting of a query that no rule above joins, and whose interface lists the `learned-mac` of
//! exactly one device, joins that device while it is known by weak identifiers alone, no split
//! by hand keeps the two apart, and no sighting of a query has joined it yet (§8); the device
//! keeps its identifier.
//!
//! A merge records as its sides what does not move with an address, so that a split of one
//! against the other keeps the two devices apart in later runs, also where they move: the strong
//! and medium identifiers of each side, and the addresses it holds now only where it has none or
//! where both sides would be the same.
//!
//! A correction by hand may also name devices by the identifiers the inventory gave them. A
//! sighting holds the identifiers and aliases of the earlier devices it continues, and a device
//! those of its sightings, so such a side outlasts a move to another address.

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet, HashMap};

use core_model::MacLookup;
use core_model::kinds::identifier::{self, Strength, strength};

use crate::sighting::{Correction, Id, Side, Sighting};

/// What a device or a sighting holds, as a correction by hand matches it: its identifiers, and
/// the identifiers and aliases of the earlier devices it continues.
pub(crate) struct Holds {
    pub ids: BTreeSet<Id>,
    pub devices: BTreeSet<String>,
}

/// The strong kinds of identifier, each of which contradicts when two sides hold disjoint values.
const STRONG: [&str; 2] = [identifier::ENGINE_ID, identifier::SERIAL];

/// One merge as the rules decided it.
#[derive(Debug)]
pub(crate) struct Merge {
    pub by: Option<Id>,
    pub held: Vec<Id>,
    pub joined: Vec<Id>,
    pub evidence: BTreeSet<String>,
    pub by_hand: bool,
}

/// One device as a group of sightings.
#[derive(Debug, Default)]
pub(crate) struct Group {
    pub sightings: Vec<usize>,
    /// Its identifiers and every address it was asked at.
    pub ids: BTreeSet<Id>,
    pub subjects: BTreeSet<Vec<Id>>,
    pub object_id: String,
    pub merges: Vec<Merge>,
    /// The shared identifier, the other group, and the evidence of both sides.
    pub conflicts: Vec<(Id, usize, BTreeSet<String>)>,
    pub evidence: BTreeSet<String>,
    /// The identifiers and aliases of the earlier devices its sightings continue.
    pub devices: BTreeSet<String>,
    merged_into: Option<usize>,
}

impl Group {
    fn is_identified(&self) -> bool {
        self.ids
            .iter()
            .any(|(kind, _)| strength(kind) >= Strength::Medium)
    }
}

/// The devices and, for each address, the device that holds it now.
pub(crate) struct Assigned {
    pub groups: Vec<Group>,
    pub holders: BTreeMap<String, usize>,
    /// The groups the rules examined to place the sightings.
    #[cfg(test)]
    pub probes: usize,
}

struct Rules<'a> {
    sightings: &'a [Sighting],
    /// The sightings that hold each MAC address as their own, by their index.
    own: MacLookup<usize>,
    splits: Vec<&'a Correction>,
    groups: Vec<Group>,
    holders: BTreeMap<String, usize>,
    /// For each identifier, the groups whose identifiers held it, so that a sighting examines
    /// only the groups that share one of its identifiers. A group merged into another stays.
    holding: HashMap<Id, BTreeSet<usize>>,
    /// The groups examined to place the sightings, which a test counts.
    probes: Cell<usize>,
}

/// Whether two sets of identifiers hold disjoint values of one strong kind.
fn contradicts(a: &BTreeSet<Id>, b: &BTreeSet<Id>) -> bool {
    STRONG.iter().any(|kind| {
        let values = |ids: &BTreeSet<Id>| -> BTreeSet<String> {
            ids.iter()
                .filter(|(k, _)| k == kind)
                .map(|(_, v)| v.clone())
                .collect()
        };
        let (left, right) = (values(a), values(b));
        !left.is_empty() && !right.is_empty() && left.is_disjoint(&right)
    })
}

/// The strongest identifier two sets share that may merge, the smallest of its strength.
fn shared(a: &BTreeSet<Id>, b: &BTreeSet<Id>) -> Option<Id> {
    a.intersection(b)
        .filter(|(kind, _)| strength(kind) >= Strength::Medium)
        .max_by(|x, y| strength(&x.0).cmp(&strength(&y.0)).then(y.cmp(x)))
        .cloned()
}

/// The side of a split by hand a device or a sighting is on: `Some(false)` for `first`,
/// `Some(true)` for `second`. It is on a side when it holds every identifier and every device of
/// it. One that holds both is on the side that names devices, then of the stronger identifiers,
/// then of more identifiers, and on neither if both are alike.
fn side(holds: &Holds, split: &Correction) -> Option<bool> {
    let on = |side: &Side| {
        !side.is_empty() && side.ids.is_subset(&holds.ids) && side.devices.is_subset(&holds.devices)
    };
    let weight = |side: &Side| {
        let strongest = side.ids.iter().map(|(kind, _)| strength(kind)).max();
        (!side.devices.is_empty(), strongest, side.ids.len())
    };
    match (on(&split.first), on(&split.second)) {
        (true, false) => Some(false),
        (false, true) => Some(true),
        (true, true) => match weight(&split.first).cmp(&weight(&split.second)) {
            std::cmp::Ordering::Greater => Some(false),
            std::cmp::Ordering::Less => Some(true),
            std::cmp::Ordering::Equal => None,
        },
        (false, false) => None,
    }
}

/// The identifiers of a set that do not move with its address: its strong and medium ones.
fn fixed(ids: &BTreeSet<Id>) -> BTreeSet<Id> {
    ids.iter()
        .filter(|(kind, _)| strength(kind) >= Strength::Medium)
        .cloned()
        .collect()
}

/// The addresses of a set of identifiers.
fn addresses(ids: &BTreeSet<Id>) -> BTreeSet<Id> {
    ids.iter()
        .filter(|(kind, _)| kind == identifier::ADDRESS)
        .cloned()
        .collect()
}

/// The `learned-mac` identifiers of a set of identifiers.
fn learned(ids: &BTreeSet<Id>) -> BTreeSet<Id> {
    ids.iter()
        .filter(|(kind, _)| kind == identifier::LEARNED_MAC)
        .cloned()
        .collect()
}

/// The two sides a merge records, of what each side holds now, so that a split of one against
/// the other undoes it, also when the devices move. Each side is what does not move: its strong
/// and medium identifiers, or the addresses it holds now if it has none, or, an endpoint, its
/// `learned-mac`. Where both are the same, the addresses they hold now tell them apart, and the
/// undo lasts while each device stays at its address. Each side is thus contained in what its
/// device holds, which a split by hand matches.
///
/// `None` if a side is empty or both are the same, since no split tells such sides apart: then
/// the joining side holds nothing the device does not, and it is the device.
fn sides(held: &BTreeSet<Id>, joined: &BTreeSet<Id>) -> Option<(Vec<Id>, Vec<Id>)> {
    let side = |holds: &BTreeSet<Id>| {
        let fixed = fixed(holds);
        let addresses = addresses(holds);
        if !fixed.is_empty() {
            fixed
        } else if addresses.is_empty() {
            learned(holds)
        } else {
            addresses
        }
    };
    let (mut first, mut second) = (side(held), side(joined));
    if first == second {
        first.extend(addresses(held));
        second.extend(addresses(joined));
    }
    (!first.is_empty() && !second.is_empty() && first != second)
        .then(|| (first.into_iter().collect(), second.into_iter().collect()))
}

/// Whether a split by hand forbids one device to hold both: one is on its first side and the
/// other on its second.
pub(crate) fn split_forbids(splits: &[&Correction], a: &Holds, b: &Holds) -> bool {
    splits
        .iter()
        .any(|split| match (side(a, split), side(b, split)) {
            (Some(x), Some(y)) => x != y,
            _ => false,
        })
}

/// Whether a device holds an identifier or a device of a side.
fn touches(holds: &Holds, side: &Side) -> bool {
    !holds.ids.is_disjoint(&side.ids) || !holds.devices.is_disjoint(&side.devices)
}

impl<'a> Rules<'a> {
    /// Counts a group examined to place a sighting.
    fn probe(&self) {
        self.probes.set(self.probes.get() + 1);
    }

    /// Lists the group as holding each of the identifiers.
    fn index<'i>(&mut self, group: usize, ids: impl IntoIterator<Item = &'i Id>) {
        for id in ids {
            self.holding.entry(id.clone()).or_default().insert(group);
        }
    }

    /// The groups not merged into another that hold any of the identifiers, in the order founded.
    fn holding<'i>(&self, ids: impl IntoIterator<Item = &'i Id>) -> BTreeSet<usize> {
        ids.into_iter()
            .flat_map(|id| self.holding.get(id).into_iter().flatten().copied())
            .inspect(|_| self.probe())
            .filter(|&g| self.groups[g].merged_into.is_none())
            .collect()
    }

    fn find(&self, mut group: usize) -> usize {
        while let Some(next) = self.groups[group].merged_into {
            group = next;
        }
        group
    }

    /// The identifiers a group holds now: its identifiers, and of the addresses it was asked at,
    /// those no other group was asked at later. A correction by hand matches these.
    fn held(&self, group: usize) -> BTreeSet<Id> {
        self.groups[group]
            .ids
            .iter()
            .filter(|(kind, value)| {
                kind != identifier::ADDRESS
                    || self
                        .holders
                        .get(value)
                        .is_some_and(|&h| self.find(h) == group)
            })
            .cloned()
            .collect()
    }

    /// What a group holds now, as a correction by hand matches it.
    fn holds(&self, group: usize) -> Holds {
        Holds {
            ids: self.held(group),
            devices: self.groups[group].devices.clone(),
        }
    }

    /// What a sighting holds, as a correction by hand matches it.
    fn holds_of(&self, sighting: usize) -> Holds {
        let s = &self.sightings[sighting];
        Holds {
            ids: s.all_ids(),
            devices: s.devices.clone(),
        }
    }

    fn split_forbids(&self, a: &Holds, b: &Holds) -> bool {
        split_forbids(&self.splits, a, b)
    }

    fn sighting_evidence(&self, sighting: usize) -> BTreeSet<String> {
        self.sightings[sighting]
            .observations
            .iter()
            .cloned()
            .collect()
    }

    /// The observations of the earliest sighting of a group that carries an identifier.
    fn evidence_of(&self, group: usize, id: &Id) -> BTreeSet<String> {
        self.groups[group]
            .sightings
            .iter()
            .find(|&&s| self.sightings[s].all_ids().contains(id))
            .map(|&s| self.sighting_evidence(s))
            .unwrap_or_default()
    }

    fn conflict(&mut self, a: usize, b: usize, id: Id) {
        let mut evidence = self.evidence_of(a, &id);
        evidence.extend(self.evidence_of(b, &id));
        self.groups[a]
            .conflicts
            .push((id.clone(), b, evidence.clone()));
        self.groups[b].conflicts.push((id, a, evidence));
    }

    fn new_group(&mut self, sighting: usize) -> usize {
        let s = &self.sightings[sighting];
        self.groups.push(Group {
            sightings: vec![sighting],
            ids: s.all_ids(),
            subjects: BTreeSet::from([s.subject.clone()]),
            object_id: s.object_id().to_owned(),
            evidence: s.observations.iter().cloned().collect(),
            devices: s.devices.clone(),
            ..Group::default()
        });
        let group = self.groups.len() - 1;
        self.index(group, &s.all_ids());
        self.take_addresses(group, sighting);
        group
    }

    /// Adds a sighting to a group, and records a merge if its subject is new to the group.
    fn join(&mut self, group: usize, sighting: usize, by: Id) {
        let s = &self.sightings[sighting];
        let ids = s.all_ids();
        let g = &self.groups[group];
        let sides = sides(&self.held(group), &ids);
        if let Some((held, joined)) = sides.filter(|_| !g.subjects.contains(&s.subject)) {
            let mut evidence = self.evidence_of(group, &by);
            evidence.extend(self.sighting_evidence(sighting));
            let merge = Merge {
                by: Some(by),
                held,
                joined,
                evidence,
                by_hand: false,
            };
            self.groups[group].merges.push(merge);
        }
        self.index(group, &ids);
        let g = &mut self.groups[group];
        g.sightings.push(sighting);
        g.ids.extend(ids);
        g.subjects.insert(s.subject.clone());
        g.evidence.extend(s.observations.iter().cloned());
        g.devices.extend(s.devices.iter().cloned());
        if !s.object_id().is_empty() {
            g.object_id = s.object_id().to_owned();
        }
        self.take_addresses(group, sighting);
    }

    /// The group takes the addresses the sighting was asked at: it was seen there last.
    fn take_addresses(&mut self, group: usize, sighting: usize) {
        for address in &self.sightings[sighting].asked {
            self.holders.insert(address.clone(), group);
        }
    }

    /// Moves group `from` into group `into`, and records the merge, so that two devices never
    /// become one without a merge a split can undo.
    fn absorb(&mut self, into: usize, from: usize, merge: Merge) {
        let taken = std::mem::take(&mut self.groups[from]);
        self.groups[from].merged_into = Some(into);
        self.index(into, &taken.ids);
        let g = &mut self.groups[into];
        g.merges.push(merge);
        g.sightings.extend(taken.sightings);
        g.sightings.sort_unstable();
        g.ids.extend(taken.ids);
        g.subjects.extend(taken.subjects);
        g.merges.extend(taken.merges);
        g.conflicts.extend(taken.conflicts);
        g.evidence.extend(taken.evidence);
        g.devices.extend(taken.devices);
        if g.object_id.is_empty() {
            g.object_id = taken.object_id;
        }
    }

    /// The merge of group `from` into group `into` by an identifier both share, if a split can
    /// undo it.
    fn merge_of(&self, into: usize, from: usize, by: Id) -> Option<Merge> {
        let (held, joined) = sides(&self.held(into), &self.held(from))?;
        let mut evidence = self.evidence_of(into, &by);
        evidence.extend(self.evidence_of(from, &by));
        Some(Merge {
            by: Some(by),
            held,
            joined,
            evidence,
            by_hand: false,
        })
    }

    fn objects_agree(a: &str, b: &str) -> bool {
        a.is_empty() || b.is_empty() || a == b
    }

    /// The device that may recognize a sighting by an address it was asked at, and that address.
    /// It is the device that holds the address now, if it is known by weak identifiers alone or
    /// the sighting is. Failing that, a sighting with weak identifiers alone is recognized by the
    /// device founded last of all those known by weak identifiers alone that were asked at any
    /// address the sighting was asked at, such as one a split by hand keeps from the holder, with
    /// the first of those addresses both were asked at. Its object identifier must agree, or one
    /// of the two be unknown; a sighting without an answer of its own carries that of the last
    /// answer of its subject, so this is mostly the device asked there last.
    fn holder_for(&self, sighting: usize) -> Option<(usize, String)> {
        let s = &self.sightings[sighting];
        let ids = s.all_ids();
        let weak_sighting = !ids.iter().any(|(k, _)| strength(k) >= Strength::Medium);
        let may = |g: usize| {
            let group = &self.groups[g];
            Self::objects_agree(&group.object_id, s.object_id())
                && !self.split_forbids(&self.holds(g), &self.holds_of(sighting))
        };
        let holder = s.asked.iter().find_map(|address| {
            let g = self.find(*self.holders.get(address)?);
            let weak = weak_sighting || !self.groups[g].is_identified();
            (weak && may(g)).then(|| (g, address.clone()))
        });
        if holder.is_some() || !weak_sighting {
            return holder;
        }
        let asked: Vec<Id> = s
            .asked
            .iter()
            .map(|a| crate::sighting::address_id(a))
            .collect();
        let asked_at = |g: usize| {
            s.asked
                .iter()
                .zip(&asked)
                .find(|(_, id)| self.groups[g].ids.contains(id))
                .map(|(address, _)| address)
        };
        self.holding(&asked)
            .into_iter()
            .rev()
            .filter(|&g| !self.groups[g].is_identified() && may(g))
            .find_map(|g| asked_at(g).map(|address| (g, address.clone())))
    }

    /// The device that holds the `learned-mac` of a sighting, where exactly one does, and that
    /// identifier. It recognizes the sighting and merges no two devices.
    fn learned_holder(&self, sighting: usize) -> Option<(usize, Id)> {
        let id = self.sightings[sighting]
            .identifiers
            .iter()
            .find(|(kind, _)| kind == identifier::LEARNED_MAC)?;
        let mut holding = self.holding([id]).into_iter();
        let holder = holding.next()?;
        holding.next().is_none().then(|| (holder, id.clone()))
    }

    /// Whether the sighting is of an endpoint whose MAC address a device holds as its own: a
    /// sighting seen before it or of its run holds it (API-endpoints-joined-by-one-device §5).
    fn names_a_device(&self, sighting: usize) -> bool {
        let s = &self.sightings[sighting];
        s.subject
            .iter()
            .filter(|(kind, _)| kind == identifier::LEARNED_MAC)
            .flat_map(|(_, mac)| self.own.holders(mac))
            .any(|&holder| holder < sighting || self.sightings[holder].run == s.run)
    }

    /// The device known by weak identifiers alone whose `learned-mac` an interface of a sighting
    /// lists, where exactly one device holds such a `learned-mac`, no split by hand keeps the two
    /// apart, and no sighting of a query has joined it yet, and that identifier
    /// (API-endpoints-joined-by-one-device §8). A merge by hand comes after every sighting, so it
    /// joins no sighting of a query to the endpoint here.
    fn endpoint_for(&self, sighting: usize) -> Option<(usize, Id)> {
        let mut found: BTreeMap<usize, Id> = BTreeMap::new();
        for mac in &self.sightings[sighting].interface_macs {
            let id = (identifier::LEARNED_MAC.to_owned(), mac.clone());
            for g in self.holding([&id]) {
                found.entry(g).or_insert_with(|| id.clone());
            }
        }
        let mut found = found.into_iter();
        let (endpoint, by) = found.next()?;
        let may = found.next().is_none()
            && !self.groups[endpoint].is_identified()
            && !self.joined_by_a_query(endpoint)
            && !self.split_forbids(&self.holds(endpoint), &self.holds_of(sighting));
        may.then_some((endpoint, by))
    }

    /// Whether a sighting of a query, one whose subject is not a `learned-mac`, is of the device.
    fn joined_by_a_query(&self, group: usize) -> bool {
        self.groups[group].sightings.iter().any(|&s| {
            !self.sightings[s]
                .subject
                .iter()
                .any(|(kind, _)| kind == identifier::LEARNED_MAC)
        })
    }

    fn place(&mut self, sighting: usize) {
        if self.names_a_device(sighting) {
            return;
        }
        let s = &self.sightings[sighting];
        let ids = s.all_ids();
        let mut candidates: Vec<usize> = Vec::new();
        let mut contradicting: Vec<(usize, Id)> = Vec::new();
        let identifying = ids
            .iter()
            .filter(|(kind, _)| strength(kind) >= Strength::Medium);
        for g in self.holding(identifying) {
            let Some(by) = shared(&self.groups[g].ids, &ids) else {
                continue;
            };
            if contradicts(&self.groups[g].ids, &ids) {
                contradicting.push((g, by));
            } else if !self.split_forbids(&self.holds(g), &self.holds_of(sighting)) {
                candidates.push(g);
            }
        }
        let holds_address = |g: &usize| {
            s.asked
                .iter()
                .any(|a| self.holders.get(a).is_some_and(|&h| self.find(h) == *g))
        };
        candidates.sort_by_key(|g| (!holds_address(g), *g));
        let target = if let Some(&first) = candidates.first() {
            let by = shared(&self.groups[first].ids, &ids).unwrap_or_default();
            self.join(first, sighting, by);
            for &other in &candidates[1..] {
                let Some(by) = shared(&self.groups[first].ids, &self.groups[other].ids) else {
                    continue;
                };
                let (a, b) = (&self.groups[first].ids, &self.groups[other].ids);
                if contradicts(a, b) {
                    self.conflict(first, other, by);
                } else if !self.split_forbids(&self.holds(first), &self.holds(other)) {
                    // Two devices no split tells apart stay apart: the first holds the addresses
                    // the sighting was asked at, so that needs a subject that names no address.
                    if let Some(merge) = self.merge_of(first, other, by) {
                        self.absorb(first, other, merge);
                    }
                }
            }
            first
        } else if let Some((holder, address)) = self.holder_for(sighting) {
            let by = crate::sighting::address_id(&address);
            self.join(holder, sighting, by);
            holder
        } else if let Some((holder, by)) = self.learned_holder(sighting) {
            self.join(holder, sighting, by);
            holder
        } else if let Some((endpoint, by)) = self.endpoint_for(sighting) {
            self.join(endpoint, sighting, by);
            endpoint
        } else {
            self.new_group(sighting)
        };
        for (g, by) in contradicting {
            let g = self.find(g);
            if g != target {
                self.conflict(target, g, by);
            }
        }
    }

    /// Applies a merge by hand: every device holding an identifier or a device of either side
    /// becomes one, also where one side matches no device. Each derivation applies the stored
    /// correction again. A device that comes to hold a side no device held before joins the
    /// others in the next derivation.
    fn merge_by_hand(&mut self, correction: &Correction) {
        let holding = |side: &Side| -> BTreeSet<usize> {
            (0..self.groups.len())
                .filter(|&g| self.groups[g].merged_into.is_none())
                .filter(|&g| touches(&self.holds(g), side))
                .collect()
        };
        let mut all = holding(&correction.first);
        all.extend(holding(&correction.second));
        let mut all = all.into_iter();
        let Some(into) = all.next() else { return };
        for from in all {
            let merge = Merge {
                by: None,
                held: correction.first.ids.iter().cloned().collect(),
                joined: correction.second.ids.iter().cloned().collect(),
                evidence: BTreeSet::from([correction.observation.clone()]),
                by_hand: true,
            };
            self.absorb(into, from, merge);
        }
    }
}

/// Assigns each sighting to a device by the identity rules.
pub(crate) fn assign(sightings: &[Sighting], corrections: &[Correction]) -> Assigned {
    let mut own = MacLookup::default();
    for (index, s) in sightings.iter().enumerate() {
        for mac in s.own_mac_addresses() {
            own.hold(index, mac);
        }
    }
    let mut rules = Rules {
        sightings,
        own,
        splits: corrections.iter().filter(|c| c.split).collect(),
        groups: Vec::new(),
        holders: BTreeMap::new(),
        holding: HashMap::new(),
        probes: Cell::new(0),
    };
    for sighting in 0..sightings.len() {
        rules.place(sighting);
    }
    for correction in corrections.iter().filter(|c| !c.split) {
        rules.merge_by_hand(correction);
    }
    let holders = rules
        .holders
        .iter()
        .map(|(address, &g)| (address.clone(), rules.find(g)))
        .collect();
    let finals: Vec<usize> = (0..rules.groups.len()).map(|g| rules.find(g)).collect();
    let mut groups = rules.groups;
    for (g, group) in groups.iter_mut().enumerate() {
        let mut seen = BTreeSet::new();
        group.conflicts = std::mem::take(&mut group.conflicts)
            .into_iter()
            .map(|(id, other, evidence)| (id, finals[other], evidence))
            .filter(|(id, other, _)| *other != g && seen.insert((id.clone(), *other)))
            .collect();
    }
    Assigned {
        groups,
        holders,
        #[cfg(test)]
        probes: rules.probes.get(),
    }
}

impl Assigned {
    /// The groups that are devices, with their index.
    pub fn devices(&self) -> impl Iterator<Item = (usize, &Group)> {
        self.groups
            .iter()
            .enumerate()
            .filter(|(_, g)| g.merged_into.is_none())
    }
}

#[cfg(test)]
mod tests {
    use core_model::schema::discovery::reachable::v1::Reachable;
    use core_model::schema::inventory::interface::v1::Interface;
    use core_model::schema::topology::forwarding::v1::Forwarding;
    use core_model::{Identifier, Kind, Observation, Source};
    use prost::Message;

    use super::assign;
    use crate::sighting;

    /// An observation of the device `i` in the run at the time, the `n`th of its query. The device
    /// answers at an address of RFC 3849 for documentation, by an engine ID made up of `i`.
    fn of(
        (run, at_ms): (&str, i64),
        i: usize,
        n: usize,
        kind: &str,
        payload: Vec<u8>,
    ) -> Observation {
        Observation {
            id: format!("{run}/{i}/{n}"),
            source: Some(Source {
                collector: "c1".into(),
                adapter: "test".into(),
                run: run.into(),
            }),
            observed_at_ms: at_ms,
            scope: "lab".into(),
            subject: vec![
                Identifier::of("address", &address(i)),
                Identifier::of("engine-id", &format!("80000000{i:08x}")),
            ],
            kind: Some(Kind::of(kind, 1)),
            complete: true,
            payload,
        }
    }

    fn address(i: usize) -> String {
        format!("2001:db8::{i:x}")
    }

    /// A run over `count` devices of the shape of the load test with ten endpoints: each answers,
    /// has an interface of its own MAC address, and its forwarding table learned ten MAC addresses
    /// of endpoints no device holds, each locally administered.
    fn run(count: usize, run: (&str, i64)) -> Vec<Observation> {
        let mac = |i: usize, e: usize| format!("02:00:00:{:02x}:{:02x}:{e:02x}", i >> 8, i & 0xff);
        let mut observations = Vec::new();
        for i in 0..count {
            let reachable = Reachable {
                address: address(i),
            };
            observations.push(of(
                run,
                i,
                0,
                "discovery.reachable",
                reachable.encode_to_vec(),
            ));
            let interface = Interface {
                index: 1,
                name: "port1".into(),
                mac: mac(i, 0),
                ..Interface::default()
            };
            observations.push(of(
                run,
                i,
                1,
                "inventory.interface",
                interface.encode_to_vec(),
            ));
            for e in 1..=10 {
                let entry = Forwarding {
                    mac: mac(i, e),
                    interface_index: 1,
                    bridge_port: 1,
                    vlan: 0,
                    status: "learned".into(),
                };
                observations.push(of(
                    run,
                    i,
                    1 + e,
                    "topology.forwarding",
                    entry.encode_to_vec(),
                ));
            }
        }
        observations
    }

    /// The groups examined, and the devices, over `count` devices: the first run founds them, and
    /// a second recognizes each.
    fn placed(count: usize) -> (usize, usize) {
        let mut observations = run(count, ("r1", 1_000));
        observations.extend(run(count, ("r2", 2_000)));
        let read = sighting::read(&observations);
        let assigned = assign(&read.sightings, &read.corrections);
        (assigned.probes, assigned.devices().count())
    }

    // Verifies: Q-5
    #[test]
    fn twice_the_devices_founded_examine_at_most_two_and_a_half_times_the_groups() {
        let (small, founded) = placed(50);
        let (large, founded_twice) = placed(100);
        assert_eq!((founded, founded_twice), (50 * 11, 100 * 11));
        assert!(
            small > 0 && large * 2 <= small * 5,
            "{small} groups examined for 50 devices, {large} for 100"
        );
    }
}
