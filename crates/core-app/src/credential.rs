//! The credentials: the store port that keeps them sealed, and the keyring of the core that seals
//! them before the store keeps them and opens them for a job (SEC-credentials-sealed-in-sqlite §5
//! to §9, §13).
//!
//! A credential is sealed whole: its kind, its user name, its digest, its cipher, and its secrets,
//! behind a byte that names the format. The associated data binds the sealed value to the
//! credential's name and scope, so a value moved to another name or scope does not open. The store
//! keeps the name, the scope, the kind, and the user name beside it in clear, for the listing.

use std::fmt;
use std::sync::Arc;

use core_model::{Auth, Cipher, Credential, Digest, Name, Privacy, Secret, Security};
use zeroize::Zeroizing;

use crate::error::StoreError;
use crate::run::Gate;
use crate::sealer::{SealError, Sealer};

/// What kind a credential is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CredentialKind {
    /// A community.
    Community,
    /// A user of the device's user-based security.
    User,
}

impl CredentialKind {
    /// Its name: `community` or `user`.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Community => "community",
            Self::User => "user",
        }
    }

    /// The kind of the given name, if one has it.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        [Self::Community, Self::User]
            .into_iter()
            .find(|kind| kind.name() == name)
    }
}

/// A credential as it is listed: its name, its scope, its kind, and its user name. No secret.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CredentialEntry {
    /// Its name, unique among the credentials.
    pub name: String,
    /// The one scope it is assigned to.
    pub scope: String,
    /// Its kind.
    pub kind: CredentialKind,
    /// The name of its user, of a user alone.
    pub user: Option<String>,
}

/// A credential as the store keeps it: its entry in clear, and the whole credential sealed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SealedCredential {
    /// Its name, scope, kind, and user name.
    pub entry: CredentialEntry,
    /// The credential as the sealer sealed it, bound to its name and scope.
    pub sealed: Vec<u8>,
}

/// Outbound: where the sealed credentials are kept (§7). The store sees no secret in clear.
pub trait CredentialStore: Send + Sync {
    /// Stores a new credential. It returns `false`, and stores nothing, where one of the same name
    /// exists.
    ///
    /// # Errors
    ///
    /// Fails when the store does.
    fn add_sealed(&self, credential: &SealedCredential) -> Result<bool, StoreError>;

    /// Replaces the credential of the same name. It returns `false`, and stores nothing, where
    /// none has that name.
    ///
    /// # Errors
    ///
    /// Fails when the store does.
    fn replace_sealed(&self, credential: &SealedCredential) -> Result<bool, StoreError>;

    /// Deletes the credential of the name. It returns `false` where none has that name.
    ///
    /// # Errors
    ///
    /// Fails when the store does.
    fn delete_sealed(&self, name: &str) -> Result<bool, StoreError>;

    /// The credentials stored, of the scope where one is given, ordered by name.
    ///
    /// # Errors
    ///
    /// Fails when the store does.
    fn sealed(&self, scope: Option<&str>) -> Result<Vec<SealedCredential>, StoreError>;

    /// The check value of the key (§9): the one stored, or `fresh`, which it stores where none is.
    ///
    /// # Errors
    ///
    /// Fails when the store does.
    fn check_value(&self, fresh: &[u8]) -> Result<Vec<u8>, StoreError>;
}

/// Why a credential was not written or not deleted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CredentialError {
    /// The name is empty, longer than 64 characters, or holds a character other than a letter, a
    /// digit, `.`, `_`, or `-`.
    InvalidName,
    /// A credential of that name exists.
    Taken,
    /// No credential has that name.
    Unknown,
    /// The sealer failed.
    Seal(SealError),
    /// The store failed.
    Store(StoreError),
}

impl fmt::Display for CredentialError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidName => write!(f, "a credential's name {}", core_model::InvalidName),
            Self::Taken => write!(f, "a credential of that name exists"),
            Self::Unknown => write!(f, "no credential has that name"),
            Self::Seal(error) => error.fmt(f),
            Self::Store(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for CredentialError {}

impl From<StoreError> for CredentialError {
    fn from(error: StoreError) -> Self {
        Self::Store(error)
    }
}

impl From<SealError> for CredentialError {
    fn from(error: SealError) -> Self {
        Self::Seal(error)
    }
}

/// Why the keyring did not open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyringError {
    /// The key does not open the check value the store keeps: it is not the key the credentials
    /// were sealed with.
    WrongKey,
    /// The sealer failed.
    Seal(SealError),
    /// The store failed.
    Store(StoreError),
}

