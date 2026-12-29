//! What the repository stores of a batch: an observation only where it changes the lists in force
//! of its key (API-subject-data-ends-after-absence §31). Each adapter keeps its own storage and
//! finds the
//! lists in force of a key there; this decides, for both, what of a batch changes them.

use std::collections::BTreeMap;

use core_model::{Batch, Observation};

/// The lists in force of one key of the repository.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InForce {
    /// The payloads of its last complete list, sorted; none for a key without a complete list.
    pub complete: Option<Vec<Vec<u8>>>,
    /// The payloads of the observations in force of the incomplete lists after it.
    pub incomplete: Vec<Vec<u8>>,
}

impl InForce {
    fn holds(&self, payload: &[u8]) -> bool {
        self.complete
            .iter()
            .flatten()
            .chain(&self.incomplete)
            .any(|p| p == payload)
    }
}

/// How an observation of a batch is stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Store {
    /// Not at all: it changes no list in force.
    Not,
    /// As an entry of the complete list of its key that the batch stores, which replaces the
    /// lists in force before it.
    Complete,
    /// As an observation of an incomplete list, which adds to the lists in force.
    Incomplete,
}

/// What a batch stores, and the lists in force after it.
#[derive(Debug)]
pub struct ToStore<K> {
    /// How each observation of the batch is stored, in the order of the batch.
    pub each: Vec<Store>,
    /// The lists in force after the batch of each key it names.
    pub in_force: BTreeMap<K, InForce>,
}

/// A list of a batch: the observations of one key and one run, by their place in the batch.
struct List<K> {
    key: K,
    complete: bool,
    members: Vec<usize>,
}

/// Decides what of a batch the repository stores (API-subject-data-ends-after-absence §31). `key`
/// gives
/// the repository's key of an observation, and `in_force` the lists in force of a key as stored
/// before the batch.
///
/// The lists of the batch take their places by their first observations, and each key's are
/// compared in that order with the lists in force before them, those of the batch included:
///
/// - a complete list is stored whole where it differs from the last complete list before it, in
///   any order of its payloads, or where an incomplete list is in force; otherwise not at all. A
///   complete list stored replaces what the lists of its key placed before it in the batch store,
///   as they are not in force after the batch;
/// - an incomplete list adds each observation whose payload no observation in force has. A list
///   that holds a complete observation as well is stored whole or not at all, so that it stays
///   incomplete.
///
/// # Errors
///
/// Fails where `in_force` does.
pub fn to_store<K: Ord + Clone, E>(
    batch: &Batch,
    key: impl Fn(&Observation) -> K,
    mut in_force: impl FnMut(&K) -> Result<InForce, E>,
) -> Result<ToStore<K>, E> {
    let observations = &batch.observations;
    let mut by_list: BTreeMap<(K, &str), usize> = BTreeMap::new();
    let mut lists: Vec<List<K>> = Vec::new();
    for (place, observation) in observations.iter().enumerate() {
        let key = key(observation);
        let list = *by_list
            .entry((key.clone(), observation.run()))
            .or_insert_with(|| {
                lists.push(List {
                    key,
                    complete: true,
                    members: Vec::new(),
                });
                lists.len() - 1
            });
        lists[list].complete &= observation.complete;
        lists[list].members.push(place);
    }
    let mut by_key: BTreeMap<K, Vec<&List<K>>> = BTreeMap::new();
    for list in &lists {
        by_key.entry(list.key.clone()).or_default().push(list);
    }
    let payload = |place: usize| observations[place].payload.clone();
    let mut each = vec![Store::Not; observations.len()];
    let mut after = BTreeMap::new();
    for (key, lists) in by_key {
        let mut state = in_force(&key)?;
        // What the lists of the key placed so far store, until a later complete list replaces it.
        let mut stored: Vec<(usize, Store)> = Vec::new();
        for list in lists {
            if list.complete {
                let mut payloads: Vec<Vec<u8>> = list.members.iter().map(|&p| payload(p)).collect();
                payloads.sort();
                if state.complete.as_ref() == Some(&payloads) && state.incomplete.is_empty() {
                    continue;
                }
                stored = list.members.iter().map(|&p| (p, Store::Complete)).collect();
                state = InForce {
                    complete: Some(payloads),
                    incomplete: Vec::new(),
                };
            } else if list.members.iter().any(|&p| observations[p].complete) {
                if list
                    .members
                    .iter()
                    .all(|&p| state.holds(&observations[p].payload))
                {
                    continue;
                }
                for &place in &list.members {
                    stored.push((place, Store::Incomplete));
                    state.incomplete.push(payload(place));
                }
            } else {
                for &place in &list.members {
                    if !state.holds(&observations[place].payload) {
                        stored.push((place, Store::Incomplete));
                        state.incomplete.push(payload(place));
                    }
                }
            }
        }
        for (place, store) in stored {
            each[place] = store;
        }
        after.insert(key, state);
    }
    Ok(ToStore {
        each,
        in_force: after,
    })
}
