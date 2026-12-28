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

mod common;

use std::sync::Arc;
use std::time::SystemTime;

use adapter_sqlite::Clock;
use app::{App, Config, Parts, ServeConfig};
use core_app::{ObservationIntake, ScopeDefinition};
use core_model::kinds::{self, forwarding_status, identifier};
use core_model::schema::inventory::interface::v1::Interface;
use core_model::schema::inventory::system::v1::System;
use core_model::schema::topology::forwarding::v1::Forwarding;
use core_model::{Batch, Identifier, Kind, Name, Observation, Scope, Source};
use prost::Message;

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

/// Writes `extra` into a configuration whose database and state are fresh, runs `scout serve` on
/// it, and returns what it said on its refusal, after it checked that neither the database nor the
/// collector opened.
fn refused_before_anything_opens(extra: &str) -> String {
    let dir = TempDir::new().unwrap();
    prepare(&dir);
    let config = dir.path().join("fresh.conf");
    std::fs::write(
        &config,
        format!(
            "database = {}\nkey = {}\nlisten = 127.0.0.1:0\nstate = {}\n{extra}",
            dir.path().join("fresh.db").display(),
            dir.path().join("scout.key").display(),
            dir.path().join("state").display(),
        ),
    )
    .unwrap();

    // A server that starts says where it listens and serves on: it is stopped and fails the test,
    // where waiting for its end would wait forever. One that neither speaks nor ends in time fails
    // it too. Its stderr is read meanwhile, so that it never blocks on a full pipe.
    let mut server = Server(
        Command::new(env!("CARGO_BIN_EXE_scout"))
            .args(["serve", "--config"])
            .arg(&config)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let mut stderr = server.0.stderr.take().unwrap();
    let refusal = std::thread::spawn(move || {
        let mut refusal = String::new();
        stderr.read_to_string(&mut refusal).map(|_| refusal)
    });
    let stdout = server.0.stdout.take().unwrap();
    let (sender, first_line) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut said = String::new();
        let _ = sender.send(BufReader::new(stdout).read_line(&mut said).map(|_| said));
    });
    let said = first_line
        .recv_timeout(Duration::from_secs(10))
        .unwrap_or_else(|_| panic!("{extra}: the server neither refused nor started in 10 s"))
        .unwrap();
    assert!(said.is_empty(), "{extra}: the server started: {said}");
    let refusal = refusal.join().unwrap().unwrap();
    assert!(!server.0.wait().unwrap().success(), "{extra}");
    assert!(
        !dir.path().join("fresh.db").exists(),
        "{extra}: a database was created"
    );
    let state: Vec<_> = std::fs::read_dir(dir.path().join("state"))
        .unwrap()
        .collect();
    assert!(state.is_empty(), "{extra}: the collector wrote its state");
    refusal
}

// Verifies: API-rest-on-axum-with-tokens
/// A setting named twice is refused by its name, also when both lines say the same, before the
/// database or the collector opens.
#[test]
fn a_setting_named_twice_is_refused_by_name() {
    for extra in [
        "snmp_retries = 1\nsnmp_retries = 2\n",
        "listen = 127.0.0.1:0\n",
    ] {
        let said = refused_before_anything_opens(extra);
        let name = extra.split(' ').next().unwrap();
        assert!(
            said.contains(&format!("{name} is set twice")),
            "{extra}: {said}"
        );
    }
}

// Verifies: API-rest-on-axum-with-tokens
/// A zero the server cannot use is refused by the name of its setting and that it must not be
/// zero, before the database or the collector opens. A retention of zero would let the pruning
/// delete every change not in force.
#[test]
fn a_zero_the_server_cannot_use_is_refused_by_name() {
    for name in ["snmp_timeout_ms", "snmp_port", "retention_days"] {
        let said = refused_before_anything_opens(&format!("{name} = 0\n"));
        assert!(said.contains(&format!("{name} must not be zero")), "{said}");
    }
}

// Verifies: API-rest-on-axum-with-tokens
/// A retention whose seconds do not fit is refused by its name, and not cut down to the most
/// that fits.
#[test]
fn a_retention_too_long_to_count_is_refused_by_name() {
    let said = refused_before_anything_opens("retention_days = 18446744073709551615\n");
    assert!(said.contains("retention_days must lie from 1 to"), "{said}");
}

