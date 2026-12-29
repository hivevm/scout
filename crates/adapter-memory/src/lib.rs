//! A repository that keeps everything in memory and loses it on exit. It has no prune, so it
//! keeps no last answer and ends no subject: nothing it holds outlives its process
//! (API-subject-data-ends-after-absence §34, *Latitude*).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use core_app::{
    Changes, Clock, CredentialStore, Derivation, DeriveScope, Derived, DeviceFilter, InForce,
    LinkFilter, LocationFilter, ObservationQuery, Page, Paged, Repository, Role, ScopedLink,
    ScopedLocation, ScopedMove, SealedCredential, Store, StoreError, Stored, Token, TokenChange,
    TokenHash, Tokens, stamp, to_store,
};
use core_model::{Batch, Device, DeviceId, Name, Observation, Scope};

/// What makes two observations about the same thing: scope, subject, and kind.
type Key = (String, Vec<(String, String)>, String, u32);

#[derive(Default, Clone)]
struct State {
    observations: Vec<Observation>,
    /// The lists in force of each key (API-subject-data-ends-after-absence §29).
    in_force: BTreeMap<Key, InForce>,
    derived: BTreeMap<DeriveScope, Derived>,
    /// The scopes stored in since their last derivation (API-subject-data-ends-after-absence §4).
    marked: BTreeSet<String>,
    scopes: BTreeMap<Name, Scope>,
    tokens: BTreeMap<Name, Token>,
    credentials: BTreeMap<String, SealedCredential>,
    check_value: Option<Vec<u8>>,
}

/// The repository in memory.
pub struct MemoryRepository {
    state: Mutex<State>,
    clock: Arc<dyn Clock>,
}

/// The clock of the system.
struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> SystemTime {
        SystemTime::now()
    }
}

impl Default for MemoryRepository {
    fn default() -> Self {
        Self::with_clock(Arc::new(SystemClock))
    }
}

impl MemoryRepository {
    /// An empty repository that takes the time from the clock of the system.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// An empty repository that takes the time it stamps a latest location with from `clock`
    /// (ARC-moves-kept-by-the-topology §2).
    #[must_use]
    pub fn with_clock(clock: Arc<dyn Clock>) -> Self {
        Self {
            state: Mutex::default(),
            clock,
        }
    }

    /// The state, also after a derivation panicked under the lock: `derive` replaces results
    /// only once the derivation returned, so a unit of work that unwinds leaves it as it was.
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
    fn append(&self, batch: &Batch) -> Result<Changes, StoreError> {
        let mut state = self.lock();
        // Only the decision of what to store can fail, and it changes nothing, so a failed append
        // leaves the state as it was (API-subject-data-ends-after-absence §4, §6).
        let decided = to_store(batch, key, |key| {
            Ok::<_, StoreError>(state.in_force.get(key).cloned().unwrap_or_default())
        })?;
        state.in_force.extend(decided.in_force);
        let mut changes = Changes::default();
        for (observation, store) in batch.observations.iter().zip(decided.each) {
            if store == Store::Not {
                continue;
            }
            changes.stored.push(observation.id.clone());
            if !changes.scopes.contains(&observation.scope) {
                changes.scopes.push(observation.scope.clone());
            }
            state.observations.push(observation.clone());
        }
        state.marked.extend(changes.scopes.iter().cloned());
        Ok(changes)
    }

    fn derive(&self, scope: &str, derive: &Derivation<'_>) -> Result<bool, StoreError> {
        let mut state = self.lock();
        if !state.marked.contains(scope) {
            return Ok(false);
        }
        // The derivation reads the state and changes nothing; its results replace those of the
        // state only once it succeeded, so one that fails or unwinds leaves results and mark as
        // they were (API-subject-data-ends-after-absence §5, §6).
        let results = derive(scope, &*state)?;
        let now_ms = millis(self.clock.now());
        for (target, mut derived) in results {
            let before = state
                .derived
                .get(&target)
                .map(|d| &d.topology.locations[..]);
            stamp(
                &mut derived.topology.locations,
                before.unwrap_or(&[]),
                now_ms,
            );
            state.derived.insert(target, derived);
        }
        state.marked.remove(scope);
        Ok(true)
    }

