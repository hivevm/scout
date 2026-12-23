//! The binary `scout serve`: it starts from a configuration file, serves the API with the
//! collector of SNMP wired in, and refuses to start where the file names another address than the
//! API's ADR allows (API-rest-on-axum-with-tokens §4). The secrets are obvious fakes.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use adapter_snmp::simulator::{Agent, Device};
use serde_json::{Value, json};
use tempfile::TempDir;

const FAKE_COMMUNITY: &str = "fake-community-serve-1";

fn scout(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_scout"))
        .args(args)
        .output()
        .unwrap()
}

/// The paths of a server in the directory: its database with an administrator's token, its key
/// file, and its state directory. Returns the token's secret.
fn prepare(dir: &TempDir) -> String {
    let path = |name: &str| dir.path().join(name).to_str().unwrap().to_owned();
    assert!(
        scout(&["key", "create", &path("scout.key")])
            .status
            .success()
    );
    let made = scout(&[
        "token",
        "create",
        "administer",
        "admin",
        "--database",
        &path("scout.db"),
    ]);
    assert!(made.status.success());
    std::fs::create_dir(dir.path().join("state")).unwrap();
    String::from_utf8(made.stdout).unwrap().trim().to_owned()
}

fn write_config(dir: &TempDir, listen: &str, extra: &str) -> std::path::PathBuf {
    let path = |name: &str| dir.path().join(name).display().to_string();
    let config = dir.path().join("scout.conf");
    std::fs::write(
        &config,
        format!(
            "# the server of the test\ndatabase = {}\nkey = {}\nlisten = {listen}\nstate = {}\n{extra}",
            path("scout.db"),
            path("scout.key"),
            path("state"),
        ),
    )
    .unwrap();
    config
}

/// The server process, stopped when dropped.
struct Server(Child);

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn send(
    address: SocketAddr,
    method: &str,
    path: &str,
    token: &str,
    body: Option<&Value>,
) -> (u16, Value) {
    let body = body.map(Value::to_string).unwrap_or_default();
    let request = format!(
        "{method} {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\
         Authorization: Bearer {token}\r\nContent-Type: application/json\r\n\
         Content-Length: {}\r\n\r\n{body}",
        body.len()
    );
    let mut stream = TcpStream::connect(address).unwrap();
    stream.write_all(request.as_bytes()).unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();
    let (head, body) = response.split_once("\r\n\r\n").unwrap();
    let status = head.split(' ').nth(1).unwrap().parse().unwrap();
    (status, serde_json::from_str(body).unwrap_or(Value::Null))
}

fn serve(config: &Path) -> (Server, SocketAddr) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_scout"))
        .args(["serve", "--config"])
        .arg(config)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut line = String::new();
    BufReader::new(child.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    let server = Server(child);
    let address = line
        .trim()
        .strip_prefix("listening on ")
        .unwrap_or_else(|| panic!("the server said {line:?}"))
        .parse()
        .unwrap();
    (server, address)
}

// Verifies: API-rest-on-axum-with-tokens G-1
/// The binary starts from a configuration file, serves the API, and runs a scope of one simulated
/// agent through the collector of SNMP it wires.
#[test]
fn the_binary_serves_the_api_from_a_configuration_file_and_runs_a_scope() {
    let agent = Agent::start(
        "127.0.0.2:0".parse().unwrap(),
        FAKE_COMMUNITY,
        Device {
            name: "sw-serve".into(),
            engine_id: b"\x80\x00\x1f\x88\x04sim-serve".to_vec(),
            interfaces: vec![(1, "ge1".into())],
            neighbours: Vec::new(),
        }
        .objects(),
    )
    .unwrap();
    let dir = TempDir::new().unwrap();
    let admin = prepare(&dir);
    let port = agent.address().port();
    let config = write_config(
        &dir,
        "127.0.0.1:0",
        &format!("snmp_port = {port}\nsnmp_timeout_ms = 300\nsnmp_retries = 0\n"),
    );
    let (_server, address) = serve(&config);

    let (status, body) = send(
        address,
        "PUT",
        "/api/v1/scopes/lab",
        &admin,
        Some(&json!({ "ranges": ["127.0.0.2"] })),
    );
    assert_eq!(status, 200, "{body}");
    let credential = json!({ "name": "lab-v2c", "scope": "lab", "community": FAKE_COMMUNITY });
    let (status, body) = send(
        address,
        "POST",
        "/api/v1/credentials",
        &admin,
        Some(&credential),
    );
    assert_eq!(status, 201, "{body}");
    let (status, body) = send(
        address,
        "POST",
        "/api/v1/runs",
        &admin,
        Some(&json!({ "scope": "lab" })),
    );
    assert_eq!(status, 202, "{body}");
    let run = format!("/api/v1/runs/{}", body["id"].as_str().unwrap());
    let deadline = Instant::now() + Duration::from_secs(30);
    let status = loop {
        let (_, status) = send(address, "GET", &run, &admin, None);
        if status["state"] == "completed" {
            break status;
        }
        assert!(Instant::now() < deadline, "{status}");
        std::thread::sleep(Duration::from_millis(20));
    };
    assert_eq!(status["done"], json!(["127.0.0.2"]), "{status}");
    let (_, devices) = send(address, "GET", "/api/v1/devices", &admin, None);
    assert_eq!(devices["total"], 1, "{devices}");
}