impl fmt::Display for KeyringError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WrongKey => f.write_str(
                "the key does not open the check value of the database: it is not the key the \
                 stored credentials were sealed with",
            ),
            Self::Seal(error) => error.fmt(f),
            Self::Store(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for KeyringError {}

/// Inbound: an administrator writes and deletes credentials, and an operator lists them. No
/// method returns a secret (§11).
pub trait Credentials: Send + Sync {
    /// Seals and stores a new credential of the name and scope.
    ///
    /// # Errors
    ///
    /// Refuses an invalid or a taken name, or fails with the sealer or the store.
    fn add_credential(
        &self,
        name: &str,
        scope: &str,
        credential: &Credential,
    ) -> Result<CredentialEntry, CredentialError>;

    /// Seals and stores the credential of the name anew, for the scope given: a rotation.
    ///
    /// # Errors
    ///
    /// Refuses a name no credential has, or fails with the sealer or the store.
    fn replace_credential(
        &self,
        name: &str,
        scope: &str,
        credential: &Credential,
    ) -> Result<CredentialEntry, CredentialError>;

    /// Deletes the credential of the name.
    ///
    /// # Errors
    ///
    /// Refuses a name no credential has, or fails with the store.
    fn delete_credential(&self, name: &str) -> Result<(), CredentialError>;

    /// Every credential, ordered by name, without its secrets.
    ///
    /// # Errors
    ///
    /// Fails with the store.
    fn credentials(&self) -> Result<Vec<CredentialEntry>, StoreError>;
}

/// The credentials a job of a scope receives (§8).
#[derive(Debug, Default)]
pub struct ScopeCredentials {
    /// Each credential of the scope that opened, ordered by name.
    pub credentials: Vec<Credential>,
    /// Each credential of the scope that did not open, by its name and scope alone, left out.
    pub unopened: Vec<(String, String)>,
}

/// The tag that begins the associated data of a credential (§6).
const CREDENTIAL_TAG: &[u8] = b"scout.credential\0";

/// The tag that is the associated data of the check value (§9).
const CHECK_TAG: &[u8] = b"scout.check\0";

/// The fixed plaintext of the check value (§9).
const CHECK_PLAINTEXT: &[u8] = b"the key of this scout database";

/// The byte that names the format of a sealed credential (§5).
const FORMAT_1: u8 = 1;

/// The associated data of a credential: its tag, then its name and its scope, each prefixed by its
/// length (§6).
fn associated(name: &str, scope: &str) -> Vec<u8> {
    let mut data = Vec::with_capacity(CREDENTIAL_TAG.len() + 8 + name.len() + scope.len());
    data.extend_from_slice(CREDENTIAL_TAG);
    for part in [name, scope] {
        data.extend_from_slice(&len_of(part.len()).to_be_bytes());
        data.extend_from_slice(part.as_bytes());
    }
    data
}

/// A length as the encodings write it. A name, a scope, or a secret of 4 GiB does not pass the body
/// limit of any adapter; one that did would be cut, and would not decode.
fn len_of(len: usize) -> u32 {
    u32::try_from(len).unwrap_or(u32::MAX)
}

/// The fields of a credential that the plaintext holds, in order.
enum Field<'a> {
    Byte(u8),
    Text(&'a str),
}

fn fields(credential: &Credential) -> Vec<Field<'_>> {
    match credential {
        Credential::Community(secret) => vec![Field::Byte(0), Field::Text(secret.expose())],
        Credential::User { name, security } => {
            let mut fields = vec![Field::Byte(1), Field::Text(name)];
            match security {
                Security::None => fields.push(Field::Byte(0)),
                Security::Auth(auth) => {
                    fields.push(Field::Byte(1));
                    fields.extend(auth_fields(auth));
                }
                Security::AuthPriv(auth, privacy) => {
                    fields.push(Field::Byte(2));
                    fields.extend(auth_fields(auth));
                    fields.push(Field::Byte(cipher_code(privacy.cipher)));
                    fields.push(Field::Text(privacy.password.expose()));
                }
            }
            fields
        }
    }
}

