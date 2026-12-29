use std::time::SystemTime;

use core_model::topology::{EndDevice, Link, Location, Move};
use core_model::{Batch, Credential, Device, DeviceId, Job, Observation, Scope};

use crate::derive::{DeriveScope, Derived};
use crate::error::{DefineError, IntakeError, QueryError, StoreError};

/// Inbound: a source submits observations.
pub trait ObservationIntake {
    /// Takes a batch from outside a run in, stores what changed, and derives each scope of the
    /// batch that is marked before it returns (API-subject-data-ends-after-absence §19).
    ///
    /// # Errors
    ///
    /// Refuses a batch with an invalid observation, or fails with the repository. Where only the
    /// derivation failed, what the batch changed is stored and its scope stays marked, so the
    /// next derivation of the scope covers it.
    fn submit(&self, batch: Batch) -> Result<Receipt, IntakeError>;
}

/// Inbound: the intake of a run's jobs, which stores each batch and leaves its derivation to the
/// end of the wave (API-subject-data-ends-after-absence §16, §17).
pub trait RunIntake: Send + Sync {
    /// Takes the batch of a run's job in, stores what changed, and marks its scope, without a
    /// derivation.
    ///
    /// # Errors
    ///
    /// Refuses a batch with an invalid observation, or fails with the repository.
    fn take_in(&self, batch: Batch) -> Result<Receipt, IntakeError>;

    /// Derives the scope where it is marked, and returns whether it was.
    ///
    /// # Errors
    ///
    /// Fails with the repository or a derivation; the scope then stays marked.
    fn derive_marked(&self, scope: &str) -> Result<bool, StoreError>;
}

/// Inbound: an operator reads what the core derived.
pub trait Inquiry {
    /// Lists the devices that match the filter, one page at a time.
    ///
    /// # Errors
    ///
    /// Fails with the repository.
    fn devices(&self, filter: &DeviceFilter, page: Page) -> Result<Paged<Device>, QueryError>;

    /// Lists the links that match the filter, one page at a time, each with its scope
    /// (API-rest-on-axum-with-tokens §11).
    ///
    /// A placeholder at the filter's end matches the links of the placeholder that
    /// [`placeholder_id`](core_model::topology::placeholder_id) writes from it, split once at its
    /// first `:`. So a value of the kind address matches in canonical form, and a placeholder
    /// without `:` matches as written. The REST test
    /// `a_filter_of_links_by_a_placeholder_reads_its_address_in_canonical_form` decides it.
    ///
    /// # Errors
    ///
    /// Fails with the repository.
    fn links(&self, filter: &LinkFilter, page: Page) -> Result<Paged<ScopedLink>, QueryError>;

    /// Lists the latest locations that match the filter, one page at a time, each with its scope
    /// (ARC-moves-kept-by-the-topology §9).
    ///
    /// # Errors
    ///
    /// Fails with the repository.
    fn locations(
        &self,
        filter: &LocationFilter,
        page: Page,
    ) -> Result<Paged<ScopedLocation>, QueryError>;

    /// Lists the moves that match the filter, one page at a time, each with its scope
    /// (ARC-moves-kept-by-the-topology §9).
    ///
    /// # Errors
    ///
    /// Fails with the repository.
    fn moves(&self, filter: &LocationFilter, page: Page) -> Result<Paged<ScopedMove>, QueryError>;

    /// Lists the scopes defined, ordered by their name.
    ///
    /// # Errors
    ///
    /// Fails with the repository.
    fn scopes(&self) -> Result<Vec<Scope>, QueryError>;
}

/// Inbound: an operator defines the scopes discovery is bound to.
pub trait ScopeDefinition {
    /// Defines a scope, and replaces the earlier one of its name. Its name keeps the rule of a
    /// [`Name`](core_model::Name). It refuses a scope whose allowed ranges hold more than
    /// [`SCOPE_LIMIT`] addresses (API-rest-on-axum-with-tokens §13).
    ///
    /// # Errors
    ///
    /// Refuses the scope, or fails with the repository.
    fn define_scope(&self, scope: &Scope) -> Result<(), DefineError>;
}

/// How many addresses the allowed ranges of a scope may hold at most: a /16 of IPv4 or a /112 of
/// IPv6 (the maintainer, 2026-12-22).
pub const SCOPE_LIMIT: u128 = 65_536;

