//! The REST API: the inquiry, the scopes, the corrections, the tokens, the credentials, and the
//! runs, served on axum over rustls TLS, or on loopback alone, to bearer tokens of one role each
//! (API-rest-on-axum-with-tokens).
//!
//! No public item names a type of axum, hyper, or rustls (§1). The adapter calls every port
//! through `spawn_blocking` (§2). It writes no log, and no response but the one that creates a
//! token holds a secret (§9), and no response holds a secret of a credential
//! (SEC-credentials-sealed-in-sqlite §11).

mod correction;
mod credential;
mod json;
mod link;
mod routes;
mod secret;
mod server;

use std::sync::Arc;

use core_app::{Credentials, Inquiry, ObservationIntake, Runs, ScopeDefinition, Tokens};

pub use routes::routes;
pub use secret::{PREFIX, Secret, TokenError, create_token, hash};
pub use server::{Listen, ListenError, Server, Tls};

/// The ports the API serves.
#[derive(Clone)]
pub struct Services {
    /// Lists devices, links, scopes, latest locations, and moves.
    pub inquiry: Arc<dyn Inquiry + Send + Sync>,
    /// Defines scopes.
    pub scopes: Arc<dyn ScopeDefinition + Send + Sync>,
    /// Takes in the corrections by hand.
    pub intake: Arc<dyn ObservationIntake + Send + Sync>,
    /// Keeps the tokens.
    pub tokens: Arc<dyn Tokens>,
    /// Writes, lists, and deletes the credentials, and returns none.
    pub credentials: Arc<dyn Credentials>,
    /// Starts runs and tells how far each has come.
    pub runs: Arc<dyn Runs>,
}