fn auth_fields(auth: &Auth) -> [Field<'_>; 2] {
    [
        Field::Byte(digest_code(auth.digest)),
        Field::Text(auth.password.expose()),
    ]
}

/// The plaintext of a credential: the byte of its format, then its fields, a text prefixed by its
/// length (§5). It is written into room reserved whole, so no reallocation leaves a copy behind.
fn encode(credential: &Credential) -> Zeroizing<Vec<u8>> {
    let fields = fields(credential);
    let len = 1 + fields
        .iter()
        .map(|field| match field {
            Field::Byte(_) => 1,
            Field::Text(text) => 4 + text.len(),
        })
        .sum::<usize>();
    let mut plaintext = Zeroizing::new(Vec::with_capacity(len));
    plaintext.push(FORMAT_1);
    for field in fields {
        match field {
            Field::Byte(byte) => plaintext.push(byte),
            Field::Text(text) => {
                plaintext.extend_from_slice(&len_of(text.len()).to_be_bytes());
                plaintext.extend_from_slice(text.as_bytes());
            }
        }
    }
    plaintext
}

/// The text of the bytes, or, where they are not UTF-8, the bytes back in a holder that zeroes
/// them on drop: the error of `String::from_utf8` would drop them unzeroed (§12).
fn utf8(bytes: Vec<u8>) -> Result<String, Zeroizing<Vec<u8>>> {
    String::from_utf8(bytes).map_err(|error| Zeroizing::new(error.into_bytes()))
}

/// Reads a plaintext of the format 1.
struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn byte(&mut self) -> Option<u8> {
        let (&byte, rest) = self.0.split_first()?;
        self.0 = rest;
        Some(byte)
    }

    fn text(&mut self) -> Option<String> {
        let len = self.0.get(..4)?;
        let len = usize::try_from(u32::from_be_bytes(len.try_into().ok()?)).ok()?;
        let text = self.0.get(4..4 + len)?;
        self.0 = &self.0[4 + len..];
        utf8(text.to_vec()).ok()
    }

    fn secret(&mut self) -> Option<Secret> {
        self.text().map(Secret::new)
    }

    fn auth(&mut self) -> Option<Auth> {
        Some(Auth {
            digest: digest_of(self.byte()?)?,
            password: self.secret()?,
        })
    }
}

/// The credential of a plaintext, if it is one of a known format.
fn decode(plaintext: &[u8]) -> Option<Credential> {
    let mut reader = Reader(plaintext);
    if reader.byte()? != FORMAT_1 {
        return None;
    }
    let credential = match reader.byte()? {
        0 => Credential::Community(reader.secret()?),
        1 => {
            let name = reader.text()?;
            let security = match reader.byte()? {
                0 => Security::None,
                1 => Security::Auth(reader.auth()?),
                2 => {
                    let auth = reader.auth()?;
                    Security::AuthPriv(
                        auth,
                        Privacy {
                            cipher: cipher_of(reader.byte()?)?,
                            password: reader.secret()?,
                        },
                    )
                }
                _ => return None,
            };
            Credential::User { name, security }
        }
        _ => return None,
    };
    reader.0.is_empty().then_some(credential)
}

const DIGESTS: [Digest; 6] = [
    Digest::Md5,
    Digest::Sha1,
    Digest::Sha224,
    Digest::Sha256,
    Digest::Sha384,
    Digest::Sha512,
];

const CIPHERS: [Cipher; 5] = [
    Cipher::Des,
    Cipher::TripleDes,
    Cipher::Aes128,
    Cipher::Aes192,
    Cipher::Aes256,
];

fn digest_code(digest: Digest) -> u8 {
    match digest {
        Digest::Md5 => 1,
        Digest::Sha1 => 2,
        Digest::Sha224 => 3,
        Digest::Sha256 => 4,
        Digest::Sha384 => 5,
        Digest::Sha512 => 6,
    }
}

fn digest_of(code: u8) -> Option<Digest> {
    DIGESTS.into_iter().find(|d| digest_code(*d) == code)
}

