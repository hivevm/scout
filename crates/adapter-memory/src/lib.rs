//! A repository that keeps everything in memory and loses it on exit.

use std::collections::{BTreeMap, HashMap};
use std::sync::{Mutex, MutexGuard, PoisonError};

use core_app::{
    Changes, CredentialStore, Derivation, DeriveScope, Derived, DeviceFilter, LinkFilter,
    ObservationQuery, Page, Paged, Repository, Role, ScopedLink, SealedCredential, StoreError,
    Stored, Token, TokenChange, TokenHash, Tokens,
};
use core_model::{Batch, Device, Name, Observation, Scope};

/// What makes two observations about the same thing: scope, subject, and kind.
type Key = (String, Vec<(String, String)>, String, u32);

/// The last stored state of a key: an incomplete entry, or a complete list by its sorted payloads.
#[derive(Clone, PartialEq, Eq)]
enum Last {
    Entry(Vec<u8>),
    List(Vec<Vec<u8>>),
}

#[derive(Default, Clone)]
struct State {
    observations: Vec<Observation>,
    last: HashMap<Key, Last>,
    derived: BTreeMap<DeriveScope, Derived>,
    scopes: BTreeMap<Name, Scope>,
    tokens: BTreeMap<String, Token>,
    credentials: BTreeMap<String, SealedCredential>,
    check_value: Option<Vec<u8>>,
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

fn run(observation: &Observation) -> String {
    observation
        .source
        .as_ref()
        .map(|s| s.run.clone())
        .unwrap_or_default()
}

/// The complete lists of a batch: the complete observations of one key and run, by their sorted
/// payloads, each with whether it is stored, once decided.
fn lists(batch: &Batch) -> HashMap<(Key, String), (Last, Option<bool>)> {
    let mut payloads: HashMap<(Key, String), Vec<Vec<u8>>> = HashMap::new();
    for observation in batch.observations.iter().filter(|o| o.complete) {
        payloads
            .entry((key(observation), run(observation)))
            .or_default()
            .push(observation.payload.clone());
    }
    payloads
        .into_iter()
        .map(|(list, mut payloads)| {
            payloads.sort();
            (list, (Last::List(payloads), None))
        })
        .collect()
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
        let mut lists = lists(batch);
        for observation in &batch.observations {
            let key = key(observation);
            // A complete list is compared once, with its first entry, and stored whole or not at
            // all; an incomplete entry is compared alone.
            let store = match lists.get_mut(&(key.clone(), run(observation))) {
                Some((list, decided)) if observation.complete => {
                    *decided.get_or_insert_with(|| {
                        state.last.insert(key, list.clone()).as_ref() != Some(list)
                    })
                }
                _ => {
                    let entry = Last::Entry(observation.payload.clone());
                    state.last.insert(key, entry.clone()) != Some(entry)
                }
            };
            if !store {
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

    fn define_scope(&self, scope: &Scope) -> Result<(), StoreError> {
        self.lock().scopes.insert(scope.name.clone(), scope.clone());
        Ok(())
    }

    fn scopes(&self) -> Result<Vec<Scope>, StoreError> {
        Ok(self.lock().scopes.values().cloned().collect())
    }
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

    fn revoke_token(&self, name: &str) -> Result<TokenChange, StoreError> {
        let mut state = self.lock();
        let outcome = change(&state.tokens, name);
        if outcome == TokenChange::Done
            && let Some(token) = state.tokens.get_mut(name)
        {
            token.revoked = true;
        }
        Ok(outcome)
    }

    fn delete_token(&self, name: &str) -> Result<TokenChange, StoreError> {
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
fn change(tokens: &BTreeMap<String, Token>, name: &str) -> TokenChange {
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
