//! A repository that keeps everything in memory and loses it on exit.

use std::collections::{BTreeMap, HashMap};
use std::sync::{Mutex, MutexGuard};

use core_app::{
    Changes, DeriveScope, Derived, DeviceFilter, ObservationQuery, Page, Paged, Repository,
    StoreError,
};
use core_model::{Batch, Device, Observation};

/// What makes two observations about the same thing: scope, subject, and kind.
type Key = (String, Vec<(String, String)>, String, u32);

#[derive(Default)]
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

    fn lock(&self) -> Result<MutexGuard<'_, State>, StoreError> {
        self.state
            .lock()
            .map_err(|_| StoreError("a writer panicked".into()))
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

impl Repository for MemoryRepository {
    fn append(&self, batch: &Batch) -> Result<Changes, StoreError> {
        let mut state = self.lock()?;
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
        Ok(changes)
    }

    fn observations(&self, query: &ObservationQuery) -> Result<Vec<Observation>, StoreError> {
        let state = self.lock()?;
        Ok(state
            .observations
            .iter()
            .filter(|o| query.scope.as_ref().is_none_or(|scope| &o.scope == scope))
            .filter(|o| query.kind.is_none() || o.kind == query.kind)
            .cloned()
            .collect())
    }

    fn replace_derived(&self, scope: &DeriveScope, derived: Derived) -> Result<(), StoreError> {
        self.lock()?.derived.insert(scope.clone(), derived);
        Ok(())
    }

    fn devices(&self, filter: &DeviceFilter, page: Page) -> Result<Paged<Device>, StoreError> {
        let state = self.lock()?;
        let mut devices: Vec<_> = state
            .derived
            .values()
            .flat_map(|derived| &derived.devices)
            .filter(|d| filter.scope.as_ref().is_none_or(|scope| &d.scope == scope))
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
