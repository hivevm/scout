//! A repository that keeps everything in memory and loses it on exit.

use std::collections::{BTreeMap, HashMap};
use std::sync::{Mutex, MutexGuard, PoisonError};

use core_app::{
    Changes, Derivation, DeriveScope, Derived, DeviceFilter, ObservationQuery, Page, Paged,
    Repository, StoreError, Stored,
};
use core_model::{Batch, Device, Observation};

/// What makes two observations about the same thing: scope, subject, and kind.
type Key = (String, Vec<(String, String)>, String, u32);

#[derive(Default, Clone)]
struct State {
    observations: Vec<Observation>,
    last: HashMap<Key, (Vec<u8>, bool)>,
    derived: BTreeMap<DeriveScope, Derived>,
}

/// The repository in memory.
#[derive(Default)]
pub struct MemoryRepository {
    state: Mutex<State>,
}

impl MemoryRepository {
    /// An empty repository.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The state, also after a derivation panicked under the lock: `append` replaces the state
    /// only as its last step, so a unit of work that unwinds leaves it as it was.
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn key(observation: &Observation) -> Key {
    let mut subject: Vec<_> = observation
        .subject
        .iter()
        .map(|id| (id.kind.clone(), id.value.clone()))
        .collect();
    subject.sort();
    let (name, version) = observation
        .kind
        .as_ref()
        .map_or((String::new(), 0), |kind| (kind.name.clone(), kind.version));
    (observation.scope.clone(), subject, name, version)
}

impl Stored for State {
    fn observations(&self, query: &ObservationQuery) -> Result<Vec<Observation>, StoreError> {
        Ok(self
            .observations
            .iter()
            .filter(|o| query.scope.as_ref().is_none_or(|scope| &o.scope == scope))
            .cloned()
            .collect())
    }

    fn derived(&self, target: &DeriveScope) -> Result<Derived, StoreError> {
        Ok(self.derived.get(target).cloned().unwrap_or_default())
    }
}

impl Stored for MemoryRepository {
    fn observations(&self, query: &ObservationQuery) -> Result<Vec<Observation>, StoreError> {
        self.lock().observations(query)
    }

    fn derived(&self, target: &DeriveScope) -> Result<Derived, StoreError> {
        self.lock().derived(target)
    }
}

impl Repository for MemoryRepository {
    fn append(&self, batch: &Batch, derive: &Derivation<'_>) -> Result<Changes, StoreError> {
        let mut committed = self.lock();
        // The unit of work runs on a copy, which replaces the state only once all of it succeeded
        // (API-sqlite-transaction-per-batch §5).
        let mut state = committed.clone();
        let mut changes = Changes::default();
        for observation in &batch.observations {
            let state_now = (observation.payload.clone(), observation.complete);
            let last = state.last.insert(key(observation), state_now.clone());
            if last.as_ref() == Some(&state_now) {
                continue;
            }
            changes.stored.push(observation.id.clone());
            if !changes.scopes.contains(&observation.scope) {
                changes.scopes.push(observation.scope.clone());
            }
            state.observations.push(observation.clone());
        }
        for (scope, derived) in derive(&changes, &state)? {
            state.derived.insert(scope, derived);
        }
        *committed = state;
        Ok(changes)
    }

    fn devices(&self, filter: &DeviceFilter, page: Page) -> Result<Paged<Device>, StoreError> {
        let state = self.lock();
        let mut devices: Vec<_> = state
            .derived
            .values()
            .flat_map(|derived| &derived.devices)
            .filter(|d| filter.scope.as_ref().is_none_or(|scope| &d.scope == scope))
            .filter(|d| {
                filter
                    .id
                    .as_ref()
                    .is_none_or(|id| &d.id == id || d.aliases.iter().any(|alias| &alias.id == id))
            })
            .cloned()
            .collect();
        devices.sort_by(|a, b| a.id.cmp(&b.id));
        let total = devices.len();
        let items = devices
            .into_iter()
            .skip(page.offset)
            .take(page.limit)
            .collect();
        Ok(Paged { items, total })
    }
}
