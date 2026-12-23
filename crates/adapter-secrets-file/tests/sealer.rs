//! The key file and the sealer, through the Sealer port (SEC-credentials-sealed-in-sqlite). The
//! plaintexts are obvious fakes.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

use adapter_secrets_file::{FileSealer, Key, KeyError, create_key};
use core_app::{SealError, Sealer};
use tempfile::TempDir;

const PLAINTEXT: &[u8] = b"fake-community-for-tests";

/// A new key file in a new directory, which goes with it.
fn key_file() -> (TempDir, PathBuf) {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("scout.key");
    create_key(&path).unwrap();
    (dir, path)
}

fn sealer(path: &Path) -> FileSealer {
    FileSealer::open(path).unwrap()
}

/// A file of the given bytes and mode, at a new path of `dir`.
fn file_of(dir: &TempDir, name: &str, bytes: &[u8], mode: u32) -> PathBuf {
    let path = dir.path().join(name);
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&path)
        .unwrap();
    file.write_all(bytes).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(mode)).unwrap();
    path
}

// Verifies: SEC-credentials-sealed-in-sqlite
/// Two seals of one plaintext differ, each by its own nonce first, and each opens to the
/// plaintext (§2).
#[test]
fn two_seals_of_one_plaintext_differ_and_each_opens() {
    let (_dir, path) = key_file();
    let sealer = sealer(&path);
    let first = sealer.seal(PLAINTEXT, b"name").unwrap();
    let second = sealer.seal(PLAINTEXT, b"name").unwrap();
    assert_ne!(first[..24], second[..24], "each seal draws its own nonce");
    assert_ne!(first, second);
    assert_eq!(
        first.len(),
        24 + PLAINTEXT.len() + 16,
        "nonce, ciphertext, tag"
    );
    for sealed in [&first, &second] {
        assert!(
            !sealed.windows(PLAINTEXT.len()).any(|w| w == PLAINTEXT),
            "a sealed value holds no plaintext"
        );
        assert_eq!(sealer.open(sealed, b"name").unwrap().as_slice(), PLAINTEXT);
    }
}

// Verifies: SEC-credentials-sealed-in-sqlite
/// A sealed value does not open under another key, under other associated data, or with a byte
/// changed, and the refusal holds no part of it (§2, §6).
#[test]
fn a_sealed_value_opens_under_its_key_and_associated_data_alone() {
    let (_dir, path) = key_file();
    let (_other_dir, other_path) = key_file();
    let sealer = sealer(&path);
    let sealed = sealer.seal(PLAINTEXT, b"credential a in scope a").unwrap();

    let refused = [
        FileSealer::open(&other_path)
            .unwrap()
            .open(&sealed, b"credential a in scope a"),
        sealer.open(&sealed, b"credential b in scope a"),
        sealer.open(&sealed, b"credential a in scope b"),
        sealer.open(&sealed, b""),
        sealer.open(&sealed[..sealed.len() - 1], b"credential a in scope a"),
        sealer.open(&sealed[..39], b"credential a in scope a"),
    ];
    for result in refused {
        assert_eq!(result.unwrap_err(), SealError::Refused);
    }
    for at in [0, 24, sealed.len() - 1] {
        let mut changed = sealed.clone();
        changed[at] ^= 1;
        assert_eq!(
            sealer
                .open(&changed, b"credential a in scope a")
                .unwrap_err(),
            SealError::Refused,
            "a byte changed at {at}"
        );
    }
    assert!(!format!("{:?} {}", SealError::Refused, SealError::Refused).contains("fake"));
}

