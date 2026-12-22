//! The identifiers of the devices: each device keeps the one it got when it was first seen
//! (ARC-derivers-read-their-earlier-results).
//!
//! A group of sightings continues each earlier device whose evidence it shares; the evidence
//! outlives pruning, which keeps the latest state of each subject. The groups claim the
//! identifiers of the devices they continue in the order those were first seen, by the time each
//! earlier device holds, not by the order of the earlier results: each group the first one that no
//! group before it claimed, and of groups that continue the same device the one seen first. An
//! earlier device that a group continues but none claimed was merged into it; its identifier and
//! its aliases become aliases of the first group that continues it. A group that claims none, new
//! or split off, gets a new identifier from what founded it. Where that is an alias of a device it
//! continues, as after the undo of a merge, it takes the alias back; otherwise one handed out
//! before is told apart by `~2`, `~3`, and so on.
//!
//! A device was first seen at the earliest of its sightings and of the times of the earlier
//! devices whose identifier it claims or holds as an alias. A device split off claims none, so it
//! does not take the time of the device it was split from.

use std::collections::{BTreeMap, BTreeSet};

use core_model::{Device, DeviceId};

/// A group of sightings to name.
pub(crate) struct Unnamed {
    /// The observations its device rests on.
    pub evidence: BTreeSet<String>,
    /// The identifier a new device of it gets, before it is told apart.
    pub anchor: String,
    /// When its earliest sighting was seen, in milliseconds since the Unix epoch.
    pub first_ms: i64,
}

/// The name of one group.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Named {
    /// The index of the group in the slice named.
    pub group: usize,
    pub id: DeviceId,
    pub aliases: Vec<DeviceId>,
    /// When its device was first seen.
    pub first_seen_ms: i64,
}

/// Names the groups, given in the order founded, from the devices derived before; returns them in
/// the order they claimed, new devices last.
pub(crate) fn name(groups: &[Unnamed], earlier: &[Device]) -> Vec<Named> {
    // The earlier devices by the time first seen. A device of a store that kept no time holds 0
    // and comes first: it was derived before any device that has one.
    let mut by_time: Vec<usize> = (0..earlier.len()).collect();
    by_time.sort_by_key(|&i| (earlier[i].first_seen_ms, i));
    let earlier: Vec<&Device> = by_time.iter().map(|&i| &earlier[i]).collect();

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
    order.sort_by_key(|&g| {
        let first = continues[g].first().copied().unwrap_or(usize::MAX);
        (first, groups[g].first_ms, g)
    });

    let mut claimed = vec![false; earlier.len()];
    let mut ids: Vec<Option<DeviceId>> = vec![None; groups.len()];
    let mut aliases: Vec<BTreeSet<DeviceId>> = vec![BTreeSet::new(); groups.len()];
    let mut first_seen: Vec<i64> = groups.iter().map(|group| group.first_ms).collect();
    for &g in &order {
        if let Some(&i) = continues[g].iter().find(|&&i| !claimed[i]) {
            claimed[i] = true;
            ids[g] = Some(earlier[i].id.clone());
            aliases[g].extend(earlier[i].aliases.iter().cloned());
            first_seen[g] = earliest(first_seen[g], earlier[i]);
        }
    }
    for &g in &order {
        for &i in &continues[g] {
            if !claimed[i] {
                claimed[i] = true;
                aliases[g].insert(earlier[i].id.clone());
                aliases[g].extend(earlier[i].aliases.iter().cloned());
                first_seen[g] = earliest(first_seen[g], earlier[i]);
            }
        }
    }

    // A group that claims none and continues a device that holds its anchor as an alias takes it
    // back, as after the undo of a merge.
    for &g in &order {
        if ids[g].is_some() {
            continue;
        }
        let back = DeviceId(groups[g].anchor.clone());
        if continues[g]
            .iter()
            .any(|&i| earlier[i].aliases.contains(&back))
            && let Some(holder) = order.iter().find(|&&h| aliases[h].contains(&back))
        {
            aliases[*holder].remove(&back);
            ids[g] = Some(back);
        }
    }

    // Each group still without one gets a new identifier here, so that every group has one.
    let mut taken: BTreeSet<DeviceId> = earlier
        .iter()
        .flat_map(|d| std::iter::once(&d.id).chain(&d.aliases))
        .cloned()
        .collect();
    order
        .into_iter()
        .map(|g| {
            let id = match ids[g].take() {
                Some(id) => id,
                None => fresh(&groups[g].anchor, &mut taken),
            };
            Named {
                group: g,
                id,
                aliases: std::mem::take(&mut aliases[g]).into_iter().collect(),
                first_seen_ms: first_seen[g],
            }
        })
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

/// The earlier of a time and the time an earlier device was first seen, where its store kept one.
fn earliest(ms: i64, device: &Device) -> i64 {
    if device.first_seen_ms == 0 {
        ms
    } else {
        ms.min(device.first_seen_ms)
    }
}