    fn marked(&self) -> Result<Vec<String>, StoreError> {
        Ok(self.lock().marked.iter().cloned().collect())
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

    fn links(&self, filter: &LinkFilter, page: Page) -> Result<Paged<ScopedLink>, StoreError> {
        let state = self.lock();
        let mut scopes: Vec<_> = state
            .derived
            .iter()
            .filter(|(target, _)| {
                filter
                    .scope
                    .as_ref()
                    .is_none_or(|scope| &target.scope == scope)
            })
            .collect();
        scopes.sort_by(|(a, _), (b, _)| (&a.scope, &a.module).cmp(&(&b.scope, &b.module)));
        let links: Vec<_> = scopes
            .into_iter()
            .flat_map(|(target, derived)| {
                derived
                    .topology
                    .links
                    .iter()
                    .map(|link| (&target.scope, link))
            })
            .filter(|(_, link)| {
                filter
                    .end
                    .as_ref()
                    .is_none_or(|end| link.ends.iter().any(|e| &e.device == end))
            })
            .collect();
        let total = links.len();
        let items = links
            .into_iter()
            .skip(page.offset)
            .take(page.limit)
            .map(|(scope, link)| ScopedLink {
                scope: scope.clone(),
                link: link.clone(),
            })
            .collect();
        Ok(Paged { items, total })
    }

    fn locations(
        &self,
        filter: &LocationFilter,
        page: Page,
    ) -> Result<Paged<ScopedLocation>, StoreError> {
        let state = self.lock();
        Ok(listed(
            &state,
            filter,
            page,
            |derived| &derived.topology.locations,
            |l| &l.device,
            |scope, location| ScopedLocation { scope, location },
        ))
    }

    fn moves(&self, filter: &LocationFilter, page: Page) -> Result<Paged<ScopedMove>, StoreError> {
        let state = self.lock();
        Ok(listed(
            &state,
            filter,
            page,
            |derived| &derived.topology.moves,
            |m| &m.device,
            |scope, moved| ScopedMove { scope, moved },
        ))
    }

    fn define_scope(&self, scope: &Scope) -> Result<(), StoreError> {
        self.lock().scopes.insert(scope.name.clone(), scope.clone());
        Ok(())
    }

    fn scopes(&self) -> Result<Vec<Scope>, StoreError> {
        Ok(self.lock().scopes.values().cloned().collect())
    }
}

/// Milliseconds since the Unix epoch, 0 before it.
fn millis(time: SystemTime) -> i64 {
    time.duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

/// The items of the derived results that `items` gives, of the scope and the device of the
/// filter, ordered by their scope, then by their module, then in the order derived, one page.
fn listed<T: Clone, S>(
    state: &State,
    filter: &LocationFilter,
    page: Page,
    items: impl Fn(&Derived) -> &Vec<T>,
    device: impl Fn(&T) -> &DeviceId,
    scoped: impl Fn(String, T) -> S,
) -> Paged<S> {
    let mut scopes: Vec<_> = state
        .derived
        .iter()
        .filter(|(target, _)| filter.scope.as_ref().is_none_or(|s| &target.scope == s))
        .collect();
    scopes.sort_by(|(a, _), (b, _)| (&a.scope, &a.module).cmp(&(&b.scope, &b.module)));
    let found: Vec<(&String, &T)> = scopes
        .into_iter()
        .flat_map(|(target, derived)| items(derived).iter().map(move |i| (&target.scope, i)))
        .filter(|(_, i)| filter.device.as_ref().is_none_or(|d| device(i) == d))
        .collect();
    let total = found.len();
    let items = found
        .into_iter()
        .skip(page.offset)
        .take(page.limit)
        .map(|(scope, item)| scoped(scope.clone(), item.clone()))
        .collect();
    Paged { items, total }
}

impl Tokens for MemoryRepository {
    fn add_token(&self, token: &Token) -> Result<bool, StoreError> {
        let mut state = self.lock();
        if state.tokens.contains_key(&token.name)
            || state.tokens.values().any(|t| t.hash == token.hash)
        {
            return Ok(false);
        }
        state.tokens.insert(token.name.clone(), token.clone());
        Ok(true)
    }

    fn token(&self, hash: &TokenHash) -> Result<Option<Token>, StoreError> {
        Ok(self
            .lock()
            .tokens
            .values()
            .find(|t| &t.hash == hash)
            .cloned())
    }

    fn tokens(&self) -> Result<Vec<Token>, StoreError> {
        Ok(self.lock().tokens.values().cloned().collect())
    }

    fn revoke_token(&self, name: &Name) -> Result<TokenChange, StoreError> {
        let mut state = self.lock();
        let outcome = change(&state.tokens, name);
        if outcome == TokenChange::Done
            && let Some(token) = state.tokens.get_mut(name)
        {
            token.revoked = true;
        }
        Ok(outcome)
    }

    fn delete_token(&self, name: &Name) -> Result<TokenChange, StoreError> {
        let mut state = self.lock();
        let outcome = change(&state.tokens, name);
        if outcome == TokenChange::Done {
            state.tokens.remove(name);
        }
        Ok(outcome)
    }
}

/// What revoking or deleting the token of the name does, decided under the one lock of the state
/// that the write holds too (API-rest-on-axum-with-tokens §7).
fn change(tokens: &BTreeMap<Name, Token>, name: &Name) -> TokenChange {
    let Some(token) = tokens.get(name) else {
        return TokenChange::Unknown;
    };
    let unrevoked = |t: &Token| t.role == Role::Administer && !t.revoked;
    if unrevoked(token) && tokens.values().filter(|t| unrevoked(t)).count() == 1 {
        TokenChange::LastAdministrator
    } else {
        TokenChange::Done
    }
}

/// The sealed credentials by name, and the check value of the key
/// (SEC-credentials-sealed-in-sqlite §7, §9). The store sees no secret in clear.
impl CredentialStore for MemoryRepository {
    fn add_sealed(&self, credential: &SealedCredential) -> Result<bool, StoreError> {
        let mut state = self.lock();
        if state.credentials.contains_key(&credential.entry.name) {
            return Ok(false);
        }
        state
            .credentials
            .insert(credential.entry.name.clone(), credential.clone());
        Ok(true)
    }

    fn replace_sealed(&self, credential: &SealedCredential) -> Result<bool, StoreError> {
        Ok(self
            .lock()
            .credentials
            .get_mut(&credential.entry.name)
            .map(|stored| *stored = credential.clone())
            .is_some())
    }

    fn delete_sealed(&self, name: &str) -> Result<bool, StoreError> {
        Ok(self.lock().credentials.remove(name).is_some())
    }

    fn sealed(&self, scope: Option<&str>) -> Result<Vec<SealedCredential>, StoreError> {
        Ok(self
            .lock()
            .credentials
            .values()
            .filter(|c| scope.is_none_or(|scope| c.entry.scope == scope))
            .cloned()
            .collect())
    }

    fn check_value(&self, fresh: &[u8]) -> Result<Vec<u8>, StoreError> {
        Ok(self
            .lock()
            .check_value
            .get_or_insert_with(|| fresh.to_vec())
            .clone())
    }
}
