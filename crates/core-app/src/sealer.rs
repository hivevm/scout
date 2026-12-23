//! The Sealer port: what seals a credential before the store keeps it, and opens it again
//! (SEC-credentials-sealed-in-sqlite §1). It names no type of a cipher.

use std::fmt;

use zeroize::Zeroizing;

/// Why a value was not sealed or not opened. It holds no part of the value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SealError {
    /// The random source of the operating system failed.
    Random,
    /// The sealed value does not open under this key and associated data.
    Refused,
}

impl fmt::Display for SealError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Random => f.write_str("the random source of the operating system failed"),
            Self::Refused => f.write_str("the sealed value does not open under this key"),
        }
    }
}

impl std::error::Error for SealError {}

/// Outbound: seals and opens a value under a key the core does not see.
pub trait Sealer: Send + Sync {
    /// Seals `plaintext`, bound to `associated`: the sealed value opens only with the same
    /// associated data.
    ///
    /// # Errors
    ///
    /// Fails when the random source does.
    fn seal(&self, plaintext: &[u8], associated: &[u8]) -> Result<Vec<u8>, SealError>;

    /// Opens a sealed value bound to `associated`. The plaintext zeroes its memory on drop
    /// (§12).
    ///
    /// # Errors
    ///
    /// Refuses a value that does not open under this key and `associated`, and returns no part
    /// of it.
    fn open(&self, sealed: &[u8], associated: &[u8]) -> Result<Zeroizing<Vec<u8>>, SealError>;
}
