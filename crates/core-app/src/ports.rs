use core_model::topology::{EndDevice, Link};
use core_model::{Batch, Credential, Device, DeviceId, Job, Observation, Scope};

use crate::derive::{DeriveScope, Derived};
use crate::error::{DefineError, IntakeError, QueryError, StoreError};

/// Inbound: a source submits observations.
pub trait ObservationIntake {
    /// Takes a batch in, stores what changed, and derives anew where it changed.
    ///
    /// # Errors
    ///
    /// Refuses a batch with an invalid observation, or fails with the repository.
    fn submit(&self, batch: Batch) -> Result<Receipt, IntakeError>;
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
    /// # Errors
    ///
    /// Fails with the repository.
    fn links(&self, filter: &LinkFilter, page: Page) -> Result<Paged<ScopedLink>, QueryError>;

    /// Lists the scopes defined, ordered by their name.
    ///
    /// # Errors
    ///
    /// Fails with the repository.
    fn scopes(&self) -> Result<Vec<Scope>, QueryError>;
}

/// Inbound: an operator defines the scopes discovery is bound to.
pub trait ScopeDefinition {
    /// Defines a scope, and replaces the earlier one of its name. It refuses a scope whose name
    /// breaks [`is_valid_name`], and one whose allowed ranges hold more than [`SCOPE_LIMIT`]
    /// addresses (API-rest-on-axum-with-tokens §13).
    ///
    /// # Errors
    ///
    /// Refuses the scope, or fails with the repository.
    fn define_scope(&self, scope: &Scope) -> Result<(), DefineError>;
}

/// How many addresses the allowed ranges of a scope may hold at most: a /16 of IPv4 or a /112 of
/// IPv6 (the maintainer, 2026-12-22).
pub const SCOPE_LIMIT: u128 = 65_536;

/// Whether `name` may name a scope or a token: 1 to 64 letters, digits, `.`, `_`, or `-`. A
/// scope's name stands before the `/` of a device identifier, so it holds no `/`.
#[must_use]
pub fn is_valid_name(name: &str) -> bool {
    (1..=64).contains(&name.len())
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

/// Outbound: a collector queries the target of a job and returns what it observed.
pub trait ScanDispatch: Send + Sync {
    /// Queries the target of the job with the credentials of its scope, and returns the
    /// observations of the query. Each query returns its failures as one complete list of
    /// `collect.failure/1` under the asked target alone, the empty list where it failed in nothing;
    /// each failure says whether the target answered (API-failures-are-complete-lists). A failure
    /// proves no device gone.
    ///
    /// The dispatch must not write the credentials anywhere, log them, or return them, nor name
    /// one in an observation. Its adapter may keep them and the keys derived from them in memory,
    /// for later queries of the same target, until [`discard`](Self::discard) is called.
    fn dispatch(&self, job: &Job, credentials: &[Credential]) -> Batch;

    /// Drops every credential and every key derived from one that the adapter keeps, so that the
    /// next dispatch opens anew and derives its keys again. The core calls it after each
    /// replacement or deletion of a credential commits, before the next dispatch
    /// (SEC-credentials-sealed-in-sqlite §13). Behind the gate of the runs, the discard may block
    /// until the jobs in flight end, so the replacement or deletion that calls it waits as long.
    fn discard(&self);
}

/// Outbound: where observations and derived results are kept. Its own observations and results are
/// those stored and committed.
pub trait Repository: Stored + Send + Sync {
    /// Stores a batch and the results derived from it as one unit of work
    /// (API-sqlite-transaction-per-batch §4).
    ///
    /// The repository stores what differs from the last stored state of the same subject and kind
    /// in the same scope, its key:
    ///
    /// - a complete list, the complete observations of one key and run in the batch, it compares
    ///   as a whole with the last complete list of its key, in any order, and stores it whole or
    ///   not at all. After an incomplete entry of its key, it stores it whole.
    /// - an incomplete entry it compares alone with the last observation stored of its key, and
    ///   stores it unless that one is incomplete and of the same payload.
    ///
    /// A complete list with no entries is one complete observation of its kind that names no
    /// entry, as `core_model::kinds` says. The repository stores and compares it as any list.
    ///
    /// It then calls `derive` once, with what it
    /// stored and a view of the store that holds it, and replaces the results of each derive
    /// scope that `derive` returns. It commits both together, or neither.
    ///
    /// # Errors
    ///
    /// Fails when the store or `derive` does. The repository is then as it was before the batch.
    fn append(&self, batch: &Batch, derive: &Derivation<'_>) -> Result<Changes, StoreError>;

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
    /// (ARC-derivers-read-their-earlier-results §3).
    ///
    /// # Errors
    ///
    /// Fails when the store does.
    fn derived(&self, target: &DeriveScope) -> Result<Derived, StoreError>;
}

/// The derivation inside a unit of work. From what a batch stored, and a view of the store that
/// holds it, it returns the results of each derive scope to replace. It must not call the
/// repository itself.
pub type Derivation<'a> =
    dyn Fn(&Changes, &dyn Stored) -> Result<Vec<(DeriveScope, Derived)>, StoreError> + 'a;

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
