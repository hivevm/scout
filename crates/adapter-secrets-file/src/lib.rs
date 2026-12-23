//! The sealer of the credentials by XChaCha20-Poly1305 of RustCrypto, under the key of a key file of
//! the server (SEC-credentials-sealed-in-sqlite §1 to §4).
//!
//! The key file holds exactly the 32 bytes of the key, and only the service may read it: a file of
//! mode 0600 that [`create_key`] makes. [`FileSealer::open`] refuses a key file on which the group
//! or others have any right, and says why. A sealed value is its nonce of 24 bytes, drawn from the
//! random source of the operating system for each seal, then the ciphertext and its tag.
//!
//! Neither the key nor a plaintext goes into an error or a `Debug` form, and both zero their
//! memory on drop (§12).

use std::fmt;
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

use chacha20poly1305::aead::AeadInOut;
use chacha20poly1305::{KeyInit, Tag, XChaCha20Poly1305, XNonce};
use core_app::{SealError, Sealer};
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

/// The length of the key, and of the key file.
pub const KEY_LEN: usize = 32;

/// The length of a nonce, which stands first in a sealed value.
const NONCE_LEN: usize = 24;

/// The length of the tag, which stands last in a sealed value.
const TAG_LEN: usize = 16;

/// The rights of the group and of others, of which a key file must have none.
const GROUP_AND_OTHERS: u32 = 0o077;

/// The key of the sealer. It shows itself to no formatter and zeroes its memory on drop. It stands
/// on the heap, so a move of the key or of the sealer copies a pointer, not the key, and leaves no
/// copy on the stack that nothing zeroes (§12).
pub struct Key(Box<[u8; KEY_LEN]>);

impl Key {
    /// A key of zeroes, made on the heap, to be filled in its place.
    fn zeroed() -> Self {
        Self(Box::new([0; KEY_LEN]))
    }
}

impl Drop for Key {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

impl ZeroizeOnDrop for Key {}

impl fmt::Debug for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Key(***)")
    }
}

/// Why a key file was not created or not read. Each names the path, and none a byte of the key.
#[derive(Debug)]
pub enum KeyError {
    /// The file could not be opened, read, or written.
    Io(PathBuf, io::Error),
    /// A file exists at the path, which `create_key` does not overwrite.
    Exists(PathBuf),
    /// The group or others have a right on the file.
    Exposed {
        /// The key file.
        path: PathBuf,
        /// Its mode, the rights alone.
        mode: u32,
    },
    /// The file does not hold exactly 32 bytes.
    Length(PathBuf),
    /// The random source of the operating system failed.
    Random(PathBuf),
}

impl fmt::Display for KeyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(path, error) => write!(f, "the key file {}: {error}", path.display()),
            Self::Exists(path) => write!(
                f,
                "the key file {} exists; a new key would lose every stored credential",
                path.display()
            ),
            Self::Exposed { path, mode } => write!(
                f,
                "the key file {} has mode {mode:04o}, which gives its group or others a right on \
                 it; it must be 0600, for the service alone",
                path.display()
            ),
            Self::Length(path) => write!(
                f,
                "the key file {} does not hold exactly {KEY_LEN} bytes",
                path.display()
            ),
            Self::Random(path) => write!(
                f,
                "the key file {}: the random source of the operating system failed",
                path.display()
            ),
        }
    }
}

impl std::error::Error for KeyError {}

/// Creates a key file at `path`: 32 bytes from the random source of the operating system, in a
/// new file of mode 0600 (§3). It refuses a path that exists.
///
/// # Errors
///
/// Refuses a path that exists, or fails with the random source or the file system.
pub fn create_key(path: &Path) -> Result<(), KeyError> {
    let mut key = Key::zeroed();
    getrandom::fill(key.0.as_mut_slice()).map_err(|_| KeyError::Random(path.to_owned()))?;
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
        .map_err(|error| match error.kind() {
            io::ErrorKind::AlreadyExists => KeyError::Exists(path.to_owned()),
            _ => KeyError::Io(path.to_owned(), error),
        })?;
    file.write_all(key.0.as_slice())
        .and_then(|()| file.sync_all())
        .map_err(|error| KeyError::Io(path.to_owned(), error))
}