// Verifies: API-rest-on-axum-with-tokens
/// A configuration that names an address other than loopback without a certificate: the binary
/// refuses to start and says why.
#[test]
fn the_binary_refuses_another_listen_address_without_a_certificate() {
    for listen in ["0.0.0.0:0", "[::]:0"] {
        let dir = TempDir::new().unwrap();
        prepare(&dir);
        let config = write_config(&dir, listen, "");
        let refused = scout(&["serve", "--config", config.to_str().unwrap()]);
        assert!(!refused.status.success(), "{listen}");
        assert!(refused.stdout.is_empty(), "{listen}");
        let said = String::from_utf8(refused.stderr).unwrap();
        assert!(said.contains("is no loopback address"), "{listen}: {said}");
        assert!(
            said.contains("no certificate is configured"),
            "{listen}: {said}"
        );
    }
}

// Verifies: API-rest-on-axum-with-tokens
/// A refused listen address is refused before the collector opens and the database is created:
/// the state directory stays empty, and no database file appears.
#[test]
fn a_refused_listen_address_leaves_no_database_and_no_state() {
    let dir = TempDir::new().unwrap();
    prepare(&dir);
    let config = dir.path().join("fresh.conf");
    std::fs::write(
        &config,
        format!(
            "database = {}\nkey = {}\nlisten = 0.0.0.0:0\nstate = {}\n",
            dir.path().join("fresh.db").display(),
            dir.path().join("scout.key").display(),
            dir.path().join("state").display(),
        ),
    )
    .unwrap();

    let refused = scout(&["serve", "--config", config.to_str().unwrap()]);

    assert!(!refused.status.success());
    let said = String::from_utf8(refused.stderr).unwrap();
    assert!(said.contains("is no loopback address"), "{said}");
    assert!(
        !dir.path().join("fresh.db").exists(),
        "a database was created"
    );
    let state: Vec<_> = std::fs::read_dir(dir.path().join("state"))
        .unwrap()
        .collect();
    assert!(state.is_empty(), "the collector wrote its state: {state:?}");
}

// Verifies: API-rest-on-axum-with-tokens
/// A configuration that misses a setting, or names one the server does not know, is refused, and
/// the refusal names it.
#[test]
fn a_configuration_with_a_wrong_or_missing_setting_is_refused_by_name() {
    let dir = TempDir::new().unwrap();
    prepare(&dir);
    for (text, named) in [
        ("listen = 127.0.0.1:0\n", "database"),
        (
            "database = x\nkey = y\nlisten = 127.0.0.1:0\nstate = z\nport = 1\n",
            "port",
        ),
        (
            "database = x\nkey = y\nlisten = loopback\nstate = z\n",
            "listen",
        ),
    ] {
        let config = dir.path().join("wrong.conf");
        std::fs::write(&config, text).unwrap();
        let refused = scout(&["serve", "--config", config.to_str().unwrap()]);
        assert!(!refused.status.success(), "{text}");
        let said = String::from_utf8(refused.stderr).unwrap();
        assert!(said.contains(named), "{text}: {said}");
    }
}