fn cipher_code(cipher: Cipher) -> u8 {
    match cipher {
        Cipher::Des => 1,
        Cipher::TripleDes => 2,
        Cipher::Aes128 => 3,
        Cipher::Aes192 => 4,
        Cipher::Aes256 => 5,
    }
}

fn cipher_of(code: u8) -> Option<Cipher> {
    CIPHERS.into_iter().find(|c| cipher_code(*c) == code)
}

/// The entry of a credential of the name and scope.
fn entry_of(name: &str, scope: &str, credential: &Credential) -> CredentialEntry {
    let (kind, user) = match credential {
        Credential::Community(_) => (CredentialKind::Community, None),
        Credential::User { name, .. } => (CredentialKind::User, Some(name.clone())),
    };
    CredentialEntry {
        name: name.to_owned(),
        scope: scope.to_owned(),
        kind,
        user,
    }
}

/// The keyring of the core: it seals each credential before the store keeps it, and opens those of
/// a scope for a job. It writes each replacement or deletion with the gate before the scan dispatch
/// closed, and has the gate discard what the dispatch keeps before it opens again (§13).
pub struct Keyring {
    store: Arc<dyn CredentialStore>,
    sealer: Arc<dyn Sealer>,
    gate: Option<Arc<Gate>>,
}

impl Keyring {
    /// Opens the keyring on the store under the sealer's key. Where the store keeps no check value
    /// yet, it keeps one sealed with this key; where it keeps one, the key must open it (§9).
    ///
    /// # Errors
    ///
    /// Refuses a key that does not open the check value, without naming a secret, or fails with
    /// the sealer or the store.
    pub fn open(
        store: Arc<dyn CredentialStore>,
        sealer: Arc<dyn Sealer>,
        gate: Option<Arc<Gate>>,
    ) -> Result<Self, KeyringError> {
        let fresh = sealer
            .seal(CHECK_PLAINTEXT, CHECK_TAG)
            .map_err(KeyringError::Seal)?;
        let stored = store.check_value(&fresh).map_err(KeyringError::Store)?;
        match sealer.open(&stored, CHECK_TAG) {
            Ok(plaintext) if plaintext.as_slice() == CHECK_PLAINTEXT => Ok(Self {
                store,
                sealer,
                gate,
            }),
            _ => Err(KeyringError::WrongKey),
        }
    }

    fn sealed(
        &self,
        name: &str,
        scope: &str,
        credential: &Credential,
    ) -> Result<SealedCredential, CredentialError> {
        if Name::new(name).is_err() {
            return Err(CredentialError::InvalidName);
        }
        let sealed = self
            .sealer
            .seal(&encode(credential), &associated(name, scope))?;
        Ok(SealedCredential {
            entry: entry_of(name, scope, credential),
            sealed,
        })
    }

    /// Writes a replacement or a deletion with the gate closed. Where `write` changed a credential,
    /// the gate discards before it opens again, so no job opens credentials or dispatches between
    /// the commit and the discard. It closes the gate before it calls the store, and holds no lock
    /// of the store while it waits for the jobs, which read the store through the keyring. A
    /// failure of the store opens the gate again with the guard.
    fn changed(
        &self,
        write: impl FnOnce() -> Result<bool, StoreError>,
    ) -> Result<bool, StoreError> {
        let closed = self.gate.as_ref().map(|gate| gate.close());
        let changed = write()?;
        if let Some(closed) = closed.filter(|_| changed) {
            closed.discard();
        }
        Ok(changed)
    }

    /// The credentials of the scope, each opened under that scope; one that does not open is left
    /// out and named by its name and scope alone (§8).
    ///
    /// # Errors
    ///
    /// Fails with the store.
    pub fn for_scope(&self, scope: &str) -> Result<ScopeCredentials, StoreError> {
        let mut found = ScopeCredentials::default();
        for stored in self.store.sealed(Some(scope))? {
            let name = stored.entry.name;
            let opened = self
                .sealer
                .open(&stored.sealed, &associated(&name, scope))
                .ok()
                .and_then(|plaintext| decode(&plaintext));
            match opened {
                Some(credential) => found.credentials.push(credential),
                None => found.unopened.push((name, scope.to_owned())),
            }
        }
        Ok(found)
    }
}