/// Outbound: a collector queries the target of a job and returns what it observed.
pub trait ScanDispatch: Send + Sync {
    /// Queries the target of the job with the credentials of its scope, and returns the
    /// observations of the query. Each query returns its failures as one complete list of
    /// `collect.failure/1` under the asked target alone, the empty list where it failed in nothing;
    /// each failure says whether the target answered (API-subject-data-ends-after-absence). A
    /// failure
    /// proves no device gone.
    ///
    /// The dispatch must not write the credentials anywhere, log them, or return them, nor name
    /// one in an observation. Its adapter may keep them and the keys derived from them in memory,
    /// for later queries of the same target, until [`discard`](Self::discard) is called.
    fn dispatch(&self, job: &Job, credentials: &[Credential]) -> Batch;

    /// Drops every credential and every key derived from one that the adapter keeps, so that the
    /// next dispatch opens anew and derives its keys again. The core calls it after each
    /// replacement or deletion of a credential commits, before the next dispatch
    /// (SEC-credentials-sealed-in-sqlite §13). The core calls it with the gate of the runs
    /// closed, which it closes before it writes the change: the change waits for the jobs in
    /// flight before it commits, and no job dispatches between the commit and the discard.
    fn discard(&self);
}

/// Outbound: where observations and derived results are kept. Its own observations and results are
/// those stored and committed.
pub trait Repository: Stored + Send + Sync {
    /// Stores a batch alone as one unit of work, and marks each scope it stored an observation of
    /// (API-subject-data-ends-after-absence §4). It derives nothing.
    ///
    /// The repository stores an observation only where it changes the lists in force of its key,
    /// the same subject and kind in the same scope (API-subject-data-ends-after-absence §31), as
    /// [`to_store`](crate::to_store) decides. A list is the observations of one key and run, and
    /// the lists of a batch take their places by their first observations:
    ///
    /// - a complete list it compares as a whole with the last complete list of its key before it,
    ///   in any order, and stores it whole or not at all. Where an incomplete list of its key is in
    ///   force, it stores it whole.
    /// - an observation of an incomplete list it stores unless an observation in force of its key
    ///   has the same payload.
    ///
    /// A complete list with no entries is one complete observation of its kind that names no
    /// entry, as `core_model::kinds` says. The repository stores and compares it as any list.
    ///
    /// It commits the stored observations and the marks together, or neither. A batch that stores
    /// nothing marks no scope.
    ///
    /// # Errors
    ///
    /// Fails when the store does. The repository is then as it was before the batch.
    fn append(&self, batch: &Batch) -> Result<Changes, StoreError>;

    /// Derives the scope as one unit of work of its own where it is marked, and returns whether it
    /// was (API-subject-data-ends-after-absence §5).
    ///
    /// Where the scope is marked, it calls `derive` once, with the scope and a view of the store,
    /// replaces the results of each derive scope that `derive` returns, and removes the mark. It
    /// commits both together, or neither. Where the scope is not marked, it calls nothing.
    ///
    /// It stamps each latest location it stores as left with the time of its clock, unless the
    /// results it replaces held the latest location of the same device as left with a stamp,
    /// which it keeps. A latest location it stores as placed has no stamp. It reads no stamp from
    /// `derive` (ARC-moves-kept-by-the-topology §2).
    ///
    /// An append that commits while the derivation runs must leave its scope marked after it: the
    /// adapter holds the mark from reading it to the commit of the derivation.
    ///
    /// # Errors
    ///
    /// Fails when the store or `derive` does. The results and the mark are then as they were.
    fn derive(&self, scope: &str, derive: &Derivation<'_>) -> Result<bool, StoreError>;

    /// The scopes marked, each once, ordered by their name
    /// (API-subject-data-ends-after-absence §21).
    ///
    /// # Errors
    ///
    /// Fails when the store does.
    fn marked(&self) -> Result<Vec<String>, StoreError>;

    /// Lists the derived devices that match the filter, ordered by their identifier. A filter by
    /// identifier also finds the device that holds it as an alias.
    ///
    /// # Errors
    ///
    /// Fails when the store does.
    fn devices(&self, filter: &DeviceFilter, page: Page) -> Result<Paged<Device>, StoreError>;

    /// Lists the derived links that match the filter, ordered by their scope, then by the module
    /// that derived them, then in the order derived (ARC-topology-derives-after-the-inventory §4).
    ///
    /// # Errors
    ///
    /// Fails when the store does.
    fn links(&self, filter: &LinkFilter, page: Page) -> Result<Paged<ScopedLink>, StoreError>;

    /// Lists the latest locations that match the filter, ordered by their scope, then by the
    /// module that derived them, then in the order derived (ARC-moves-kept-by-the-topology §8).
    ///
    /// # Errors
    ///
    /// Fails when the store does.
    fn locations(
        &self,
        filter: &LocationFilter,
        page: Page,
    ) -> Result<Paged<ScopedLocation>, StoreError>;

    /// Lists the moves that match the filter, ordered by their scope, then by the module that
    /// derived them, then in the order recorded (ARC-moves-kept-by-the-topology §8).
    ///
    /// # Errors
    ///
    /// Fails when the store does.
    fn moves(&self, filter: &LocationFilter, page: Page) -> Result<Paged<ScopedMove>, StoreError>;

    /// Stores a scope under its name, and replaces the earlier one of that name.
    ///
    /// # Errors
    ///
    /// Fails when the store does.
    fn define_scope(&self, scope: &Scope) -> Result<(), StoreError>;

    /// Lists the scopes stored, ordered by their name.
    ///
    /// # Errors
    ///
    /// Fails when the store does.
    fn scopes(&self) -> Result<Vec<Scope>, StoreError>;
}

/// Where stored observations and results are read.
pub trait Stored {
    /// Returns every stored observation that matches the query, in the order stored: the history
    /// of changes, not only the latest state of each subject. Payloads come back as they were sent.
    ///
    /// # Errors
    ///
    /// Fails when the store does.
    fn observations(&self, query: &ObservationQuery) -> Result<Vec<Observation>, StoreError>;

