//! The lists in force (API-subject-data-ends-after-absence §28 to §30), the one rule by which every
//! domain
//! module reads its lists.
//!
//! A list is the observations of one key and one run. The key is the caller's: a domain module
//! gives the one it replaces by. A list is complete where each of its observations is complete.
//! A list's place in the order stored is the place of its first stored observation, and the later
//! place is the later list. No list is ordered by the time observed.
//!
//! The lists in force of a key are its last complete list and each incomplete list placed after
//! it, or, for a key without a complete list, each of its incomplete lists. An observation of a
//! list not in force is not in force.

use std::collections::{BTreeMap, HashMap};
use std::hash::Hash;

use crate::{Observation, kinds};

impl Observation {
    /// The run of its source, empty where it names no source.
    #[must_use]
    pub fn run(&self) -> &str {
        self.source.as_ref().map_or("", |s| s.run.as_str())
    }

    /// Whether it is of the kind of the given name and version.
    #[must_use]
    pub fn is(&self, (name, version): (&str, u32)) -> bool {
        self.kind
            .as_ref()
            .is_some_and(|k| k.name == name && k.version == version)
    }

    /// Whether it is a correction by hand: of a kind of [`kinds::BY_HAND`].
    #[must_use]
    pub fn is_by_hand(&self) -> bool {
        kinds::BY_HAND.iter().any(|&kind| self.is(kind))
    }
}

/// One list: whether it is complete, and its items by their place in the order stored.
struct List {
    key: usize,
    complete: bool,
    items: Vec<usize>,
}

/// The items in force, in the order stored. `items` come in the order stored, and `keyed` gives
/// the key of each, the caller's, and its observation.
pub fn in_force<T, K: Eq + Hash>(items: Vec<T>, keyed: impl Fn(&T) -> (K, &Observation)) -> Vec<T> {
    let mut keys: HashMap<K, usize> = HashMap::new();
    let mut by_list: BTreeMap<(usize, String), usize> = BTreeMap::new();
    // In the order of their places, as each list is met first at its place.
    let mut lists: Vec<List> = Vec::new();
    for (place, item) in items.iter().enumerate() {
        let (key, observation) = keyed(item);
        let count = keys.len();
        let key = *keys.entry(key).or_insert(count);
        let list = *by_list
            .entry((key, observation.run().to_owned()))
            .or_insert_with(|| {
                lists.push(List {
                    key,
                    complete: true,
                    items: Vec::new(),
                });
                lists.len() - 1
            });
        lists[list].complete &= observation.complete;
        lists[list].items.push(place);
    }
    let mut last_complete: Vec<Option<usize>> = vec![None; keys.len()];
    for (index, list) in lists.iter().enumerate() {
        if list.complete {
            last_complete[list.key] = Some(index);
        }
    }
    let mut kept = vec![false; items.len()];
    for (index, list) in lists.iter().enumerate() {
        if last_complete[list.key].is_none_or(|last| index >= last) {
            for &place in &list.items {
                kept[place] = true;
            }
        }
    }
    items
        .into_iter()
        .zip(kept)
        .filter_map(|(item, kept)| kept.then_some(item))
        .collect()
}