// Verifies: API-rest-on-axum-with-tokens
/// No repeat of a query is a setting the server takes: with `snmp_retries = 0` it starts.
#[test]
fn a_configuration_without_retries_starts() {
    let dir = TempDir::new().unwrap();
    prepare(&dir);
    let config = write_config(&dir, "127.0.0.1:0", "snmp_retries = 0\n");
    let _server = serve(&config);
}

const DAY_MS: i64 = 86_400_000;
const SWITCH: &str = "192.0.2.1";
const MAC_E: &str = "00:00:5e:00:53:01";

/// A clock that stands still.
struct Fixed(SystemTime);

impl Clock for Fixed {
    fn now(&self) -> SystemTime {
        self.0
    }
}

fn now_ms() -> i64 {
    let since = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH);
    i64::try_from(since.unwrap().as_millis()).unwrap()
}

fn at(ms: i64) -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_millis(u64::try_from(ms).unwrap())
}

/// What the switch answered in `run`, observed at `at_ms`: its system, its interfaces `ge1` to
/// `ge6`, and its forwarding table read to its end, which holds E at `ge<port>`, or no row
/// without a port.
fn forwarding(run: &str, at_ms: i64, port: Option<u32>) -> Batch {
    let mut observations = Vec::new();
    let mut add = |kind: (&str, u32), complete: bool, payload: Vec<u8>| {
        observations.push(Observation {
            id: format!("{run}/{}", observations.len()),
            source: Some(Source {
                collector: "c1".into(),
                adapter: "test".into(),
                run: run.into(),
            }),
            observed_at_ms: at_ms,
            scope: "lab".into(),
            subject: vec![Identifier::of(identifier::ADDRESS, SWITCH)],
            kind: Some(Kind::of(kind.0, kind.1)),
            complete,
            payload,
        });
    };
    add(kinds::SYSTEM, false, System::default().encode_to_vec());
    for index in 1..=6 {
        let interface = Interface {
            index,
            name: format!("ge{index}"),
            ..Interface::default()
        };
        add(kinds::INTERFACE, true, interface.encode_to_vec());
    }
    let entry = port.map_or_else(Forwarding::default, |port| Forwarding {
        mac: MAC_E.into(),
        interface_index: port,
        bridge_port: port,
        vlan: 0,
        status: forwarding_status::LEARNED.into(),
    });
    add(kinds::FORWARDING, true, entry.encode_to_vec());
    Batch { observations }
}

/// Stores into the database of `dir`, before the server starts, by a repository clock that
/// stands 31 days before `now`: E at `ge4` observed 100 days before, a move to `ge5` observed
/// `older` days before, a move to `ge6` observed `newer` days before, and then no row, which
/// leaves its latest location at `ge6`, stamped left 31 days before `now`.
fn seed(dir: &TempDir, now: i64, older: i64, newer: i64) {
    let config = Config::new(dir.path().join("scout.db"), dir.path().join("scout.key"));
    let parts = Parts {
        clock: Arc::new(Fixed(at(now - 31 * DAY_MS))),
        ..common::idle()
    };
    let app = App::open(&config, parts).unwrap();
    let lab = Scope::named(Name::new("lab").unwrap());
    app.core().define_scope(&lab).unwrap();
    for (run, days, port) in [
        ("r1", 100, Some(4)),
        ("r2", older, Some(5)),
        ("r3", newer, Some(6)),
        ("r4", newer, None),
    ] {
        let batch = forwarding(run, now - days * DAY_MS, port);
        app.core().submit(batch).unwrap();
    }
}