impl Credentials for Keyring {
    fn add_credential(
        &self,
        name: &str,
        scope: &str,
        credential: &Credential,
    ) -> Result<CredentialEntry, CredentialError> {
        let sealed = self.sealed(name, scope, credential)?;
        if !self.store.add_sealed(&sealed)? {
            return Err(CredentialError::Taken);
        }
        Ok(sealed.entry)
    }

    fn replace_credential(
        &self,
        name: &str,
        scope: &str,
        credential: &Credential,
    ) -> Result<CredentialEntry, CredentialError> {
        let sealed = self.sealed(name, scope, credential)?;
        if !self.changed(|| self.store.replace_sealed(&sealed))? {
            return Err(CredentialError::Unknown);
        }
        Ok(sealed.entry)
    }

    fn delete_credential(&self, name: &str) -> Result<(), CredentialError> {
        if !self.changed(|| self.store.delete_sealed(name))? {
            return Err(CredentialError::Unknown);
        }
        Ok(())
    }

    fn credentials(&self) -> Result<Vec<CredentialEntry>, StoreError> {
        Ok(self
            .store
            .sealed(None)?
            .into_iter()
            .map(|stored| stored.entry)
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn user(security: Security) -> Credential {
        Credential::User {
            name: "fake-user".into(),
            security,
        }
    }

    fn auth(digest: Digest) -> Auth {
        Auth {
            digest,
            password: Secret::new("fake-auth-password"),
        }
    }

    fn shown(credential: &Credential) -> String {
        format!("{credential:?}")
            + &fields(credential)
                .iter()
                .map(|field| match field {
                    Field::Byte(byte) => byte.to_string(),
                    Field::Text(text) => (*text).to_owned(),
                })
                .collect::<Vec<_>>()
                .join("|")
    }

    // Verifies: SEC-credentials-sealed-in-sqlite
    /// The plaintext holds the whole credential behind the byte of its format, and decodes to it,
    /// of every kind, digest, and cipher (§5).
    #[test]
    fn a_credential_is_encoded_whole_behind_its_format_byte() {
        let mut credentials = vec![
            Credential::Community(Secret::new("fake-community")),
            user(Security::None),
        ];
        for digest in DIGESTS {
            credentials.push(user(Security::Auth(auth(digest))));
            for cipher in CIPHERS {
                credentials.push(user(Security::AuthPriv(
                    auth(digest),
                    Privacy {
                        cipher,
                        password: Secret::new("fake-priv-password"),
                    },
                )));
            }
        }
        for credential in &credentials {
            let plaintext = encode(credential);
            assert_eq!(plaintext[0], FORMAT_1);
            assert_eq!(plaintext.len(), plaintext.capacity(), "reserved whole");
            let decoded = decode(&plaintext).unwrap();
            assert_eq!(shown(&decoded), shown(credential));
        }
        let mut other_format = encode(&credentials[0]);
        other_format[0] = 2;
        assert!(decode(&other_format).is_none());
        let longer = [encode(&credentials[0]).as_slice(), &[0]].concat();
        assert!(decode(&longer).is_none());
        assert!(decode(&encode(&credentials[2])[..10]).is_none());
    }

    // Verifies: SEC-credentials-sealed-in-sqlite
    /// The associated data begins with a tag the check value does not share, then names the
    /// name and the scope each by its length, so no two pairs share it (§6).
    #[test]
    fn the_associated_data_names_the_name_and_the_scope_by_their_lengths() {
        assert_ne!(associated("ab", "c"), associated("a", "bc"));
        assert!(associated("a", "b").starts_with(CREDENTIAL_TAG));
        assert!(!associated("a", "b").starts_with(CHECK_TAG));
        assert!(!CHECK_TAG.starts_with(CREDENTIAL_TAG));
    }

    // Verifies: SEC-credentials-sealed-in-sqlite
    /// Bytes that are not UTF-8 come back in a holder that zeroes them on drop (§12), all of them.
    #[test]
    fn bytes_that_are_not_utf_8_are_zeroed_on_drop() {
        fn zeroed_on_drop<T: zeroize::ZeroizeOnDrop>(_: &T) {}
        let left = utf8(vec![b'x', 0xff, b'y']).unwrap_err();
        zeroed_on_drop(&left);
        assert_eq!(left.as_slice(), [b'x', 0xff, b'y']);
    }
}
