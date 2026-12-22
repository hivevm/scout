//! The identifiers of the devices: each device keeps the one it got when it was first seen
//! (ARC-derivers-read-their-earlier-results).
//!
//! A group of sightings continues each earlier device whose evidence it shares; the evidence
//! outlives pruning, which keeps the latest state of each subject. The groups claim the
//! identifiers of the devices they continue in the order those were first seen, which is the order
//! of the earlier results: each group the first one that no group before it claimed. An earlier
//! device that a group continues but none claimed was merged into it; its identifier and its
//! aliases become aliases of the first group that continues it. A group that claims none, new or
//! split off, gets a new identifier from what founded it. Where that is an alias of a device it
//! continues, as after the undo of a merge, it takes the alias back; otherwise one handed out
//! before is told apart by `~2`, `~3`, and so on.
//!
//! The devices come in the order of the earlier devices they continue, and new ones after them in
//! the order founded, so that the order of the results stays the order first seen.

use std::collections::{BTreeMap, BTreeSet};

use core_model::{Device, DeviceId};

/// A group of sightings to name.
pub(crate) struct Unnamed {
    /// The observations its device rests on.
    pub evidence: BTreeSet<String>,
    /// The identifier a new device of it gets, before it is told apart.
    pub anchor: String,
}

/// The name of one group.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Named {
    /// The index of the group in the slice named.
    pub group: usize,
    pub id: DeviceId,
    pub aliases: Vec<DeviceId>,
}

/// Names the groups, given in the order founded, from the devices derived before; returns them in
/// the order of the results.
pub(crate) fn name(groups: &[Unnamed], earlier: &[Device]) -> Vec<Named> {
    let mut resting_on: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, device) in earlier.iter().enumerate() {
        for observation in &device.evidence {
            resting_on.entry(observation).or_default().push(i);
        }
    }
    let continues: Vec<BTreeSet<usize>> = groups
        .iter()
        .map(|group| {
            group
                .evidence
                .iter()
                .filter_map(|observation| resting_on.get(observation.as_str()))
                .flatten()
                .copied()
                .collect()
        })
        .collect();
    let mut order: Vec<usize> = (0..groups.len()).collect();
    order.sort_by_key(|&g| (continues[g].first().copied().unwrap_or(usize::MAX), g));

    let mut claimed = vec![false; earlier.len()];
    let mut ids: Vec<Option<DeviceId>> = vec![None; groups.len()];
    let mut aliases: Vec<BTreeSet<DeviceId>> = vec![BTreeSet::new(); groups.len()];
    for &g in &order {
        if let Some(&i) = continues[g].iter().find(|&&i| !claimed[i]) {
            claimed[i] = true;
            ids[g] = Some(earlier[i].id.clone());
            aliases[g].extend(earlier[i].aliases.iter().cloned());
        }
    }
    for &g in &order {
        for &i in &continues[g] {
            if !claimed[i] {
                claimed[i] = true;
                aliases[g].insert(earlier[i].id.clone());
                aliases[g].extend(earlier[i].aliases.iter().cloned());
            }
        }
    }

    let mut taken: BTreeSet<DeviceId> = earlier
        .iter()
        .flat_map(|d| std::iter::once(&d.id).chain(&d.aliases))
        .cloned()
        .collect();
    for &g in &order {
        if ids[g].is_some() {
            continue;
        }
        let base = &groups[g].anchor;
        let back = DeviceId(base.clone());
        if continues[g]
            .iter()
            .any(|&i| earlier[i].aliases.contains(&back))
            && let Some(holder) = order.iter().find(|&&h| aliases[h].contains(&back))
        {
            aliases[*holder].remove(&back);
            ids[g] = Some(back);
            continue;
        }
        let mut id = back;
        let mut n = 1;
        while taken.contains(&id) {
            n += 1;
            id = DeviceId(format!("{base}~{n}"));
        }
        taken.insert(id.clone());
        ids[g] = Some(id);
    }

    order
        .into_iter()
        .map(|g| Named {
            group: g,
            id: ids[g].clone().unwrap_or_default(),
            aliases: std::mem::take(&mut aliases[g]).into_iter().collect(),
        })
        .collect()
}
