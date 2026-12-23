//! The ports of the core and the flows behind them. Every port is synchronous
//! (ARC-synchronous-core); the adapters and the app bridge to their own runtime.

mod core;
mod derive;
mod error;
mod ports;

#[cfg(feature = "contract")]
pub mod contract;

pub use crate::core::Core;
pub use derive::{DeriveInput, DeriveScope, Derived, Deriver};
pub use error::{IntakeError, QueryError, StoreError};
pub use ports::{
    Changes, Derivation, DeviceFilter, Inquiry, LinkFilter, ObservationIntake, ObservationQuery,
    Page, Paged, Receipt, Repository, ScanDispatch, Stored,
};