/// The sealer under the key of a key file.
#[derive(Debug)]
pub struct FileSealer {
    key: Key,
}

impl FileSealer {
    /// Reads the key file at `path` (§4). It checks the mode on the file it opened, and refuses
    /// one on which the group or others have any right, and one that does not hold exactly 32
    /// bytes.
    ///
    /// # Errors
    ///
    /// Refuses the file and says why, naming the path.
    pub fn open(path: &Path) -> Result<Self, KeyError> {
        let io = |error| KeyError::Io(path.to_owned(), error);
        let mut file = File::open(path).map_err(io)?;
        let mode = file.metadata().map_err(io)?.permissions().mode() & 0o7777;
        if mode & GROUP_AND_OTHERS != 0 {
            return Err(KeyError::Exposed {
                path: path.to_owned(),
                mode,
            });
        }
        let mut key = Key::zeroed();
        // One byte more than the key, so that a longer file is seen.
        let mut read = Zeroizing::new([0u8; KEY_LEN + 1]);
        let mut len = 0;
        loop {
            match file.read(&mut read[len..]).map_err(io)? {
                0 => break,
                n => len += n,
            }
            if len == read.len() {
                break;
            }
        }
        if len != KEY_LEN {
            return Err(KeyError::Length(path.to_owned()));
        }
        key.0.copy_from_slice(&read[..KEY_LEN]);
        Ok(Self { key })
    }

    /// The cipher under the key, which it takes by reference, so no copy of the key stands on the
    /// stack. With the feature `zeroize` of chacha20poly1305, the cipher zeroes its own copy of
    /// the key on drop.
    fn cipher(&self) -> XChaCha20Poly1305 {
        XChaCha20Poly1305::new((&*self.key.0).into())
    }
}

impl Sealer for FileSealer {
    /// The nonce, then the ciphertext and its tag (§2). The plaintext is encrypted in the place it
    /// was copied to, which was reserved whole, so no copy of it stays behind.
    fn seal(&self, plaintext: &[u8], associated: &[u8]) -> Result<Vec<u8>, SealError> {
        let mut nonce = [0u8; NONCE_LEN];
        getrandom::fill(&mut nonce).map_err(|_| SealError::Random)?;
        let mut sealed = Vec::with_capacity(NONCE_LEN + plaintext.len() + TAG_LEN);
        sealed.extend_from_slice(&nonce);
        sealed.extend_from_slice(plaintext);
        let tag = self
            .cipher()
            .encrypt_inout_detached(
                &XNonce::from(nonce),
                associated,
                sealed[NONCE_LEN..].as_mut().into(),
            )
            .map_err(|_| {
                sealed.zeroize();
                SealError::Refused
            })?;
        sealed.extend_from_slice(&tag);
        Ok(sealed)
    }

    fn open(&self, sealed: &[u8], associated: &[u8]) -> Result<Zeroizing<Vec<u8>>, SealError> {
        if sealed.len() < NONCE_LEN + TAG_LEN {
            return Err(SealError::Refused);
        }
        let (nonce, rest) = sealed.split_at(NONCE_LEN);
        let (ciphertext, tag) = rest.split_at(rest.len() - TAG_LEN);
        let nonce = XNonce::try_from(nonce).map_err(|_| SealError::Refused)?;
        let tag = Tag::try_from(tag).map_err(|_| SealError::Refused)?;
        let mut plaintext = Zeroizing::new(ciphertext.to_vec());
        self.cipher()
            .decrypt_inout_detached(&nonce, associated, plaintext.as_mut_slice().into(), &tag)
            .map_err(|_| SealError::Refused)?;
        Ok(plaintext)
    }
}
