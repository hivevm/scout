use core_model::{Batch, Device, Observation};

use crate::derive::{DeriveScope, Derived};
use crate::error::{IntakeError, QueryError, StoreError};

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
}

/// Outbound: where observations and derived results are kept.
pub trait Repository: Send + Sync {
    /// Stores each observation whose state differs from the last stored state of the same
    /// subject and kind in the same scope, and names those stored.
    ///
    /// # Errors
    ///
    /// Fails when the store does.
    fn append(&self, batch: &Batch) -> Result<Changes, StoreError>;

    /// Returns every stored observation that matches the query, in the order stored: the history
    /// of changes, not only the latest state of each subject. Payloads come back as they were sent.
    ///
    /// # Errors
    ///
    /// Fails when the store does.
    fn observations(&self, query: &ObservationQuery) -> Result<Vec<Observation>, StoreError>;

    /// Replaces the results of one derive scope with the given ones.
    ///
    /// # Errors
    ///
    /// Fails when the store does.
    fn replace_derived(&self, scope: &DeriveScope, derived: Derived) -> Result<(), StoreError>;

    /// Lists the derived devices that match the filter, ordered by their identifier.
    ///
    /// # Errors
    ///
    /// Fails when the store does.
    fn devices(&self, filter: &DeviceFilter, page: Page) -> Result<Paged<Device>, StoreError>;
}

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
