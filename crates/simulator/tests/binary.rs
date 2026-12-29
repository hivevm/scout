//! The binary `simulator`: `serve` answers each generated device at its own loopback address and
//! the one UDP port they all use, `census` refuses a path without a database, and `record` prints
//! the recording of a database and refuses what it cannot record.

use std::io::{BufRead, BufReader};
use std::net::UdpSocket;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

const FAKE_COMMUNITY: &str = "fake-community-binary";

/// The simulator process, stopped when dropped.
struct Served(Child);

impl Drop for Served {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Starts `simulator serve` with five devices from 127.4.0.1 on, and waits for its line.
fn serve() -> (Served, u16) {
    // A port free on the first device's address, which the simulator binds next.
    let port = UdpSocket::bind("127.4.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let mut child = Command::new(env!("CARGO_BIN_EXE_simulator"))
        .args(["serve", "--devices", "5", "--first", "127.4.0.1"])
        .args(["--port", &port.to_string(), "--community", FAKE_COMMUNITY])
        .args(["--seed", "1"])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut line = String::new();
    BufReader::new(child.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    assert!(
        line.starts_with("serving 5 devices from 127.4.0.1 to 127.4.0.5"),
        "{line}"
    );
    (Served(child), port)
}

/// A GetRequest of SNMPv2c, RFC 3416, for `sysName.0` of SNMPv2-MIB, `1.3.6.1.2.1.1.5.0`, written
/// out by hand so that the test shares no encoder with the binary.
fn get_sys_name(community: &str) -> Vec<u8> {
    let binding = [
        0x30, 0x0c, 0x06, 0x08, 0x2b, 0x06, 0x01, 0x02, 0x01, 0x01, 0x05, 0x00, 0x05, 0x00,
    ];
    let mut pdu = vec![
        0xa0, 0x19, 0x02, 0x01, 0x07, 0x02, 0x01, 0x00, 0x02, 0x01, 0x00,
    ];
    pdu.extend([0x30, 0x0e]);
    pdu.extend(binding);
    let mut body = vec![
        0x02,
        0x01,
        0x01,
        0x04,
        u8::try_from(community.len()).unwrap(),
    ];
    body.extend(community.as_bytes());
    body.extend(pdu);
    let mut message = vec![0x30, u8::try_from(body.len()).unwrap()];
    message.extend(body);
    message
}

/// The answer of the address to the message, and the address it came from, or none in a second.
fn ask(address: &str, port: u16, message: &[u8]) -> Option<(Vec<u8>, String)> {
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    socket
        .set_read_timeout(Some(Duration::from_secs(1)))
        .unwrap();
    socket.send_to(message, (address, port)).unwrap();
    let mut buffer = [0u8; 1500];
    let (size, from) = socket.recv_from(&mut buffer).ok()?;
    Some((buffer[..size].to_vec(), from.ip().to_string()))
}

fn holds(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|w| w == needle)
}

#[test]
fn each_device_answers_at_its_own_address_with_its_own_name() {
    let (_served, port) = serve();
    for (address, name) in [
        ("127.4.0.1", "sim-0"),
        ("127.4.0.3", "sim-2"),
        ("127.4.0.5", "sim-4"),
    ] {
        let (answer, from) = ask(address, port, &get_sys_name(FAKE_COMMUNITY)).unwrap();
        assert_eq!(from, address);
        // The last binding's value, an OCTET STRING of the name.
        let value = [&[0x04, u8::try_from(name.len()).unwrap()], name.as_bytes()].concat();
        assert!(answer.ends_with(&value), "{answer:x?}");
        assert!(holds(&answer, &[0xa2]), "{answer:x?}");
    }
    assert_eq!(ask("127.4.0.6", port, &get_sys_name(FAKE_COMMUNITY)), None);
    assert_eq!(
        ask("127.4.0.2", port, &get_sys_name("fake-community-other")),
        None
    );
}

#[test]
fn the_census_refuses_a_path_without_a_database() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("none.db");
    let out = Command::new(env!("CARGO_BIN_EXE_simulator"))
        .args(["census", "--database", missing.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("no database at"));
    assert!(!missing.exists());
}

/// `simulator record` with the arguments given, and its output.
fn record(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_simulator"))
        .arg("record")
        .args(args)
        .output()
        .unwrap()
}

// Verifies: Q-6
/// `record` prints the recording of the database, here one that stores nothing, with the origin
/// given. The test cannot store an observation: the simulator names neither `core-app`, whose
/// `Repository` appends (ARC-ports-and-adapters), nor rusqlite
/// (API-subject-data-ends-after-absence §1).
#[test]
fn record_prints_the_recording_of_the_database_with_its_origin() {
    let dir = tempfile::tempdir().unwrap();
    // An empty file is an empty SQLite database, which opening migrates.
    let database = dir.path().join("scout.db");
    std::fs::write(&database, b"").unwrap();
    let out = record(&[
        "--database",
        database.to_str().unwrap(),
        "--origin",
        "a made-up switch",
    ]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        simulator::recording::render("a made-up switch", &[])
    );
}

// Verifies: Q-6
/// `record` refuses a path without a database, and creates none there, and refuses each argument
/// out of its place with its usage.
#[test]
fn record_refuses_a_missing_database_and_wrong_arguments() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("none.db");
    let path = missing.to_str().unwrap();
    let out = record(&["--database", path, "--origin", "x"]);
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("no database at"), "{stderr}");
    assert!(!missing.exists());
    for args in [
        ["--path", path, "--origin", "x"],
        ["--database", path, "--name", "x"],
    ] {
        let out = record(&args);
        assert!(!out.status.success(), "{args:?}");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(stderr.contains("usage: simulator"), "{args:?}: {stderr}");
    }
    let out = Command::new(env!("CARGO_BIN_EXE_simulator"))
        .args(["census", "--database", path, "--origin", "x"])
        .output()
        .unwrap();
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("usage: simulator"), "{stderr}");
}

