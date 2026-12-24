//! The key file of the credentials at the start of the application, and the command that makes it
//! (SEC-credentials-sealed-in-sqlite §3, §4, §9). The secrets are obvious fakes.

mod common;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::sync::Arc;

use adapter_memory::MemoryRepository;
use adapter_secrets_file::FileSealer;
use app::{App, Config, OpenError};
use core_app::{CredentialStore, Credentials, Keyring, KeyringError};
use core_model::{Credential, Secret};
use tempfile::TempDir;

const FAKE_COMMUNITY: &str = "fake-community-key-1";

fn key(dir: &TempDir, name: &str) -> std::path::PathBuf {
    let path = dir.path().join(name);
    app::create_key(&path).unwrap();
    path
}

/// The text of the key file as a reader of a message would see it, raw and in hexadecimal.
fn shown_key(path: &Path) -> [String; 2] {
    let bytes = fs::read(path).unwrap();
    let hex = bytes.iter().map(|b| format!("{b:02x}")).collect();
    [String::from_utf8_lossy(&bytes).into_owned(), hex]
}

// Verifies: SEC-credentials-sealed-in-sqlite Q-1
/// The application refuses to start under a key that does not open the check value the database
/// keeps, and says why without naming a secret or the key (§9).
#[test]
fn a_wrong_key_refuses_to_start_and_names_no_secret() {
    let dir = TempDir::new().unwrap();
    let database = dir.path().join("scout.db");
    let right = key(&dir, "right.key");
    {
        let app = App::open(
            &Config::new(database.clone(), right.clone()),
            common::idle(),
        )
        .unwrap();
        app.keyring()
            .add_credential(
                "lab-v2c",
                "lab",
                &Credential::Community(Secret::new(FAKE_COMMUNITY)),
            )
            .unwrap();
    }
    let wrong = key(&dir, "wrong.key");
    let refused = App::open(
        &Config::new(database.clone(), wrong.clone()),
        common::idle(),
    )
    .err();
    assert!(
        matches!(refused, Some(OpenError::Keyring(KeyringError::WrongKey))),
        "{refused:?}"
    );
    let error = refused.unwrap();
    let said = format!("{error} {error:?}");
    assert!(said.contains("does not open the check value"), "{said}");
    assert!(!said.contains(FAKE_COMMUNITY), "{said}");
    for key in [&right, &wrong] {
        for shown in shown_key(key) {
            assert!(!said.contains(&shown), "{said}");
        }
    }
    // The right key still opens it, and the credential with it.
    let app = App::open(&Config::new(database, right), common::idle()).unwrap();
    assert_eq!(app.keyring().for_scope("lab").unwrap().credentials.len(), 1);
}

// Verifies: SEC-credentials-sealed-in-sqlite
/// The application refuses to start on a key file that the group or others may use, names the
/// path and says why, and reads the key file before it opens the database (§4).
#[test]
fn a_key_file_readable_by_others_refuses_to_start_and_says_why() {
    let dir = TempDir::new().unwrap();
    let database = dir.path().join("scout.db");
    let path = key(&dir, "scout.key");
    for mode in [0o644, 0o640, 0o604, 0o660] {
        fs::set_permissions(&path, fs::Permissions::from_mode(mode)).unwrap();
        let refused = App::open(&Config::new(database.clone(), path.clone()), common::idle()).err();
        let Some(OpenError::Key(error)) = refused else {
            panic!("{mode:o}: {refused:?}");
        };
        let said = error.to_string();
        assert!(said.contains(&path.display().to_string()), "{said}");
        assert!(said.contains("group or others"), "{said}");
        assert!(said.contains(&format!("{mode:04o}")), "{said}");
        assert!(
            !database.exists(),
            "the database was opened before the key was read"
        );
    }
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
    assert!(App::open(&Config::new(database.clone(), path), common::idle()).is_ok());
    assert!(database.exists());
}

// Verifies: SEC-credentials-sealed-in-sqlite
/// The command `scout key create` makes a key file of 32 bytes and mode 0600 that the application
/// opens, and refuses a path that exists, which it leaves as it was (§3).
#[test]
fn the_key_command_creates_a_key_file_of_mode_0600_and_refuses_an_existing_path() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("scout.key");
    let create = || {
        std::process::Command::new(env!("CARGO_BIN_EXE_scout"))
            .args(["key", "create"])
            .arg(&path)
            .output()
            .unwrap()
    };
    let made = create();
    assert!(made.status.success(), "{made:?}");
    assert!(made.stderr.is_empty(), "{made:?}");
    let metadata = fs::metadata(&path).unwrap();
    assert_eq!(metadata.len(), 32);
    assert_eq!(metadata.permissions().mode() & 0o7777, 0o600);
    let key = fs::read(&path).unwrap();
    let stdout = String::from_utf8(made.stdout).unwrap();
    for shown in shown_key(&path) {
        assert!(!stdout.contains(&shown), "{stdout}");
    }

    let again = create();
    assert!(!again.status.success());
    assert!(again.stdout.is_empty());
    let said = String::from_utf8(again.stderr).unwrap();
    assert!(said.contains(&path.display().to_string()), "{said}");
    assert!(said.contains("exists"), "{said}");
    assert_eq!(fs::read(&path).unwrap(), key);

    assert!(
        App::open(
            &Config::new(dir.path().join("scout.db"), path),
            common::idle()
        )
        .is_ok()
    );
}

// Verifies: SEC-credentials-sealed-in-sqlite
/// Under the real cipher, the keyring binds a sealed credential to its name and its scope: the
/// sealed value of one credential, moved by a write to the store into another scope or under
/// another name, opens in neither, and is named in what did not open (§6).
#[test]
fn a_sealed_credential_moved_to_another_name_or_scope_does_not_open_under_the_real_cipher() {
    let dir = TempDir::new().unwrap();
    let sealer = FileSealer::open(&key(&dir, "scout.key")).unwrap();
    let store: Arc<dyn CredentialStore> = Arc::new(MemoryRepository::new());
    let keyring = Keyring::open(store.clone(), Arc::new(sealer), None).unwrap();
    keyring
        .add_credential(
            "b1",
            "b",
            &Credential::Community(Secret::new(FAKE_COMMUNITY)),
        )
        .unwrap();
    let b = keyring.for_scope("b").unwrap();
    assert_eq!(b.credentials.len(), 1);
    assert!(b.unopened.is_empty());

    let b1 = store.sealed(Some("b")).unwrap().remove(0);
    let mut moved = b1.clone();
    moved.entry.scope = "a".into();
    assert!(store.replace_sealed(&moved).unwrap());
    let mut renamed = b1;
    renamed.entry.name = "b2".into();
    assert!(store.add_sealed(&renamed).unwrap());

    let a = keyring.for_scope("a").unwrap();
    assert!(a.credentials.is_empty());
    assert_eq!(a.unopened, [("b1".to_owned(), "a".to_owned())]);
    let b = keyring.for_scope("b").unwrap();
    assert!(b.credentials.is_empty());
    assert_eq!(b.unopened, [("b2".to_owned(), "b".to_owned())]);
}