    /// Returns the results of a derive scope as they were last committed, empty where none were
    /// (API-subject-data-ends-after-absence §12).
    ///
    /// # Errors
    ///
    /// Fails when the store does.
    fn derived(&self, target: &DeriveScope) -> Result<Derived, StoreError>;
}

/// The derivation inside a unit of work. From the marked scope, and a view of the store, it
/// returns the results of each derive scope to replace. It must not call the repository itself.
pub type Derivation<'a> =
    dyn Fn(&str, &dyn Stored) -> Result<Vec<(DeriveScope, Derived)>, StoreError> + 'a;

/// What an intake stored.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Receipt {
    /// The identifiers of the observations stored, in the order of the batch.
    pub stored: Vec<String>,
}

/// What the repository stored of a batch.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Changes {
    /// The identifiers of the observations stored, in the order of the batch.
    pub stored: Vec<String>,
    /// The scopes those observations belong to, each once.
    pub scopes: Vec<String>,
}

/// Which observations to return.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ObservationQuery {
    /// Only this scope, if set.
    pub scope: Option<String>,
}

/// Which devices to list.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeviceFilter {
    /// Only this scope, if set.
    pub scope: Option<String>,
    /// Only the device of this identifier or alias, if set.
    pub id: Option<DeviceId>,
}

/// A link and the scope it was derived in: the identifiers at its ends are unique within that
/// scope only (API-rest-on-axum-with-tokens §11).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScopedLink {
    /// The scope.
    pub scope: String,
    /// The link.
    pub link: Link,
}

/// A latest location and the scope it was derived in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScopedLocation {
    /// The scope.
    pub scope: String,
    /// The latest location.
    pub location: Location,
}

/// A move and the scope it was derived in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScopedMove {
    /// The scope.
    pub scope: String,
    /// The move.
    pub moved: Move,
}

/// Which latest locations and moves to list.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LocationFilter {
    /// Only this scope, if set.
    pub scope: Option<String>,
    /// Only those of this device, if set. An identifier is unique within a scope only, so without
    /// `scope` it matches that identifier in every scope.
    pub device: Option<DeviceId>,
}

/// Where a repository takes the time from that it stamps with: a stored observation
/// (API-subject-data-ends-after-absence §7) and a latest location first stored as left
/// (ARC-moves-kept-by-the-topology §2). The caller of the adapter supplies it.
pub trait Clock: Send + Sync {
    /// The time now.
    fn now(&self) -> SystemTime;
}

/// Which links to list.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LinkFilter {
    /// Only this scope, if set.
    pub scope: Option<String>,
    /// Only the links with this device or placeholder at either end, if set. An identifier is
    /// unique within a scope only, so without `scope` it matches that identifier in every scope.
    pub end: Option<EndDevice>,
}

/// One page of a list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Page {
    /// How many items to skip.
    pub offset: usize,
    /// How many items at most.
    pub limit: usize,
}

impl Default for Page {
    fn default() -> Self {
        Self {
            offset: 0,
            limit: 100,
        }
    }
}

/// A page of a list and the size of the whole list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paged<T> {
    /// The items of the page.
    pub items: Vec<T>,
    /// How many items the whole list holds.
    pub total: usize,
}
