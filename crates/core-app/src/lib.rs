//! The ports of the core and the flows behind them. Every port is synchronous
//! (ARC-synchronous-core); the adapters and the app bridge to their own runtime.

mod core;
mod credential;
mod derive;
mod error;
mod lists;
mod ports;
mod run;
mod sealer;
mod token;

#[cfg(feature = "contract")]
pub mod contract;

pub use crate::core::Core;
pub use credential::{
    CredentialEntry, CredentialError, CredentialKind, CredentialStore, Credentials, Keyring,
    KeyringError, ScopeCredentials, SealedCredential,
};
pub use derive::{DeriveInput, DeriveScope, Derived, Deriver, stamp};
pub use error::{DefineError, IntakeError, QueryError, StoreError};
pub use lists::{InForce, Store, ToStore, to_store};
pub use ports::{
    Changes, Clock, Derivation, DeviceFilter, Inquiry, LinkFilter, LocationFilter,
    ObservationIntake, ObservationQuery, Page, Paged, Receipt, Repository, RunIntake, SCOPE_LIMIT,
    ScanDispatch, ScopeDefinition, ScopedLink, ScopedLocation, ScopedMove, Stored,
};
pub use run::{
    Fault, Gate, HOP_LIMIT_BOUND, PlanInput, Planner, RunError, RunStatus, Runner, Runs,
    TargetFailure,
};
pub use sealer::{SealError, Sealer};
pub use token::{Role, Token, TokenChange, TokenHash, Tokens};