/// Seeds the database by [`seed`], starts the binary on a configuration with `extra`, runs the
/// scope `lab` of one simulated agent, and returns the time it seeded by, and the moves and the
/// latest locations of `lab` once the prune after the run deleted the move `older` days old. The
/// deadline only guards a prune that never deletes it.
fn after_a_run(extra: &str, older: i64, newer: i64) -> (i64, Vec<Value>, Vec<Value>) {
    let agent = Agent::start(
        "127.0.0.2:0".parse().unwrap(),
        FAKE_COMMUNITY,
        Device {
            name: "sw-retention".into(),
            engine_id: b"\x80\x00\x1f\x88\x04sim-retention".to_vec(),
            interfaces: vec![(1, "ge1".into())],
            neighbours: Vec::new(),
        }
        .objects(),
    )
    .unwrap();
    let dir = TempDir::new().unwrap();
    let admin = prepare(&dir);
    let now = now_ms();
    seed(&dir, now, older, newer);
    let port = agent.address().port();
    let config = write_config(
        &dir,
        "127.0.0.1:0",
        &format!("snmp_port = {port}\nsnmp_timeout_ms = 300\nsnmp_retries = 0\n{extra}"),
    );
    let (_server, address) = serve(&config);
    let (_, moves) = send(address, "GET", "/api/v1/moves?scope=lab", &admin, None);
    assert_eq!(moves["total"], 2, "the seeded moves: {moves}");

    let ranges = json!({ "ranges": ["127.0.0.2"] });
    let (status, body) = send(address, "PUT", "/api/v1/scopes/lab", &admin, Some(&ranges));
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
    let lab = json!({ "scope": "lab" });
    let (status, body) = send(address, "POST", "/api/v1/runs", &admin, Some(&lab));
    assert_eq!(status, 202, "{body}");
    let run = format!("/api/v1/runs/{}", body["id"].as_str().unwrap());
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        let (_, status) = send(address, "GET", &run, &admin, None);
        let (_, moves) = send(address, "GET", "/api/v1/moves?scope=lab", &admin, None);
        if status["state"] == "completed" && moves["total"] == 1 {
            let (_, locations) = send(address, "GET", "/api/v1/locations?scope=lab", &admin, None);
            let items = |list: &Value| list["items"].as_array().unwrap().clone();
            return (now, items(&moves), items(&locations));
        }
        assert!(Instant::now() < deadline, "{status} {moves}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

// Verifies: ARC-moves-kept-by-the-topology G-7 G-16
/// With `move_retention_days = 30`, the prune after a run deletes the move of 31 days and keeps
/// the one of 29 days; it keeps the latest location left 31 days, by the retention of the
/// observations of 90 days. A value of 0, or one over the largest `retention_days` may take, is
/// refused by its name and the bounds before anything opens; the largest is taken.
#[test]
fn move_retention_days_is_read_and_a_value_out_of_bounds_is_refused() {
    let (now, moves, locations) = after_a_run("move_retention_days = 30\n", 31, 29);
    assert_eq!(moves.len(), 1, "{moves:#?}");
    assert_eq!(moves[0]["at_ms"], now - 29 * DAY_MS, "{moves:#?}");
    assert_eq!(
        locations.len(),
        1,
        "the location left 31 days went: {locations:#?}"
    );
    assert_eq!(locations[0]["placed"], false, "{locations:#?}");
    assert_eq!(locations[0]["left_ms"], now - 31 * DAY_MS, "{locations:#?}");

    let largest = u64::MAX / 86_400;
    let bounds = format!("move_retention_days must lie from 1 to {largest}");
    for value in [0, largest + 1] {
        let said = refused_before_anything_opens(&format!("move_retention_days = {value}\n"));
        assert!(said.contains(&bounds), "{value}: {said}");
    }
    let text = format!(
        "database = x\nkey = y\nlisten = 127.0.0.1:0\nstate = z\nmove_retention_days = {largest}\n"
    );
    let config = ServeConfig::parse(&text).unwrap();
    assert_eq!(
        config.app.move_retention,
        Duration::from_secs(largest * 86_400)
    );
}

// Verifies: ARC-moves-kept-by-the-topology G-7 G-16
/// Without `move_retention_days`, beside `retention_days = 30`, the prune after a run deletes the
/// move of 91 days and keeps the one of 89 days: the move retention is 90 days.
#[test]
fn move_retention_days_defaults_to_90() {
    let (now, moves, _) = after_a_run("retention_days = 30\n", 91, 89);
    assert_eq!(moves.len(), 1, "{moves:#?}");
    assert_eq!(moves[0]["at_ms"], now - 89 * DAY_MS, "{moves:#?}");
}
