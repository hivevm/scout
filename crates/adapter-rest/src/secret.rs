//! The secret of a token: 256 bits from the random source of the operating system, shown as
//! `scout_` and the bits in base64url without padding, and kept only as its SHA-256 hash
//! (API-rest-on-axum-with-tokens §5, §6).

use std::fmt;

use core_app::{Role, StoreError, Token, TokenHash, Tokens};
use core_model::{InvalidName, Name};
use sha2::{Digest, Sha256};

/// What every secret starts with, so that secret scanning finds one by a rule of its own.
pub const PREFIX: &str = "scout_";

/// The secret of a token, shown once where it is created. Its `Debug` form does not show it.
#[derive(Clone, PartialEq, Eq)]
pub struct Secret(String);

impl Secret {
    /// The secret itself, to show once.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret(..)")
    }
}

/// The hash by which the store keeps and finds the token of a secret.
#[must_use]
pub fn hash(secret: &str) -> TokenHash {
    TokenHash(Sha256::digest(secret.as_bytes()).into())
}

/// Why a token was not created.
///
/// The `Display` of `Random` and `Store` names the cause for the operator of `token create`. The
/// API answers both with the fixed 500 of its failure response and never shows that `Display`.
#[derive(Debug)]
pub enum TokenError {
    /// The name is empty, longer than 64 characters, or holds a character other than a letter, a
    /// digit, `.`, `_`, or `-`.
    InvalidName,
    /// A token of that name exists.
    Taken,
    /// The random source of the operating system failed.
    Random(String),
    /// The store failed.
    Store(StoreError),
}

impl fmt::Display for TokenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidName => write!(f, "a token's name {InvalidName}"),
            Self::Taken => write!(f, "a token of that name exists"),
            Self::Random(error) => write!(f, "the random source failed: {error}"),
            Self::Store(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for TokenError {}

/// Creates a token of the given name and role in the store, and returns its secret, which the
/// store does not keep.
///
/// # Errors
///
/// Refuses an invalid or a taken name, or fails with the random source or the store.
pub fn create_token(tokens: &dyn Tokens, name: &str, role: Role) -> Result<Secret, TokenError> {
    let name = Name::new(name).map_err(|InvalidName| TokenError::InvalidName)?;
    let mut bits = [0u8; 32];
    getrandom::fill(&mut bits).map_err(|e| TokenError::Random(e.to_string()))?;
    let secret = Secret(format!("{PREFIX}{}", base64url(&bits)));
    let token = Token {
        name,
        role,
        hash: hash(secret.expose()),
        revoked: false,
    };
    if tokens.add_token(&token).map_err(TokenError::Store)? {
        Ok(secret)
    } else {
        Err(TokenError::Taken)
    }
}

/// The bytes in base64url without padding (RFC 4648 §5).
fn base64url(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0u32, |n, (i, b)| n | u32::from(*b) << (16 - 8 * i));
        for i in 0..=chunk.len() {
            let index = (n >> (18 - 6 * i)) & 0x3f;
            text.push(char::from(ALPHABET[index as usize]));
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    // Verifies: API-rest-on-axum-with-tokens
    #[test]
    fn base64url_encodes_without_padding() {
        // The vectors of RFC 4648 §10, in the URL alphabet and without padding.
        for (bytes, text) in [
            (&b""[..], ""),
            (b"f", "Zg"),
            (b"fo", "Zm8"),
            (b"foo", "Zm9v"),
            (b"foob", "Zm9vYg"),
            (b"fooba", "Zm9vYmE"),
            (b"foobar", "Zm9vYmFy"),
            (&[0xfb, 0xff], "-_8"),
        ] {
            assert_eq!(base64url(bytes), text);
        }
        assert_eq!(base64url(&[0; 32]).len(), 43);
    }

    // Verifies: API-rest-on-axum-with-tokens
    #[test]
    fn the_hash_is_sha_256_of_the_secret() {
        // The vector "abc" of FIPS 180-2, appendix B.1.
        let expected = [
            0xba, 0x78, 0x16, 0xbf, 0x8f, 0x01, 0xcf, 0xea, 0x41, 0x41, 0x40, 0xde, 0x5d, 0xae,
            0x22, 0x23, 0xb0, 0x03, 0x61, 0xa3, 0x96, 0x17, 0x7a, 0x9c, 0xb4, 0x10, 0xff, 0x61,
            0xf2, 0x00, 0x15, 0xad,
        ];
        assert_eq!(hash("abc"), TokenHash(expected));
    }

    /// A store that keeps what it is given and changes nothing.
    #[derive(Default)]
    struct Kept(std::sync::Mutex<Vec<Token>>);

    impl Tokens for Kept {
        fn add_token(&self, token: &Token) -> Result<bool, StoreError> {
            self.0.lock().unwrap().push(token.clone());
            Ok(true)
        }

        fn token(&self, _: &TokenHash) -> Result<Option<Token>, StoreError> {
            Ok(None)
        }

        fn tokens(&self) -> Result<Vec<Token>, StoreError> {
            Ok(self.0.lock().unwrap().clone())
        }

        fn revoke_token(&self, _: &Name) -> Result<core_app::TokenChange, StoreError> {
            Ok(core_app::TokenChange::Unknown)
        }

        fn delete_token(&self, _: &Name) -> Result<core_app::TokenChange, StoreError> {
            Ok(core_app::TokenChange::Unknown)
        }
    }

    // Verifies: API-rest-on-axum-with-tokens
    // The convention "A name with a rule is a type that keeps it": the token port takes the name
    // that `create_token` built, so no store gets a name unchecked.
    #[test]
    fn create_token_stores_the_name_it_built() {
        let kept = Kept::default();
        create_token(&kept, "dashboard", Role::Read).unwrap();
        let stored = kept.tokens().unwrap();
        let name: &Name = &stored[0].name;
        assert_eq!(*name, Name::new("dashboard").unwrap());
        assert!(matches!(
            create_token(&kept, "a/b", Role::Read),
            Err(TokenError::InvalidName)
        ));
        assert_eq!(kept.tokens().unwrap().len(), 1);
    }
}
