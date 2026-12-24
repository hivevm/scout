//! The token port: where the tokens of the API are kept (API-rest-on-axum-with-tokens §6, §7).
//! The store keeps the hash of a token's secret, never the secret.

use std::fmt;

use core_model::Name;

use crate::error::StoreError;

/// What a token may do. Each role may do what the roles before it may.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Role {
    /// List devices, links, and scopes.
    Read,
    /// Also define scopes and set a merge or a split by hand.
    Operate,
    /// Also create, list, revoke, and delete tokens.
    Administer,
}

impl Role {
    /// Every role, from the least to the most allowed.
    pub const ALL: [Self; 3] = [Self::Read, Self::Operate, Self::Administer];

    /// Its name: `read`, `operate`, or `administer`.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Operate => "operate",
            Self::Administer => "administer",
        }
    }

    /// The role of the given name, if one has it.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|role| role.name() == name)
    }
}

impl fmt::Display for Role {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// The SHA-256 hash of a token's secret, by which the store keeps and finds it.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TokenHash(pub [u8; 32]);

impl fmt::Debug for TokenHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "TokenHash(")?;
        for byte in self.0 {
            write!(f, "{byte:02x}")?;
        }
        write!(f, ")")
    }
}

/// A token as the store keeps it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    /// Its name, unique among the tokens.
    pub name: Name,
    /// Its one role.
    pub role: Role,
    /// The hash of its secret.
    pub hash: TokenHash,
    /// Whether an administrator revoked it; a revoked token is refused.
    pub revoked: bool,
}

/// What became of a revocation or a deletion of a token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenChange {
    /// The token was revoked or deleted.
    Done,
    /// No token has that name.
    Unknown,
    /// The token is the last unrevoked administrator token and stays as it was.
    LastAdministrator,
}

/// Outbound: where the tokens of the API are kept.
pub trait Tokens: Send + Sync {
    /// Stores a new token. It returns `false`, and stores nothing, where a token of the same name
    /// or the same hash exists.
    ///
    /// # Errors
    ///
    /// Fails when the store does.
    fn add_token(&self, token: &Token) -> Result<bool, StoreError>;

    /// The token of the given hash, revoked or not, if one is stored.
    ///
    /// # Errors
    ///
    /// Fails when the store does.
    fn token(&self, hash: &TokenHash) -> Result<Option<Token>, StoreError>;

    /// Every token stored, ordered by name.
    ///
    /// # Errors
    ///
    /// Fails when the store does.
    fn tokens(&self) -> Result<Vec<Token>, StoreError>;

    /// Marks the token of the given name revoked. The token stays stored until it is deleted. The
    /// store must refuse, in the same transaction as the write, to revoke the last unrevoked
    /// administrator token (API-rest-on-axum-with-tokens §7).
    ///
    /// # Errors
    ///
    /// Fails when the store does.
    fn revoke_token(&self, name: &Name) -> Result<TokenChange, StoreError>;

    /// Deletes the token of the given name. The store must refuse, in the same transaction as the
    /// write, to delete the last unrevoked administrator token (§7).
    ///
    /// # Errors
    ///
    /// Fails when the store does.
    fn delete_token(&self, name: &Name) -> Result<TokenChange, StoreError>;
}