// Verifies: SEC-credentials-sealed-in-sqlite
/// A key file on which the group or others have any right is refused, and the refusal names the
/// path, the mode, and why (§3, §4).
#[test]
fn a_key_file_the_group_or_others_may_use_is_refused_with_a_reason() {
    let dir = TempDir::new().unwrap();
    for (n, mode) in [0o640, 0o604, 0o620, 0o602, 0o610, 0o601, 0o644, 0o666]
        .into_iter()
        .enumerate()
    {
        let path = file_of(&dir, &format!("key{n}"), &[7; 32], mode);
        let error = FileSealer::open(&path).unwrap_err();
        assert!(
            matches!(error, KeyError::Exposed { mode: m, .. } if m == mode),
            "{mode:o}: {error:?}"
        );
        let message = error.to_string();
        assert!(message.contains(&path.display().to_string()), "{message}");
        assert!(message.contains(&format!("{mode:04o}")), "{message}");
        assert!(message.contains("group or others"), "{message}");
    }
    for mode in [0o600, 0o400] {
        let path = file_of(&dir, &format!("fine{mode:o}"), &[7; 32], mode);
        assert!(FileSealer::open(&path).is_ok(), "{mode:o}");
    }
}

// Verifies: SEC-credentials-sealed-in-sqlite
/// A key file that does not hold exactly 32 bytes is refused, by its path, and no message shows a
/// byte of a key (§3, §4).
#[test]
fn a_key_file_not_of_32_bytes_is_refused() {
    let dir = TempDir::new().unwrap();
    for len in [0, 31, 33, 64] {
        let path = file_of(&dir, &format!("key{len}"), &vec![0x5a; len], 0o600);
        let error = FileSealer::open(&path).unwrap_err();
        assert!(matches!(error, KeyError::Length(_)), "{len}: {error:?}");
        assert!(error.to_string().contains(&path.display().to_string()));
    }
    let missing = dir.path().join("missing");
    let error = FileSealer::open(&missing).unwrap_err();
    assert!(matches!(error, KeyError::Io(..)), "{error:?}");
    assert!(error.to_string().contains(&missing.display().to_string()));
    let path = file_of(&dir, "key", &[0x5a; 32], 0o600);
    assert_eq!(
        format!("{:?}", sealer(&path)),
        "FileSealer { key: Key(***) }"
    );
}

// Verifies: SEC-credentials-sealed-in-sqlite
/// The key command's function makes a file of 32 bytes and mode 0600, a new key each time, and
/// refuses a path that exists, which it leaves as it was (§3).
#[test]
fn a_created_key_file_holds_32_bytes_of_mode_0600_and_an_existing_path_is_refused() {
    let (dir, path) = key_file();
    let metadata = fs::metadata(&path).unwrap();
    assert_eq!(metadata.len(), 32);
    assert_eq!(metadata.permissions().mode() & 0o7777, 0o600);
    let key = fs::read(&path).unwrap();

    let error = create_key(&path).unwrap_err();
    assert!(matches!(error, KeyError::Exists(_)), "{error:?}");
    assert!(error.to_string().contains(&path.display().to_string()));
    assert_eq!(
        fs::read(&path).unwrap(),
        key,
        "the existing key is left as it was"
    );

    let second = dir.path().join("second.key");
    create_key(&second).unwrap();
    assert_ne!(fs::read(&second).unwrap(), key, "each key is drawn anew");
}

// Verifies: SEC-credentials-sealed-in-sqlite
/// The key zeroes its memory on drop (§12): a bound the compiler checks.
#[test]
fn the_key_is_zeroed_on_drop() {
    fn zeroed_on_drop<T: zeroize::ZeroizeOnDrop>() {}
    zeroed_on_drop::<Key>();
}

// Verifies: SEC-credentials-sealed-in-sqlite
/// The key stands on the heap, so a move of the key or of the sealer copies a pointer and leaves no
/// unzeroed copy of the key on the stack (§12).
#[test]
fn a_move_of_the_key_or_the_sealer_copies_no_byte_of_the_key() {
    assert_eq!(size_of::<Key>(), size_of::<usize>());
    assert_eq!(size_of::<FileSealer>(), size_of::<usize>());
}
