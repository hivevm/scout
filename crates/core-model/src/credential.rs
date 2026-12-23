use std::fmt;

use zeroize::{Zeroize, ZeroizeOnDrop};

/// A secret of a credential, such as a community or a password. It shows itself to no formatter,
/// so no log line can carry it; only `expose` hands it out, to the request that sends it. It zeroes
/// its memory on drop (SEC-credentials-sealed-in-sqlite §12); a copy made of what `expose` gives is
/// the caller's to zero.
///
/// After `Secret` of proto-snmp of IMEdge, MIT, see NOTICE.
pub struct Secret(String);

impl Drop for Secret {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

impl ZeroizeOnDrop for Secret {}

impl Secret {
    /// A secret of the given text.
    #[must_use]
    pub fn new(secret: impl Into<String>) -> Self {
        Self(secret.into())
    }

    /// The text of the secret, for the request that sends it and nothing else.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret(***)")
    }
}
/// A credential by which a collector reads a device. A job holds none: the scan dispatch takes
/// the credentials of the job's scope beside the job, as a parameter
/// (ARC-collector-between-core-and-protocols §5); nobody writes them anywhere unsealed, logs
/// them, or returns them (SEC-credentials-sealed-in-sqlite). The adapter of a collector may keep
/// them and the keys derived from them in memory, for later queries of the same target, until the
/// core has it discard them after a credential is replaced or deleted.
#[derive(Debug)]
pub enum Credential {
    /// A community, which a device takes as its only check.
    Community(Secret),
    /// A user of the device's user-based security, with the protection of its requests.
    User {
        /// The name of the user.
        name: String,
        /// How the requests of the user are protected.
        security: Security,
    },
}

/// How the requests of a user are protected.
#[derive(Debug)]
pub enum Security {
    /// Neither authenticated nor encrypted.
    None,
    /// Authenticated, not encrypted.
    Auth(Auth),
    /// Authenticated and encrypted.
    AuthPriv(Auth, Privacy),
}

/// The authentication of a user: its digest and its password.
#[derive(Debug)]
pub struct Auth {
    /// The digest.
    pub digest: Digest,
    /// The password the key derives from.
    pub password: Secret,
}

/// The encryption of a user: its cipher and its password.
#[derive(Debug)]
pub struct Privacy {
    /// The cipher.
    pub cipher: Cipher,
    /// The password the key derives from.
    pub password: Secret,
}

/// The digests of an authenticated user.
#[derive(Clone, Copy, Debug)]
pub enum Digest {
    /// HMAC-MD5-96.
    Md5,
    /// HMAC-SHA-96.
    Sha1,
    /// HMAC-SHA-224.
    Sha224,
    /// HMAC-SHA-256.
    Sha256,
    /// HMAC-SHA-384.
    Sha384,
    /// HMAC-SHA-512.
    Sha512,
}

/// The ciphers of an encrypting user.
#[derive(Clone, Copy, Debug)]
pub enum Cipher {
    /// DES in CBC mode.
    Des,
    /// Triple DES, EDE in CBC mode.
    TripleDes,
    /// AES with a key of 128 bits, in CFB mode.
    Aes128,
    /// AES with a key of 192 bits, in CFB mode.
    Aes192,
    /// AES with a key of 256 bits, in CFB mode.
    Aes256,
}

#[cfg(test)]
mod tests {
    use super::*;

    // Verifies: SEC-credentials-sealed-in-sqlite
    /// A secret zeroes its memory on drop (§12): a bound the compiler checks.
    #[test]
    fn a_secret_is_zeroed_on_drop() {
        fn zeroed_on_drop<T: zeroize::ZeroizeOnDrop>() {}
        zeroed_on_drop::<Secret>();
    }

    #[test]
    fn a_credential_shows_no_secret_to_a_formatter() {
        let credential = Credential::User {
            name: "reader".into(),
            security: Security::AuthPriv(
                Auth {
                    digest: Digest::Sha256,
                    password: Secret::new("auth-password"),
                },
                Privacy {
                    cipher: Cipher::Aes128,
                    password: Secret::new("priv-password"),
                },
            ),
        };
        let shown = format!(
            "{credential:?} {:?}",
            Credential::Community(Secret::new("c0mm"))
        );
        assert!(shown.contains("reader"), "{shown}");
        for secret in ["auth-password", "priv-password", "c0mm"] {
            assert!(!shown.contains(secret), "{shown}");
        }
    }
}