/// Starts `simulator serve` with two devices from 127.4.1.1 on and the extra arguments, and waits
/// for its line.
fn serve_with(extra: &[&str]) -> (Served, u16) {
    let port = UdpSocket::bind("127.4.1.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let mut child = Command::new(env!("CARGO_BIN_EXE_simulator"))
        .args(["serve", "--devices", "2", "--first", "127.4.1.1"])
        .args(["--port", &port.to_string(), "--community", FAKE_COMMUNITY])
        .args(["--seed", "1"])
        .args(extra)
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut line = String::new();
    BufReader::new(child.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    assert!(line.starts_with("serving 2 devices"), "{extra:?}: {line}");
    (Served(child), port)
}

/// A GetNextRequest of SNMPv2c for `dot1dTpFdbStatus` of BRIDGE-MIB, `1.3.6.1.2.1.17.4.3.1.3`,
/// written out by hand as [`get_sys_name`] is.
fn get_next_fdb_status() -> Vec<u8> {
    let mut message = vec![0x30, 0x37, 0x02, 0x01, 0x01, 0x04, 0x15];
    message.extend(FAKE_COMMUNITY.as_bytes());
    message.extend([
        0xa1, 0x1b, 0x02, 0x01, 0x07, 0x02, 0x01, 0x00, 0x02, 0x01, 0x00,
    ]);
    message.extend([0x30, 0x10, 0x30, 0x0e, 0x06, 0x0a]);
    message.extend([0x2b, 0x06, 0x01, 0x02, 0x01, 0x11, 0x04, 0x03, 0x01, 0x03]);
    message.extend([0x05, 0x00]);
    message
}

// Verifies: G-9 API-forwarding-and-resolution-entries
/// `--endpoints 2` makes each device serve a forwarding table, which a GetNext from its status
/// column finds; without the flag the column holds nothing.
#[test]
fn serve_with_endpoints_serves_a_forwarding_table() {
    let column = [0x2b, 0x06, 0x01, 0x02, 0x01, 0x11, 0x04, 0x03, 0x01, 0x03];
    for (extra, served) in [(&["--endpoints", "2"][..], true), (&[][..], false)] {
        let (_served, port) = serve_with(extra);
        let (answer, _) = ask("127.4.1.2", port, &get_next_fdb_status()).unwrap();
        assert!(holds(&answer, &[0xa2]), "{answer:x?}");
        assert_eq!(holds(&answer, &column), served, "{extra:?}: {answer:x?}");
    }
}

/// `--endpoints` above 255 is refused with what it must be.
#[test]
fn serve_refuses_more_than_255_endpoints() {
    let out = Command::new(env!("CARGO_BIN_EXE_simulator"))
        .args([
            "serve",
            "--devices",
            "2",
            "--first",
            "127.4.2.1",
            "--port",
            "16999",
        ])
        .args([
            "--community",
            FAKE_COMMUNITY,
            "--seed",
            "1",
            "--endpoints",
            "256",
        ])
        .output()
        .unwrap();
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("--endpoints must lie from 0 to 255"),
        "{stderr}"
    );
}

/// Twelve arguments to `serve` without `--endpoints` among them are refused with the usage.
#[test]
fn serve_refuses_a_twelfth_argument_other_than_the_endpoints() {
    let out = Command::new(env!("CARGO_BIN_EXE_simulator"))
        .args([
            "serve",
            "--devices",
            "2",
            "--first",
            "127.4.2.1",
            "--port",
            "16999",
        ])
        .args(["--community", FAKE_COMMUNITY, "--seed", "1", "--hosts", "2"])
        .output()
        .unwrap();
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("--endpoints is missing"), "{stderr}");
    assert!(stderr.contains("usage: simulator serve"), "{stderr}");
}
