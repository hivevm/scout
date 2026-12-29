//! The REST API through HTTP requests, against the core wired by `app` on a SQLite file
//! (API-rest-on-axum-with-tokens). The client is a few lines of HTTP/1.1 over a TCP stream, so the
//! tests hold the bytes on the wire, and no crate but `adapter-rest` names an HTTP library.

mod common;

use std::io::{Read, Write};
use std::net::{IpAddr, SocketAddr, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use adapter_rest::{Listen, ListenError};
use app::{App, Config, Parts};
use collector::{Collector, Pace, Rates, Reader};
use core_app::{ObservationIntake, Role, ScanDispatch, ScopeDefinition};
use core_model::kinds::{self, identifier, port_id};
use core_model::schema::inventory::interface::v1::Interface;
use core_model::schema::inventory::system::v1::System;
use core_model::schema::topology::forwarding::v1::Forwarding;
use core_model::schema::topology::neighbor::v1::{Neighbor, Port};
use core_model::{Batch, Credential, Identifier, Kind, Observation, Source};
use prost::Message;
use serde_json::{Value, json};
use tempfile::TempDir;
use tokio::runtime::Runtime;

/// The API served on loopback by the application on a fresh SQLite file, with a first
/// administrator token made as the command makes it.
struct Api {
    app: App,
    address: SocketAddr,
    admin: String,
    dir: TempDir,
    /// Every response the API gave, its headers and its body, to search for secrets.
    seen: std::cell::RefCell<Vec<String>>,
    /// A run of the scope `probe`, started where a test first needs one.
    run: std::cell::RefCell<Option<String>>,
    _runtime: Runtime,
}

/// One response: its status, its headers, and its body as JSON, `null` where it has none.
struct Answer {
    status: u16,
    headers: String,
    body: Value,
}

impl Api {
    fn start() -> Self {
        Self::start_with(Arc::new(quiet()))
    }

    /// The API of an application whose runs dispatch to the collector, on the configuration of a
    /// new directory.
    fn start_with(collector: Arc<dyn ScanDispatch>) -> Self {
        let dir = TempDir::new().unwrap();
        let app = App::open(&config(&dir), Parts::new(collector)).unwrap();
        let admin = app
            .create_token("admin", Role::Administer)
            .unwrap()
            .expose()
            .to_owned();
        let listen = Listen {
            address: "127.0.0.1:0".parse().unwrap(),
            tls: None,
        };
        let server = app.server(&listen).unwrap();
        let address = server.local_addr().unwrap();
        let runtime = Runtime::new().unwrap();
        runtime.spawn(server.serve());
        Self {
            app,
            address,
            admin,
            dir,
            seen: std::cell::RefCell::default(),
            run: std::cell::RefCell::default(),
            _runtime: runtime,
        }
    }

    /// Sends one request, with the token as its bearer where one is given.
    fn send(&self, method: &str, path: &str, token: Option<&str>, body: Option<&Value>) -> Answer {
        let header = token.map(|token| format!("Bearer {token}"));
        self.send_with(method, path, header.as_deref(), body)
    }

    /// Sends one request, with `authorization` as its header `Authorization` where one is given.
    fn send_with(
        &self,
        method: &str,
        path: &str,
        authorization: Option<&str>,
        body: Option<&Value>,
    ) -> Answer {
        let mut request =
            format!("{method} {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n");
        if let Some(authorization) = authorization {
            request.push_str(&format!("Authorization: {authorization}\r\n"));
        }
        let body = body.map(Value::to_string).unwrap_or_default();
        request.push_str(&format!(
            "Content-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        ));
        let mut stream = TcpStream::connect(self.address).unwrap();
        // The server may answer and close before it reads a body it refuses.
        let _ = stream.write_all(request.as_bytes());
        let mut bytes = Vec::new();
        let _ = stream.read_to_end(&mut bytes);
        let response = String::from_utf8(bytes).unwrap();
        self.seen.borrow_mut().push(response.clone());
        let (head, body) = response.split_once("\r\n\r\n").unwrap();
        let status = head.split(' ').nth(1).unwrap().parse().unwrap();
        Answer {
            status,
            headers: head.to_owned(),
            body: if body.is_empty() {
                Value::Null
            } else {
                serde_json::from_str(body).unwrap_or_else(|_| Value::String(body.to_owned()))
            },
        }
    }

    fn get(&self, path: &str, token: &str) -> Answer {
        self.send("GET", path, Some(token), None)
    }

    /// Makes a token of the role through the API and returns its secret.
    fn token(&self, name: &str, role: &str) -> String {
        let made = self.send(
            "POST",
            "/api/v1/tokens",
            Some(&self.admin),
            Some(&json!({ "name": name, "role": role })),
        );
        assert_eq!(made.status, 201, "{}", made.body);
        made.body["secret"].as_str().unwrap().to_owned()
    }

    /// The identifier of a run of the scope `probe`, which it defines and starts once.
    fn run(&self) -> String {
        self.run
            .borrow_mut()
            .get_or_insert_with(|| {
                let probe = core_model::Scope {
                    ranges: vec![
                        core_model::AddressRange::new(
                            "192.0.2.1".parse().unwrap(),
                            "192.0.2.1".parse().unwrap(),
                        )
                        .unwrap(),
                    ],
                    ..core_model::Scope::named(core_model::Name::new("probe").unwrap())
                };
                self.app.core().define_scope(&probe).unwrap();
                self.app.services().runs.start("probe", None).unwrap().id
            })
            .clone()
    }

    fn submit(&self, batch: Batch) {
        self.app.core().submit(batch).unwrap();
    }

    /// Defines the scope of the name, with no ranges, through the core.
    fn define(&self, name: &str) {
        let scope = core_model::Scope::named(core_model::Name::new(name).unwrap());
        self.app.core().define_scope(&scope).unwrap();
    }
}

fn observation(
    id: &str,
    address: &str,
    kind: (&str, u32),
    complete: bool,
    payload: Vec<u8>,
) -> Observation {
    Observation {
        id: id.into(),
        source: Some(Source {
            collector: "c1".into(),
            adapter: "test".into(),
            run: "r1".into(),
        }),
        observed_at_ms: 1_766_400_000_000,
        scope: "lab".into(),
        subject: vec![Identifier::of(identifier::ADDRESS, address)],
        kind: Some(Kind::of(kind.0, kind.1)),
        complete,
        payload,
    }
}

/// A switch at `address` with the port `ge1`, which reports by LLDP the neighbour at `other`, at
/// its port `ge1`.
fn switch(address: &str, other: &str) -> Vec<Observation> {
    let named = |id: &str| Port {
        id: id.into(),
        id_type: port_id::INTERFACE_NAME.into(),
        ..Port::default()
    };
    let system = System {
        name: format!("sw-{address}"),
        object_id: "1.3.6.1.4.1.890.1.15".into(),
        // A made-up vendor name, as a source names it.
        vendor: "Acme".into(),
        ..System::default()
    };
    let interface = Interface {
        index: 1,
        name: "ge1".into(),
        ..Interface::default()
    };
    let neighbor = Neighbor {
        protocol: "lldp".into(),
        local_port: Some(named("ge1")),
        management_addresses: vec![other.into()],
        port: Some(named("ge1")),
        ..Neighbor::default()
    };
    vec![
        observation(
            &format!("{address}/system"),
            address,
            kinds::SYSTEM,
            false,
            system.encode_to_vec(),
        ),
        observation(
            &format!("{address}/ge1"),
            address,
            kinds::INTERFACE,
            true,
            interface.encode_to_vec(),
        ),
        observation(
            &format!("{address}/lldp"),
            address,
            kinds::NEIGHBOR,
            true,
            neighbor.encode_to_vec(),
        ),
    ]
}

const A: &str = "192.0.2.1";
const B: &str = "192.0.2.2";
const C: &str = "192.0.2.3";

/// Three switches: A and B neighbours of each other, and C, whose neighbour is no device.
fn three_switches(api: &Api) {
    let mut observations = switch(A, B);
    observations.extend(switch(B, A));
    observations.extend(switch(C, "198.51.100.1"));
    api.define("lab");
    api.submit(Batch { observations });
}

fn ids(answer: &Answer) -> Vec<String> {
    answer.body["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["id"].as_str().unwrap().to_owned())
        .collect()
}

// Verifies: API-rest-on-axum-with-tokens G-16
#[test]
fn a_reader_lists_devices_and_links_with_a_filter_and_a_page() {
    let api = Api::start();
    three_switches(&api);
    let reader = api.token("dashboard", "read");

    let all = api.get("/api/v1/devices", &reader);
    assert_eq!(all.status, 200, "{}", all.body);
    assert_eq!(all.body["total"], 3);
    let every = ids(&all);
    assert_eq!(every.len(), 3);

    let second = api.get("/api/v1/devices?offset=1&limit=1", &reader);
    assert_eq!(ids(&second), [every[1].clone()]);
    assert_eq!(second.body["total"], 3);
    let one = api.get(
        &format!("/api/v1/devices?scope=lab&id={}", every[2]),
        &reader,
    );
    assert_eq!(ids(&one), [every[2].clone()]);
    let device = &one.body["items"][0];
    assert_eq!(device["scope"], "lab");
    assert_eq!(device["vendor"], "Acme");
    assert_eq!(device["interfaces"][0]["name"], "ge1");
    assert!(!device["evidence"].as_array().unwrap().is_empty());
    assert_eq!(
        api.get("/api/v1/devices?scope=office", &reader).body["total"],
        0
    );

    let links = api.get("/api/v1/links", &reader);
    assert_eq!(links.status, 200, "{}", links.body);
    let items = links.body["items"].as_array().unwrap();
    let confirmed: Vec<_> = items.iter().filter(|l| l["state"] == "confirmed").collect();
    assert_eq!(confirmed.len(), 1, "{items:#?}");
    let link = confirmed[0];
    assert_eq!(link["scope"], "lab");
    assert_eq!(link["ends"][0]["port"]["name"], "ge1");
    assert_eq!(
        link["evidence"],
        json!([format!("{A}/lldp"), format!("{B}/lldp")]),
        "{link:#}"
    );
    assert_eq!(
        links.body["total"], 2,
        "the link of A and B, and C's to its placeholder"
    );
    let at_a = api.get(&format!("/api/v1/links?device={}", every[0]), &reader);
    assert_eq!(at_a.body["items"], json!([link]));
    let page = api.get("/api/v1/links?offset=1&limit=1", &reader);
    assert_eq!(page.body["items"], json!([items[1]]));
    assert_eq!(page.body["total"], 2);
    assert_eq!(api.get("/api/v1/links?limit=0", &reader).status, 400);
}

// Verifies: API-rest-on-axum-with-tokens
#[test]
fn a_filter_of_links_by_an_end_without_a_scope_matches_in_every_scope() {
    let api = Api::start();
    let reader = api.token("dashboard", "read");
    // A device identifier holds its scope; a placeholder's does not, so the same neighbour not
    // queried is the same placeholder in two scopes.
    let mut observations = switch(C, "198.51.100.1");
    let mut office = observations.clone();
    for observation in &mut office {
        observation.scope = "office".into();
        observation.id = format!("office/{}", observation.id);
    }
    observations.extend(office);
    api.define("lab");
    api.define("office");
    api.submit(Batch { observations });

    let in_lab = api.get("/api/v1/links?scope=lab", &reader);
    assert_eq!(in_lab.body["total"], 1, "{}", in_lab.body);
    let placeholder = in_lab.body["items"][0]["ends"][1]["placeholder"]
        .as_str()
        .unwrap()
        .to_owned();
    let everywhere = api.get(&format!("/api/v1/links?placeholder={placeholder}"), &reader);
    let scopes: Vec<_> = everywhere.body["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|link| link["scope"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(scopes, ["lab", "office"], "{}", everywhere.body);
    let only_lab = api.get(
        &format!("/api/v1/links?placeholder={placeholder}&scope=lab"),
        &reader,
    );
    assert_eq!(only_lab.body["total"], 1);
}

// Verifies: API-rest-on-axum-with-tokens
#[test]
fn a_filter_of_links_by_a_placeholder_reads_its_address_in_canonical_form() {
    // The filter reads a value of the kind address in canonical form, as the topology writes the
    // placeholder; a value of another kind and a value without `:` stay as written.
    let api = Api::start();
    let reader = api.token("dashboard", "read");
    let operator = api.token("operator", "operate");
    define_lab(&api, &operator);
    let mut observations = switch(C, "198.51.100.1");
    observations.extend(switch("192.0.2.4", "2001:db8::10"));
    // A neighbour named by its chassis ID alone.
    let mut by_chassis = switch("192.0.2.5", "198.51.100.2");
    let report = by_chassis.last_mut().unwrap();
    let mut neighbor = Neighbor::decode(report.payload.as_slice()).unwrap();
    neighbor.management_addresses.clear();
    neighbor.chassis_id = "::ffff:198.51.100.1".into();
    report.payload = neighbor.encode_to_vec();
    observations.extend(by_chassis);
    api.submit(Batch { observations });
    let set = set_link(
        &api,
        &operator,
        "lab",
        json!({ "device": "lab/x", "port": { "name": "ge1" } }),
        json!({ "placeholder": "patch-panel", "port": { "name": "1" } }),
    );
    assert_eq!(set.status, 201, "{}", set.body);

    let found = |placeholder: &str| {
        let answer = api.get(&format!("/api/v1/links?placeholder={placeholder}"), &reader);
        assert_eq!(answer.status, 200, "{placeholder}: {}", answer.body);
        answer.body["items"].clone()
    };
    for (written, canonical) in [
        ("address:::ffff:198.51.100.1", "address:198.51.100.1"),
        ("address:2001:db8::10%25eth0", "address:2001:db8::10"),
    ] {
        let links = found(canonical);
        assert_eq!(links.as_array().unwrap().len(), 1, "{canonical}: {links:#}");
        assert_eq!(found(written), links, "{written}");
    }
    let by_chassis = found("chassis-id:::ffff:198.51.100.1");
    assert_eq!(by_chassis.as_array().unwrap().len(), 1, "{by_chassis:#}");
    assert_eq!(found("chassis-id:198.51.100.1"), json!([]));
    let by_hand = found("patch-panel");
    assert_eq!(by_hand.as_array().unwrap().len(), 1, "{by_hand:#}");
}

// Verifies: API-rest-on-axum-with-tokens
#[test]
fn the_scheme_bearer_is_matched_in_any_case() {
    // RFC 9110 §11.1: the scheme of an Authorization header is case-insensitive.
    let api = Api::start();
    for scheme in ["Bearer", "bearer", "BEARER"] {
        let header = format!("{scheme} {}", api.admin);
        let answer = api.send_with("GET", "/api/v1/tokens", Some(&header), None);
        assert_eq!(answer.status, 200, "{scheme}: {}", answer.body);
    }
}

// Verifies: API-rest-on-axum-with-tokens
#[test]
fn the_last_unrevoked_administrator_token_is_neither_revoked_nor_deleted() {
    let api = Api::start();
    let revoke = |name: &str, token: &str| {
        let path = format!("/api/v1/tokens/{name}/revoke");
        api.send("POST", &path, Some(token), None)
    };
    let delete = |name: &str, token: &str| {
        let path = format!("/api/v1/tokens/{name}");
        api.send("DELETE", &path, Some(token), None)
    };
    for answer in [revoke("admin", &api.admin), delete("admin", &api.admin)] {
        assert_eq!(answer.status, 409, "{}", answer.body);
        let message = answer.body["error"].as_str().unwrap();
        assert!(message.contains("last"), "{message}");
    }
    assert_eq!(api.get("/api/v1/tokens", &api.admin).status, 200);

    let second = api.token("second", "administer");
    assert_eq!(revoke("admin", &second).status, 204);
    assert_eq!(revoke("second", &second).status, 409);
    assert_eq!(delete("second", &second).status, 409);
    // A revoked administrator token is no longer one of the unrevoked; it may go.
    assert_eq!(delete("admin", &second).status, 204);
    assert_eq!(api.get("/api/v1/tokens", &second).status, 200);
}

// Verifies: API-rest-on-axum-with-tokens
/// A token's name follows the rule of a name: the API and the command refuse to create a token
/// whose name breaks it, saying the rule, and a revocation or a deletion by such a name finds no
/// token (§10 for the command; the rule is the convention "A name with a rule is a type that keeps
/// it").
#[test]
fn a_token_s_name_that_breaks_the_rule_is_refused_or_found_nowhere() {
    let api = Api::start();
    let too_long = "t".repeat(65);
    for name in ["", "a/b", "a b", "\u{1}", "ä", too_long.as_str()] {
        let body = json!({ "name": name, "role": "read" });
        let answer = api.send("POST", "/api/v1/tokens", Some(&api.admin), Some(&body));
        assert_eq!(answer.status, 400, "{name:?}: {}", answer.body);
        let message = answer.body["error"].as_str().unwrap();
        assert!(message.starts_with("a token's name"), "{message}");
        assert!(message.contains("1 to 64 letters"), "{message}");
    }
    let paths = [
        ("a%2Fb", "a/b"),
        ("a%20b", "a b"),
        ("%01", "\u{1}"),
        ("%C3%A4", "ä"),
        (too_long.as_str(), too_long.as_str()),
    ];
    for (name, decoded) in paths {
        let unknown = format!("no token is named {decoded}");
        let revoke = format!("/api/v1/tokens/{name}/revoke");
        let answer = api.send("POST", &revoke, Some(&api.admin), None);
        assert_eq!(answer.status, 404, "{name}: {}", answer.body);
        assert_eq!(answer.body["error"], unknown, "{name}");
        let delete = format!("/api/v1/tokens/{name}");
        let answer = api.send("DELETE", &delete, Some(&api.admin), None);
        assert_eq!(answer.status, 404, "{name}: {}", answer.body);
        assert_eq!(answer.body["error"], unknown, "{name}");
    }
    let listed = api.get("/api/v1/tokens", &api.admin).body;
    assert_eq!(listed["items"].as_array().unwrap().len(), 1, "{listed}");

    let refused = std::process::Command::new(env!("CARGO_BIN_EXE_scout"))
        .args(["token", "create", "read", "a/b", "--database"])
        .arg(api.dir.path().join("other.db"))
        .output()
        .unwrap();
    assert!(!refused.status.success());
    assert!(refused.stdout.is_empty());
    let message = String::from_utf8(refused.stderr).unwrap();
    assert!(
        message.contains("a token's name must be 1 to 64 letters"),
        "{message}"
    );
}

/// The status of one request sent with the token as its bearer, from any thread.
fn status_of(address: SocketAddr, method: &str, path: &str, token: &str) -> u16 {
    let request = format!(
        "{method} {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\
         Authorization: Bearer {token}\r\nContent-Length: 0\r\n\r\n"
    );
    let mut stream = TcpStream::connect(address).unwrap();
    stream.write_all(request.as_bytes()).unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();
    response.split(' ').nth(1).unwrap().parse().unwrap()
}

// Verifies: API-rest-on-axum-with-tokens
#[test]
fn two_administrators_who_revoke_each_other_at_once_leave_one_of_them() {
    // Each round is fresh. Without the store's one transaction, both requests passed in about
    // half the rounds; with it, no round can, so the test does not fail at random.
    for round in 0..40 {
        let api = Api::start();
        let second = api.token("second", "administer");
        let barrier = std::sync::Barrier::new(2);
        let (first, other) = std::thread::scope(|scope| {
            let send = |name: &'static str, token: &str| {
                let barrier = &barrier;
                let address = api.address;
                let token = token.to_owned();
                scope.spawn(move || {
                    barrier.wait();
                    status_of(
                        address,
                        "POST",
                        &format!("/api/v1/tokens/{name}/revoke"),
                        &token,
                    )
                })
            };
            let first = send("second", &api.admin);
            let other = send("admin", &second);
            (first.join().unwrap(), other.join().unwrap())
        });
        // The later request finds its own token revoked (401) or the other's the last (409).
        let mut statuses = [first, other];
        statuses.sort_unstable();
        assert!(
            statuses == [204, 401] || statuses == [204, 409],
            "round {round}: {statuses:?}"
        );
        let left = [&api.admin, &second]
            .into_iter()
            .filter(|token| api.get("/api/v1/tokens", token).status == 200)
            .count();
        assert_eq!(left, 1, "round {round}");
    }
}

/// Sends a request of every route with `token`, or without a token, and asserts 401 for each.
fn refused_on_every_route(api: &Api, token: Option<&str>, what: &str) {
    for (_, method, path, body) in actions(api) {
        let answer = api.send(method, &path, token, body.as_ref());
        assert_eq!(
            answer.status, 401,
            "{what}: {method} {path}: {}",
            answer.body
        );
        assert!(
            answer.headers.contains("www-authenticate: Bearer"),
            "{what}: {method} {path}: {}",
            answer.headers
        );
    }
}

// Verifies: API-rest-on-axum-with-tokens Q-7
#[test]
fn a_request_without_a_valid_token_is_refused_with_401() {
    let api = Api::start();
    let reader = api.token("dashboard", "read");
    assert_eq!(api.get("/api/v1/devices", &reader).status, 200);

    refused_on_every_route(&api, None, "no token");
    let unknown = format!("scout_{}", "A".repeat(43));
    refused_on_every_route(&api, Some(&unknown), "an unknown token");
    // Another scheme, also with a valid secret, and the scheme Bearer without a secret. A blank
    // after the scheme is no other request: a header's value ends before its trailing blanks.
    let basic = format!("Basic {}", api.admin);
    for (what, header) in [
        ("Basic with the secret", basic.as_str()),
        ("Basic", "Basic YWRtaW46YWRtaW4="),
        ("no secret", "Bearer"),
    ] {
        let answer = api.send_with("GET", "/api/v1/scopes", Some(header), None);
        assert_eq!(answer.status, 401, "{what}");
    }

    let revoked = api.send(
        "POST",
        "/api/v1/tokens/dashboard/revoke",
        Some(&api.admin),
        None,
    );
    assert_eq!(revoked.status, 204);
    refused_on_every_route(&api, Some(&reader), "a revoked token");
    let listed = api.get("/api/v1/tokens", &api.admin);
    assert_eq!(
        listed.body["items"],
        json!([
            { "name": "admin", "role": "administer", "revoked": false },
            { "name": "dashboard", "role": "read", "revoked": true },
        ])
    );
    let deleted = api.send("DELETE", "/api/v1/tokens/dashboard", Some(&api.admin), None);
    assert_eq!(deleted.status, 204);
    assert_eq!(api.get("/api/v1/devices", &reader).status, 401);
    assert_eq!(
        api.get("/api/v1/tokens", &api.admin).body["items"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}

// Verifies: API-rest-on-axum-with-tokens Q-7
#[test]
fn the_token_is_checked_before_the_path_the_method_and_the_body() {
    let api = Api::start();
    let large = json!({ "name": "x".repeat(70 * 1024), "role": "read" });
    let without = api.send("POST", "/api/v1/tokens", None, Some(&large));
    assert_eq!(without.status, 401, "{}", without.body);
    let with = api.send("POST", "/api/v1/tokens", Some(&api.admin), Some(&large));
    assert_eq!(with.status, 413, "{}", with.body);
    let small = json!({ "name": "x".repeat(60 * 1024), "role": "read" });
    let under = api.send("POST", "/api/v1/tokens", Some(&api.admin), Some(&small));
    assert_eq!(
        under.status, 400,
        "a body under the limit is read: {}",
        under.body
    );

    for (method, path) in [
        ("GET", "/api/v1/nowhere"),
        ("GET", "/"),
        ("PATCH", "/api/v1/devices"),
        ("DELETE", "/api/v1/scopes"),
        ("DELETE", "/api/v1/tokens/%FF"),
    ] {
        let answer = api.send(method, path, None, None);
        assert_eq!(answer.status, 401, "{method} {path}: {}", answer.body);
        assert_eq!(
            answer.body["error"], "a valid bearer token is required",
            "{method} {path}"
        );
    }
    assert_eq!(api.get("/api/v1/nowhere", &api.admin).status, 404);
    assert_eq!(
        api.send("PATCH", "/api/v1/devices", Some(&api.admin), None)
            .status,
        405
    );
}

/// A request of each route of the API, with the least role that may take it, as the adapter's
/// table of routes names them. The role must be the one clause 7 gives the route.
fn actions(api: &Api) -> Vec<(Role, &'static str, String, Option<Value>)> {
    adapter_rest::routes()
        .into_iter()
        .map(|(role, method, route)| {
            let (clause_7, path, body) = request_of(method, route);
            let path = if path.contains("{run}") {
                path.replace("{run}", &api.run())
            } else {
                path
            };
            assert_eq!(role, clause_7, "{method} {route}");
            (role, method, path, body)
        })
        .collect()
}

/// A request of the route `method route`: the least role clause 7 gives it, its path, and its
/// body.
fn request_of(method: &str, route: &str) -> (Role, String, Option<Value>) {
    let scope = json!({ "ranges": ["192.0.2.0/24"] });
    let correction = json!({
        "scope": "lab",
        "action": "split",
        "first": { "identifiers": [{ "kind": "address", "value": A }] },
        "second": { "identifiers": [{ "kind": "address", "value": B }] },
    });
    let link = json!({
        "scope": "lab",
        "ends": [
            { "device": "lab/x", "port": { "interface": 1 } },
            { "placeholder": "address:192.0.2.9", "port": { "name": "ge1" } },
        ],
    });
    let made = json!({ "name": "made", "role": "read" });
    let credential = json!({ "name": "made", "scope": "lab", "community": FAKE_COMMUNITY });
    let (role, path, body) = match (method, route) {
        ("GET", "/api/v1/devices" | "/api/v1/links" | "/api/v1/scopes") => {
            (Role::Read, route, None)
        }
        // ARC-moves-kept-by-the-topology §9 adds these to clause 7.
        ("GET", "/api/v1/locations" | "/api/v1/moves") => (Role::Read, route, None),
        ("PUT", "/api/v1/scopes/{name}") => (Role::Operate, "/api/v1/scopes/lab", Some(scope)),
        ("POST", "/api/v1/corrections") => (Role::Operate, route, Some(correction)),
        ("POST", "/api/v1/links") => (Role::Operate, route, Some(link)),
        ("POST", "/api/v1/runs") => (Role::Operate, route, Some(json!({ "scope": "lab" }))),
        ("GET", "/api/v1/runs/{id}") => (Role::Read, "/api/v1/runs/{run}", None),
        ("GET", "/api/v1/credentials") => (Role::Operate, route, None),
        ("POST", "/api/v1/credentials") => (Role::Administer, route, Some(credential.clone())),
        ("PUT", "/api/v1/credentials/{name}") => (
            Role::Administer,
            "/api/v1/credentials/made",
            Some(credential),
        ),
        ("DELETE", "/api/v1/credentials/{name}") => {
            (Role::Administer, "/api/v1/credentials/made", None)
        }
        ("GET", "/api/v1/tokens") => (Role::Administer, route, None),
        ("POST", "/api/v1/tokens") => (Role::Administer, route, Some(made)),
        ("POST", "/api/v1/tokens/{name}/revoke") => {
            (Role::Administer, "/api/v1/tokens/made/revoke", None)
        }
        ("DELETE", "/api/v1/tokens/{name}") => (Role::Administer, "/api/v1/tokens/made", None),
        _ => panic!("{method} {route}: a route this test has no request of; add one"),
    };
    (role, path.to_owned(), body)
}

// Verifies: API-rest-on-axum-with-tokens Q-7
#[test]
fn each_role_is_refused_with_403_above_it_and_passes_its_own() {
    let api = Api::start();
    let tokens = [
        (Role::Read, api.token("reader", "read")),
        (Role::Operate, api.token("operator", "operate")),
        (Role::Administer, api.admin.clone()),
    ];
    for (role, token) in &tokens {
        for (needed, method, path, body) in actions(&api) {
            let answer = api.send(method, &path, Some(token), body.as_ref());
            if *role < needed {
                assert_eq!(
                    answer.status, 403,
                    "{role} {method} {path}: {}",
                    answer.body
                );
            } else {
                assert!(
                    (200..300).contains(&answer.status),
                    "{role} {method} {path}: {} {}",
                    answer.status,
                    answer.body
                );
            }
        }
    }
}

// Verifies: API-rest-on-axum-with-tokens
#[test]
fn a_scope_is_defined_listed_and_refused_over_the_limit() {
    let api = Api::start();
    let operator = api.token("operator", "operate");
    let scope = json!({
        "ranges": ["10.0.0.0/17", "2001:db8::/113"],
        "exclusions": ["10.0.0.1"],
        "hop_limit": 2,
    });
    let defined = api.send(
        "PUT",
        "/api/v1/scopes/campus",
        Some(&operator),
        Some(&scope),
    );
    assert_eq!(defined.status, 200, "{}", defined.body);
    let listed = api.get("/api/v1/scopes", &operator);
    assert_eq!(
        listed.body["items"],
        json!([{
            "name": "campus",
            "ranges": ["10.0.0.0-10.0.127.255", "2001:db8::-2001:db8::7fff"],
            "exclusions": ["10.0.0.1"],
            "hop_limit": 2,
        }])
    );

    let wide = json!({ "ranges": ["10.0.0.0/15"] });
    let refused = api.send("PUT", "/api/v1/scopes/wide", Some(&operator), Some(&wide));
    assert_eq!(refused.status, 422, "{}", refused.body);
    let message = refused.body["error"].as_str().unwrap();
    assert!(
        message.contains("131072") && message.contains("65536"),
        "{message}"
    );
    let v6 = json!({ "ranges": ["2001:db8::/111"] });
    assert_eq!(
        api.send("PUT", "/api/v1/scopes/v6", Some(&operator), Some(&v6))
            .status,
        422
    );
    let two = json!({ "ranges": ["10.0.0.0/16", "10.1.0.0/31"] });
    assert_eq!(
        api.send("PUT", "/api/v1/scopes/two", Some(&operator), Some(&two))
            .status,
        422
    );
    assert_eq!(
        api.get("/api/v1/scopes", &operator).body["items"]
            .as_array()
            .unwrap()
            .len(),
        1
    );

    let bad = json!({ "ranges": ["10.0.0.0/33"] });
    assert_eq!(
        api.send("PUT", "/api/v1/scopes/bad", Some(&operator), Some(&bad))
            .status,
        400
    );
}

// Verifies: API-rest-on-axum-with-tokens
#[test]
fn a_scope_written_in_ipv4_mapped_form_is_listed_by_its_ipv4_addresses() {
    let api = Api::start();
    let operator = api.token("operator", "operate");
    let scope = json!({ "ranges": ["::ffff:192.0.2.0/120"] });
    let defined = api.send("PUT", "/api/v1/scopes/lab", Some(&operator), Some(&scope));
    assert_eq!(defined.status, 200, "{}", defined.body);
    let listed = api.get("/api/v1/scopes", &operator);
    assert_eq!(
        listed.body["items"][0]["ranges"],
        json!(["192.0.2.0-192.0.2.255"]),
        "{}",
        listed.body
    );
}

// Verifies: API-rest-on-axum-with-tokens
#[test]
fn a_range_that_touches_the_ipv4_mapped_block_is_refused_with_400_naming_the_block() {
    let api = Api::start();
    let operator = api.token("operator", "operate");
    for (field, text) in [
        ("exclusions", "::/80"),
        ("ranges", "::fffe:ffff:ffff-::ffff:0.0.0.5"),
        ("exclusions", "::8000:0:0/81"),
    ] {
        let mut scope = json!({ "ranges": ["192.0.2.0/24"] });
        scope[field] = json!([text]);
        let refused = api.send("PUT", "/api/v1/scopes/lab", Some(&operator), Some(&scope));
        assert_eq!(refused.status, 400, "{text}: {}", refused.body);
        let message = refused.body["error"].as_str().unwrap();
        assert!(message.contains(text), "{message}");
        assert!(message.contains("IPv4-mapped"), "{message}");
    }
    let listed = api.get("/api/v1/scopes", &operator);
    assert_eq!(listed.body["items"], json!([]), "{}", listed.body);

    let mixed = json!({ "ranges": ["10.0.0.1-::1"] });
    let refused = api.send("PUT", "/api/v1/scopes/lab", Some(&operator), Some(&mixed));
    assert_eq!(refused.status, 400, "{}", refused.body);
    let message = refused.body["error"].as_str().unwrap();
    assert!(!message.contains("IPv4-mapped"), "{message}");
}

// Verifies: API-rest-on-axum-with-tokens
#[test]
fn a_range_across_the_ipv4_mapped_block_counts_none_of_its_addresses() {
    let api = Api::start();
    let operator = api.token("operator", "operate");
    let scope = json!({ "ranges": ["::fffe:ffff:ffff-::1:0:0:1"] });
    let defined = api.send("PUT", "/api/v1/scopes/lab", Some(&operator), Some(&scope));
    assert_eq!(defined.status, 200, "{}", defined.body);
}

// Verifies: API-rest-on-axum-with-tokens
#[test]
fn the_exclusion_of_all_ipv6_is_listed_as_the_whole_space() {
    let api = Api::start();
    let operator = api.token("operator", "operate");
    let scope = json!({ "ranges": ["192.0.2.0/24"], "exclusions": ["::/0"] });
    let defined = api.send("PUT", "/api/v1/scopes/lab", Some(&operator), Some(&scope));
    assert_eq!(defined.status, 200, "{}", defined.body);
    let listed = api.get("/api/v1/scopes", &operator);
    assert_eq!(
        listed.body["items"][0]["exclusions"],
        json!(["::-ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff"]),
        "{}",
        listed.body
    );
}

// Verifies: API-rest-on-axum-with-tokens
#[test]
fn the_ipv4_mapped_block_as_an_exclusion_keeps_every_ipv4_address_out() {
    let api = Api::start();
    let operator = api.token("operator", "operate");
    let scope = json!({ "ranges": ["192.0.2.0/24"], "exclusions": ["::ffff:0:0/96"] });
    let defined = api.send("PUT", "/api/v1/scopes/lab", Some(&operator), Some(&scope));
    assert_eq!(defined.status, 200, "{}", defined.body);
    let listed = api.get("/api/v1/scopes", &operator);
    assert_eq!(
        listed.body["items"][0]["exclusions"],
        json!(["0.0.0.0-255.255.255.255"]),
        "{}",
        listed.body
    );
}

// Verifies: API-rest-on-axum-with-tokens
#[test]
fn a_hop_limit_over_its_bound_is_refused_with_400_naming_it_and_the_bound() {
    let api = Api::start();
    let operator = api.token("operator", "operate");
    let over = json!({ "ranges": ["192.0.2.0/24"], "hop_limit": 17 });
    let refused = api.send("PUT", "/api/v1/scopes/far", Some(&operator), Some(&over));
    assert_eq!(refused.status, 400, "{}", refused.body);
    let message = refused.body["error"].as_str().unwrap();
    assert!(
        message.contains("the hop limit 17 lies over the bound of 16"),
        "{message}"
    );

    let at = json!({ "ranges": ["192.0.2.0/24"], "hop_limit": 16 });
    let defined = api.send("PUT", "/api/v1/scopes/near", Some(&operator), Some(&at));
    assert_eq!(defined.status, 200, "{}", defined.body);
    let items = api.get("/api/v1/scopes", &operator).body["items"].clone();
    assert_eq!(items.as_array().unwrap().len(), 1, "{items}");
    assert_eq!(items[0]["name"], "near");
    assert_eq!(items[0]["hop_limit"], 16);
}

// Verifies: API-rest-on-axum-with-tokens
#[test]
fn a_scope_s_name_follows_the_rule_of_a_token_s_name() {
    // A device identifier holds its scope before a '/', so a scope named a/b would make
    // identifiers that read two ways.
    let api = Api::start();
    let scope = json!({ "ranges": ["192.0.2.0/24"] });
    let longest = "s".repeat(64);
    for name in ["lab", "lab-2.east_1", longest.as_str()] {
        let path = format!("/api/v1/scopes/{name}");
        let answer = api.send("PUT", &path, Some(&api.admin), Some(&scope));
        assert_eq!(answer.status, 200, "{name}: {}", answer.body);
    }
    let too_long = "s".repeat(65);
    for name in ["a%2Fb", "a%20b", "%01", "%C3%A4", too_long.as_str()] {
        let path = format!("/api/v1/scopes/{name}");
        let answer = api.send("PUT", &path, Some(&api.admin), Some(&scope));
        assert_eq!(answer.status, 400, "{name}: {}", answer.body);
        let message = answer.body["error"].as_str().unwrap();
        assert!(message.contains("1 to 64 letters"), "{message}");
    }
    // A correction names a scope too, and is held to the same rule.
    let correction = json!({ "scope": "a/b", "action": "merge",
        "first": { "devices": ["a/b/1"] }, "second": { "devices": ["a/b/2"] } });
    let answer = api.send(
        "POST",
        "/api/v1/corrections",
        Some(&api.admin),
        Some(&correction),
    );
    assert_eq!(answer.status, 400, "{}", answer.body);
    let message = answer.body["error"].as_str().unwrap();
    assert!(message.contains("1 to 64 letters"), "{message}");
    assert_eq!(
        api.get("/api/v1/scopes", &api.admin).body["items"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
}

fn device_count(api: &Api, token: &str) -> u64 {
    api.get("/api/v1/devices?scope=lab", token).body["total"]
        .as_u64()
        .unwrap()
}

fn correct(api: &Api, token: &str, action: &str, first: &str, second: &str) {
    let body = json!({
        "scope": "lab",
        "action": action,
        "first": { "devices": [first] },
        "second": { "devices": [second] },
    });
    let answer = api.send("POST", "/api/v1/corrections", Some(token), Some(&body));
    assert_eq!(answer.status, 201, "{}", answer.body);
    assert_eq!(answer.body["stored"], true);
}

// Verifies: API-rest-on-axum-with-tokens G-13 G-5
#[test]
fn a_merge_and_then_a_split_of_the_same_sides_leave_two_devices_in_either_order() {
    for split_reversed in [false, true] {
        let api = Api::start();
        let operator = api.token("operator", "operate");
        let scope = json!({ "ranges": ["198.51.100.0/24"] });
        let defined = api.send("PUT", "/api/v1/scopes/lab", Some(&operator), Some(&scope));
        assert_eq!(defined.status, 200, "{}", defined.body);
        let mut observations = switch(A, "198.51.100.1");
        observations.extend(switch(B, "198.51.100.2"));
        api.submit(Batch { observations });
        let every = ids(&api.get("/api/v1/devices", &operator));
        assert_eq!(every.len(), 2);
        let (a, b) = (every[0].as_str(), every[1].as_str());

        correct(&api, &operator, "merge", a, b);
        assert_eq!(device_count(&api, &operator), 1);
        let merged = &api.get("/api/v1/devices", &operator).body["items"][0];
        assert_eq!(merged["merges"][0]["by_hand"], true, "{merged:#}");

        if split_reversed {
            correct(&api, &operator, "split", b, a);
        } else {
            correct(&api, &operator, "split", a, b);
        }
        assert_eq!(
            device_count(&api, &operator),
            2,
            "split reversed: {split_reversed}"
        );
    }
}

// Verifies: API-subject-data-ends-after-absence G-13 G-5
/// A correction replaces the earlier correction of its sides, so a merge set again after its split
/// is stored and merges again, though a correction of the same payload was stored before.
#[test]
fn a_merge_set_again_after_its_split_merges_again() {
    let api = Api::start();
    let operator = api.token("operator", "operate");
    let scope = json!({ "ranges": ["198.51.100.0/24"] });
    let defined = api.send("PUT", "/api/v1/scopes/lab", Some(&operator), Some(&scope));
    assert_eq!(defined.status, 200, "{}", defined.body);
    let mut observations = switch(A, "198.51.100.1");
    observations.extend(switch(B, "198.51.100.2"));
    api.submit(Batch { observations });
    let every = ids(&api.get("/api/v1/devices", &operator));
    let (a, b) = (every[0].as_str(), every[1].as_str());

    correct(&api, &operator, "merge", a, b);
    correct(&api, &operator, "split", a, b);
    assert_eq!(device_count(&api, &operator), 2);
    correct(&api, &operator, "merge", a, b);
    assert_eq!(device_count(&api, &operator), 1);
}

// Verifies: API-rest-on-axum-with-tokens
#[test]
fn a_correction_naming_a_scope_not_defined_is_refused_with_422() {
    let api = Api::start();
    let operator = api.token("operator", "operate");
    let correction = |scope: &str| {
        json!({ "scope": scope, "action": "merge",
            "first": { "devices": [format!("{scope}/1")] },
            "second": { "devices": [format!("{scope}/2")] } })
    };
    let refused = api.send(
        "POST",
        "/api/v1/corrections",
        Some(&operator),
        Some(&correction("nowhere")),
    );
    assert_eq!(refused.status, 422, "{}", refused.body);
    let message = refused.body["error"].as_str().unwrap();
    assert!(message.contains("nowhere"), "{message}");

    let scope = json!({ "ranges": ["192.0.2.0/24"] });
    let defined = api.send("PUT", "/api/v1/scopes/lab", Some(&operator), Some(&scope));
    assert_eq!(defined.status, 200, "{}", defined.body);
    let taken = api.send(
        "POST",
        "/api/v1/corrections",
        Some(&operator),
        Some(&correction("lab")),
    );
    assert_eq!(taken.status, 201, "{}", taken.body);
}

// Verifies: API-rest-on-axum-with-tokens Q-1
#[test]
fn a_token_s_secret_is_shown_once_and_stored_only_as_its_hash() {
    let api = Api::start();
    let made = api.send(
        "POST",
        "/api/v1/tokens",
        Some(&api.admin),
        Some(&json!({ "name": "operator", "role": "operate" })),
    );
    assert_eq!(made.status, 201);
    assert_eq!(made.body["role"], "operate");
    let secret = made.body["secret"].as_str().unwrap().to_owned();
    assert!(secret.starts_with("scout_"), "{secret}");
    assert_eq!(secret.len(), 49);
    assert!(
        secret[6..]
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'),
        "{secret}"
    );
    assert_eq!(api.get("/api/v1/scopes", &secret).status, 200);
    let again = api.send(
        "POST",
        "/api/v1/tokens",
        Some(&api.admin),
        Some(&json!({ "name": "operator", "role": "read" })),
    );
    assert_eq!(again.status, 409);

    let database = std::fs::read(api.dir.path().join("scout.db")).unwrap();
    let hash = adapter_rest::hash(&secret).0;
    let holds = |needle: &[u8]| database.windows(needle.len()).any(|w| w == needle);
    assert!(holds(&hash), "the database holds the hash");
    for held in [&secret, &api.admin] {
        // No twelve characters of a secret's bits, 72 bits, stand anywhere in the file.
        for window in held.as_bytes()[6..].windows(12) {
            assert!(!holds(window), "the database holds a part of a secret");
        }
    }
}

// Verifies: API-rest-on-axum-with-tokens Q-1
#[test]
fn no_response_after_the_creation_holds_a_secret() {
    let api = Api::start();
    three_switches(&api);
    let operator = api.token("operator", "operate");
    api.seen.borrow_mut().clear();
    for token in [operator.as_str(), api.admin.as_str()] {
        for (_, method, path, body) in actions(&api) {
            api.send(method, &path, Some(token), body.as_ref());
        }
        api.get("/api/v1/tokens", token);
        api.get("/api/v1/nowhere", token);
        api.send(
            "PUT",
            "/api/v1/scopes/x",
            Some(token),
            Some(&json!("not an object")),
        );
    }
    api.send(
        "GET",
        "/api/v1/devices",
        Some(&format!("{operator}x")),
        None,
    );
    let seen = api.seen.borrow();
    assert!(seen.len() > 20);
    for response in seen.iter() {
        for secret in [&operator, &api.admin] {
            assert!(!response.contains(secret.as_str()), "{response}");
            assert!(!response.contains(&secret[6..]), "{response}");
        }
    }
}

// Verifies: API-rest-on-axum-with-tokens
#[test]
fn an_address_other_than_loopback_without_a_certificate_is_refused() {
    let dir = TempDir::new().unwrap();
    let app = App::open(&config(&dir), common::idle()).unwrap();
    for address in ["0.0.0.0:0", "192.0.2.1:8443", "[::]:0"] {
        let listen = Listen {
            address: address.parse().unwrap(),
            tls: None,
        };
        let refused = app.server(&listen);
        assert!(
            matches!(refused, Err(ListenError::NotLoopback(_))),
            "{address}: {:?}",
            refused.err()
        );
        let message = refused.err().unwrap().to_string();
        assert!(message.contains("clear text"), "{message}");
    }
    let loopback = Listen {
        address: "[::1]:0".parse().unwrap(),
        tls: None,
    };
    assert!(app.server(&loopback).is_ok());
}

// Verifies: API-rest-on-axum-with-tokens
#[test]
fn the_command_creates_a_token_that_the_api_accepts() {
    let dir = TempDir::new().unwrap();
    let database = dir.path().join("scout.db");
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_scout"))
        .args(["token", "create", "administer", "first"])
        .arg("--database")
        .arg(&database)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    let stdout = String::from_utf8(output.stdout).unwrap();
    let secret = stdout.strip_suffix('\n').unwrap();
    assert_eq!(stdout.lines().count(), 1);
    assert!(
        secret.starts_with("scout_") && secret.len() == 49,
        "{secret}"
    );

    let app = App::open(&config(&dir), common::idle()).unwrap();
    let listen = Listen {
        address: "127.0.0.1:0".parse().unwrap(),
        tls: None,
    };
    let server = app.server(&listen).unwrap();
    let address = server.local_addr().unwrap();
    let runtime = Runtime::new().unwrap();
    runtime.spawn(server.serve());
    let api = Api {
        app,
        address,
        admin: secret.to_owned(),
        dir,
        seen: std::cell::RefCell::default(),
        run: std::cell::RefCell::default(),
        _runtime: runtime,
    };
    assert_eq!(api.get("/api/v1/tokens", secret).status, 200);

    let wrong = std::process::Command::new(env!("CARGO_BIN_EXE_scout"))
        .args(["token", "create", "root", "x", "--database"])
        .arg(api.dir.path().join("other.db"))
        .output()
        .unwrap();
    assert!(!wrong.status.success());
    assert!(wrong.stdout.is_empty());
    // A mistyped path makes a new database; the usage line says so.
    let usage = String::from_utf8(wrong.stderr).unwrap();
    assert!(
        usage.contains("creates the database where none exists"),
        "{usage}"
    );
}

/// Sets the link between the two ends by hand in the scope `lab`, with the token.
fn set_link(api: &Api, token: &str, scope: &str, first: Value, second: Value) -> Answer {
    let body = json!({ "scope": scope, "ends": [first, second] });
    api.send("POST", "/api/v1/links", Some(token), Some(&body))
}

fn define_lab(api: &Api, token: &str) {
    let scope = json!({ "ranges": ["192.0.2.0/24"] });
    let defined = api.send("PUT", "/api/v1/scopes/lab", Some(token), Some(&scope));
    assert_eq!(defined.status, 200, "{}", defined.body);
}

// Verifies: ARC-hand-set-links-are-corrections G-13 G-16 Q-3
#[test]
fn an_operator_sets_a_link_by_hand_which_is_listed_by_hand_and_wins_at_its_ports() {
    let api = Api::start();
    three_switches(&api);
    let operator = api.token("operator", "operate");
    define_lab(&api, &operator);
    let devices = api.get("/api/v1/devices", &operator);
    let at = |address: &str| {
        devices.body["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|d| d["addresses"].as_array().unwrap().contains(&json!(address)))
            .unwrap()["id"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let (a, c) = (at(A), at(C));

    let set = set_link(
        &api,
        &operator,
        "lab",
        json!({ "device": c, "port": { "name": "ge1" } }),
        json!({ "device": a, "port": { "interface": 1 } }),
    );
    assert_eq!(set.status, 201, "{}", set.body);
    assert_eq!(set.body["stored"], true);
    let correction = set.body["observation"].as_str().unwrap().to_owned();

    // A's link to B and C's to its placeholder stand at the ports set by hand.
    let links = api.get("/api/v1/links?scope=lab", &operator);
    assert_eq!(links.status, 200, "{}", links.body);
    let items = links.body["items"].as_array().unwrap();
    assert_eq!(items.len(), 1, "{items:#?}");
    let link = &items[0];
    assert_eq!(link["state"], "by-hand", "{link:#}");
    assert_eq!(link["evidence"], json!([correction]));
    let ends: Vec<_> = link["ends"]
        .as_array()
        .unwrap()
        .iter()
        .map(|end| {
            (
                end["device"].as_str().unwrap().to_owned(),
                end["port"].clone(),
            )
        })
        .collect();
    assert_eq!(
        ends,
        [
            (a.clone(), json!({ "interface": 1, "name": "ge1" })),
            (c.clone(), json!({ "interface": 1, "name": "ge1" })),
        ]
    );
}

// Verifies: ARC-hand-set-links-are-corrections G-16 Q-7
#[test]
fn a_reader_who_sets_a_link_by_hand_is_refused_with_403() {
    let api = Api::start();
    define_lab(&api, &api.admin);
    let reader = api.token("dashboard", "read");
    let refused = set_link(
        &api,
        &reader,
        "lab",
        json!({ "device": "lab/a", "port": { "interface": 1 } }),
        json!({ "device": "lab/b", "port": { "interface": 1 } }),
    );
    assert_eq!(refused.status, 403, "{}", refused.body);
    assert_eq!(
        api.get("/api/v1/links", &reader).body["total"],
        0,
        "nothing was written"
    );
}

// Verifies: ARC-hand-set-links-are-corrections
#[test]
fn a_link_by_hand_in_a_scope_not_defined_or_between_equal_ends_is_refused_with_422() {
    let api = Api::start();
    let operator = api.token("operator", "operate");
    let one = || json!({ "device": "lab/a", "port": { "interface": 1, "name": "ge1" } });
    let other = || json!({ "device": "lab/b", "port": { "interface": 1 } });
    let nowhere = set_link(&api, &operator, "nowhere", one(), other());
    assert_eq!(nowhere.status, 422, "{}", nowhere.body);
    assert!(
        nowhere.body["error"].as_str().unwrap().contains("nowhere"),
        "{}",
        nowhere.body
    );

    define_lab(&api, &operator);
    let same = set_link(
        &api,
        &operator,
        "lab",
        one(),
        json!({ "device": "lab/a", "port": { "interface": 1 } }),
    );
    assert_eq!(same.status, 422, "{}", same.body);
    for bad in [
        json!({ "port": { "interface": 1 } }),
        json!({ "device": "lab/a", "placeholder": "address:192.0.2.9", "port": { "name": "x" } }),
        json!({ "device": "lab/a" }),
        json!({ "device": "lab/a", "port": {} }),
    ] {
        let answer = set_link(&api, &operator, "lab", one(), bad.clone());
        assert_eq!(answer.status, 400, "{bad}: {}", answer.body);
    }
    let taken = set_link(&api, &operator, "lab", one(), other());
    assert_eq!(taken.status, 201, "{}", taken.body);
}

/// The configuration of the database `scout.db` in the directory, and of a key file beside it,
/// made where none is.
fn config(dir: &TempDir) -> Config {
    let key = dir.path().join("scout.key");
    if !key.exists() {
        app::create_key(&key).unwrap();
    }
    Config::new(dir.path().join("scout.db"), key)
}

/// The secrets of the credentials of these tests, obvious fakes.
const FAKE_COMMUNITY: &str = "fake-community-rest-1";
const FAKE_AUTH: &str = "fake-auth-password-rest-2";
const FAKE_PRIV: &str = "fake-priv-password-rest-3";
const FAKE_ROTATED: &str = "fake-community-rest-rotated-4";
const SECRETS: [&str; 4] = [FAKE_COMMUNITY, FAKE_AUTH, FAKE_PRIV, FAKE_ROTATED];

fn community_body(name: &str, scope: &str, community: &str) -> Value {
    json!({ "name": name, "scope": scope, "community": community })
}

fn user_body(name: &str, scope: &str) -> Value {
    json!({
        "name": name,
        "scope": scope,
        "user": {
            "name": "fake-user",
            "auth": { "digest": "sha256", "password": FAKE_AUTH },
            "privacy": { "cipher": "aes128", "password": FAKE_PRIV },
        },
    })
}

/// Defines the scopes of the names, each over a range of its own, with the token.
fn define_scopes(api: &Api, token: &str, names: &[&str]) {
    for (n, name) in names.iter().enumerate() {
        let scope = json!({ "ranges": [format!("192.0.{n}.0/24")] });
        let defined = api.send(
            "PUT",
            &format!("/api/v1/scopes/{name}"),
            Some(token),
            Some(&scope),
        );
        assert_eq!(defined.status, 200, "{}", defined.body);
    }
}

/// Whether any response the API gave holds a secret of a credential.
fn assert_no_response_holds_a_secret(api: &Api) {
    let seen = api.seen.borrow();
    for response in seen.iter() {
        for secret in SECRETS {
            assert!(!response.contains(secret), "{response}");
        }
    }
}

// Verifies: SEC-credentials-sealed-in-sqlite Q-1 G-16
/// An administrator writes a community and a user. Each response names the credential, its
/// scope, its kind, and its user name, and holds no secret; the listing shows the same. The
/// database file holds no secret either (§7, §10, §11).
#[test]
fn an_administrator_writes_a_credential_and_the_response_names_it_and_its_scope_alone() {
    let api = Api::start();
    define_scopes(&api, &api.admin, &["lab"]);
    let community = api.send(
        "POST",
        "/api/v1/credentials",
        Some(&api.admin),
        Some(&community_body("lab-v2c", "lab", FAKE_COMMUNITY)),
    );
    assert_eq!(community.status, 201, "{}", community.body);
    assert_eq!(
        community.body,
        json!({ "name": "lab-v2c", "scope": "lab", "kind": "community", "user": null })
    );
    let user = api.send(
        "POST",
        "/api/v1/credentials",
        Some(&api.admin),
        Some(&user_body("lab-v3", "lab")),
    );
    assert_eq!(user.status, 201, "{}", user.body);
    assert_eq!(
        user.body,
        json!({ "name": "lab-v3", "scope": "lab", "kind": "user", "user": "fake-user" })
    );
    let again = api.send(
        "POST",
        "/api/v1/credentials",
        Some(&api.admin),
        Some(&community_body("lab-v2c", "lab", FAKE_ROTATED)),
    );
    assert_eq!(again.status, 409, "{}", again.body);
    let listed = api.get("/api/v1/credentials", &api.admin);
    assert_eq!(listed.status, 200);
    assert_eq!(listed.body["items"], json!([community.body, user.body]));
    assert_no_response_holds_a_secret(&api);

    let database = std::fs::read(api.dir.path().join("scout.db")).unwrap();
    let holds = |text: &str| database.windows(text.len()).any(|w| w == text.as_bytes());
    assert!(
        holds("lab-v2c") && holds("fake-user"),
        "the database was read"
    );
    for secret in SECRETS {
        assert!(!holds(secret), "the database file holds {secret}");
    }
}

// Verifies: SEC-credentials-sealed-in-sqlite Q-1 G-16
/// No response to an operator or an administrator that lists, writes, replaces, or deletes
/// credentials holds a secret, nor an answer to a malformed body, which quotes no part of it
/// (§11).
#[test]
fn no_response_that_lists_writes_or_replaces_credentials_holds_a_secret() {
    let api = Api::start();
    let operator = api.token("operator", "operate");
    define_scopes(&api, &api.admin, &["lab"]);
    api.seen.borrow_mut().clear();
    let admin = api.admin.clone();
    let writes = [
        (
            "POST",
            "/api/v1/credentials",
            community_body("a", "lab", FAKE_COMMUNITY),
        ),
        ("POST", "/api/v1/credentials", user_body("b", "lab")),
        (
            "PUT",
            "/api/v1/credentials/a",
            community_body("a", "lab", FAKE_ROTATED),
        ),
        ("PUT", "/api/v1/credentials/b", user_body("b", "lab")),
    ];
    for token in [&operator, &admin] {
        for (method, path, body) in &writes {
            api.send(method, path, Some(token), Some(body));
        }
        assert_eq!(api.get("/api/v1/credentials", token).status, 200);
    }
    let malformed = [
        json!({ "name": "c", "scope": "lab", "community": FAKE_COMMUNITY, "user": {} }),
        json!({ "name": "c", "scope": FAKE_COMMUNITY, "community": "" }),
        json!({ "name": 42, "scope": "lab", "community": FAKE_AUTH }),
        json!({ "name": "c", "scope": "lab", "user": { "name": "u", "auth": { "digest": FAKE_AUTH, "password": FAKE_PRIV } } }),
        json!({ "name": "c", "scope": "lab", "user": { "name": "u", "auth": { "digest": "md5", "password": FAKE_AUTH }, "privacy": { "cipher": FAKE_PRIV, "password": FAKE_PRIV } } }),
        json!({ "name": "c", "scope": "lab", "user": { "name": "u", "privacy": { "cipher": "des", "password": FAKE_PRIV } } }),
        json!({ "name": "c", "scope": "lab", "user": FAKE_AUTH }),
        json!([FAKE_COMMUNITY]),
    ];
    for body in &malformed {
        let answer = api.send("POST", "/api/v1/credentials", Some(&admin), Some(body));
        assert!(
            matches!(answer.status, 400 | 422),
            "{body}: {} {}",
            answer.status,
            answer.body
        );
        let replaced = api.send("PUT", "/api/v1/credentials/a", Some(&admin), Some(body));
        assert!(
            matches!(replaced.status, 400 | 422),
            "{body}: {}",
            replaced.status
        );
    }
    let not_json = format!("{{\"name\": \"c\", \"community\": \"{FAKE_COMMUNITY}\"");
    let mut stream = TcpStream::connect(api.address).unwrap();
    let request = format!(
        "POST /api/v1/credentials HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\
         Authorization: Bearer {admin}\r\nContent-Type: application/json\r\n\
         Content-Length: {}\r\n\r\n{not_json}",
        not_json.len()
    );
    stream.write_all(request.as_bytes()).unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();
    assert!(response.starts_with("HTTP/1.1 400 "), "{response}");
    api.seen.borrow_mut().push(response);
    assert_eq!(
        api.send("DELETE", "/api/v1/credentials/a", Some(&admin), None)
            .status,
        204
    );
    assert!(api.seen.borrow().len() > 20);
    assert_no_response_holds_a_secret(&api);
}

// Verifies: SEC-credentials-sealed-in-sqlite
/// A credential of a scope not defined is refused with 422, written or replaced; a replacement
/// or a deletion of a credential no one wrote with 404 (§10).
#[test]
fn a_credential_of_a_scope_not_defined_is_refused_with_422() {
    let api = Api::start();
    define_scopes(&api, &api.admin, &["lab"]);
    let refused = api.send(
        "POST",
        "/api/v1/credentials",
        Some(&api.admin),
        Some(&community_body("x", "nowhere", FAKE_COMMUNITY)),
    );
    assert_eq!(refused.status, 422, "{}", refused.body);
    let written = api.send(
        "POST",
        "/api/v1/credentials",
        Some(&api.admin),
        Some(&community_body("x", "lab", FAKE_COMMUNITY)),
    );
    assert_eq!(written.status, 201);
    let moved = api.send(
        "PUT",
        "/api/v1/credentials/x",
        Some(&api.admin),
        Some(&community_body("x", "nowhere", FAKE_ROTATED)),
    );
    assert_eq!(moved.status, 422, "{}", moved.body);
    let unknown = api.send(
        "PUT",
        "/api/v1/credentials/y",
        Some(&api.admin),
        Some(&community_body("y", "lab", FAKE_ROTATED)),
    );
    assert_eq!(unknown.status, 404, "{}", unknown.body);
    let other = api.send(
        "PUT",
        "/api/v1/credentials/x",
        Some(&api.admin),
        Some(&community_body("y", "lab", FAKE_ROTATED)),
    );
    assert_eq!(other.status, 400, "{}", other.body);
    assert_eq!(
        api.send("DELETE", "/api/v1/credentials/y", Some(&api.admin), None)
            .status,
        404
    );
    let bad_name = api.send(
        "POST",
        "/api/v1/credentials",
        Some(&api.admin),
        Some(&community_body("a/b", "lab", FAKE_COMMUNITY)),
    );
    assert_eq!(bad_name.status, 400, "{}", bad_name.body);
    assert_no_response_holds_a_secret(&api);
}

/// The secret a credential of the keyring shows to the request that sends it, or its user name.
fn exposed(credential: &Credential) -> String {
    match credential {
        Credential::Community(secret) => secret.expose().to_owned(),
        Credential::User { name, .. } => name.clone(),
    }
}

// Verifies: SEC-credentials-sealed-in-sqlite Q-1
/// A job for a target in scope `a` receives only the credentials assigned to `a`, opened by the
/// key file of the wired application, and a replacement is what it receives next (§8).
#[test]
fn a_job_of_scope_a_receives_only_the_credentials_assigned_to_a() {
    let api = Api::start();
    define_scopes(&api, &api.admin, &["a", "b"]);
    for (name, scope, body) in [
        ("a-v2c", "a", community_body("a-v2c", "a", FAKE_COMMUNITY)),
        ("a-v3", "a", user_body("a-v3", "a")),
        ("b-v2c", "b", community_body("b-v2c", "b", FAKE_ROTATED)),
    ] {
        let written = api.send("POST", "/api/v1/credentials", Some(&api.admin), Some(&body));
        assert_eq!(written.status, 201, "{name} {scope}: {}", written.body);
    }
    let of_a = api.app.keyring().for_scope("a").unwrap();
    assert!(of_a.unopened.is_empty());
    let shown: Vec<_> = of_a.credentials.iter().map(exposed).collect();
    assert_eq!(shown, [FAKE_COMMUNITY, "fake-user"]);
    let of_b = api.app.keyring().for_scope("b").unwrap();
    assert_eq!(
        of_b.credentials.iter().map(exposed).collect::<Vec<_>>(),
        [FAKE_ROTATED]
    );
    assert!(
        api.app
            .keyring()
            .for_scope("c")
            .unwrap()
            .credentials
            .is_empty()
    );

    let replaced = api.send(
        "PUT",
        "/api/v1/credentials/a-v2c",
        Some(&api.admin),
        Some(&community_body("a-v2c", "b", FAKE_AUTH)),
    );
    assert_eq!(replaced.status, 200, "{}", replaced.body);
    let of_a = api.app.keyring().for_scope("a").unwrap();
    assert_eq!(
        of_a.credentials.iter().map(exposed).collect::<Vec<_>>(),
        ["fake-user"]
    );
    let of_b = api.app.keyring().for_scope("b").unwrap();
    let mut shown: Vec<_> = of_b.credentials.iter().map(exposed).collect();
    shown.sort();
    assert_eq!(shown, [FAKE_AUTH, FAKE_ROTATED]);
}

/// A reader that keeps nothing and counts the discards it is asked for.
struct Discards(Arc<AtomicUsize>);

impl Reader for Discards {
    fn adapter(&self) -> &str {
        "discards"
    }

    fn read(&self, _: IpAddr, _: &[Credential], _: &Pace<'_>) -> Vec<Observation> {
        Vec::new()
    }

    fn discard(&self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

// Verifies: SEC-credentials-sealed-in-sqlite
/// The scan dispatch of the wired application discards what it keeps once after a replacement and
/// once after a deletion of a credential, before the response; writing a new one or a refused
/// change discards nothing (§13).
#[test]
fn a_replacement_and_a_deletion_each_discard_what_the_scan_dispatch_keeps() {
    let discards = Arc::new(AtomicUsize::new(0));
    let collector = Collector::new(
        "test-collector",
        Discards(discards.clone()),
        Rates::default(),
    );
    let api = Api::start_with(Arc::new(collector));
    define_scopes(&api, &api.admin, &["lab"]);
    let count = || discards.load(Ordering::SeqCst);
    let send = |method: &str, path: &str, body: Option<Value>| {
        api.send(method, path, Some(&api.admin), body.as_ref())
            .status
    };
    let body = community_body("lab-v2c", "lab", FAKE_COMMUNITY);
    assert_eq!(send("POST", "/api/v1/credentials", Some(body)), 201);
    assert_eq!(count(), 0);
    let rotated = community_body("lab-v2c", "lab", FAKE_ROTATED);
    assert_eq!(
        send("PUT", "/api/v1/credentials/lab-v2c", Some(rotated)),
        200
    );
    assert_eq!(count(), 1, "after the replacement");
    let unknown = community_body("nobody", "lab", FAKE_ROTATED);
    assert_eq!(
        send("PUT", "/api/v1/credentials/nobody", Some(unknown)),
        404
    );
    assert_eq!(count(), 1);
    assert_eq!(send("DELETE", "/api/v1/credentials/lab-v2c", None), 204);
    assert_eq!(count(), 2, "after the deletion");
    assert_eq!(send("DELETE", "/api/v1/credentials/lab-v2c", None), 404);
    assert_eq!(count(), 2);
}

/// A collector over a reader that answers nothing and keeps nothing, so that a run of the API's
/// tests completes at once.
fn quiet() -> Collector<Discards> {
    Collector::new(
        "quiet",
        Discards(Arc::new(AtomicUsize::new(0))),
        Rates::default(),
    )
}

/// A reader that answers nothing and records each address it reads and each discard, in order.
struct Recorded(Arc<std::sync::Mutex<Vec<String>>>);

impl Reader for Recorded {
    fn adapter(&self) -> &str {
        "recorded"
    }

    fn read(&self, target: IpAddr, _: &[Credential], _: &Pace<'_>) -> Vec<Observation> {
        self.0.lock().unwrap().push(format!("read {target}"));
        Vec::new()
    }

    fn discard(&self) {
        self.0.lock().unwrap().push("discard".into());
    }
}

// Verifies: SEC-credentials-sealed-in-sqlite
/// An application a test opens with a collector of its own dispatches its runs to that collector,
/// and a replacement of a credential has that same collector discard: the keyring and the runs
/// share one gate in every application (§13).
#[test]
fn a_run_and_a_replacement_reach_the_collector_the_test_passed() {
    let events = Arc::new(std::sync::Mutex::new(Vec::new()));
    let collector = Collector::new("recorded", Recorded(events.clone()), Rates::default());
    let api = Api::start_with(Arc::new(collector));
    let operator = api.token("operator", "operate");
    let scope = json!({ "ranges": ["192.0.2.1"] });
    let defined = api.send("PUT", "/api/v1/scopes/lab", Some(&operator), Some(&scope));
    assert_eq!(defined.status, 200, "{}", defined.body);
    let body = community_body("lab-v2c", "lab", FAKE_COMMUNITY);
    let added = api.send("POST", "/api/v1/credentials", Some(&api.admin), Some(&body));
    assert_eq!(added.status, 201, "{}", added.body);

    let started = api.send(
        "POST",
        "/api/v1/runs",
        Some(&operator),
        Some(&json!({ "scope": "lab" })),
    );
    assert_eq!(started.status, 202, "{}", started.body);
    let id = started.body["id"].as_str().unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while api.get(&format!("/api/v1/runs/{id}"), &operator).body["state"] != "completed" {
        assert!(
            std::time::Instant::now() < deadline,
            "the run did not complete"
        );
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let rotated = community_body("lab-v2c", "lab", FAKE_ROTATED);
    let replaced = api.send(
        "PUT",
        "/api/v1/credentials/lab-v2c",
        Some(&api.admin),
        Some(&rotated),
    );
    assert_eq!(replaced.status, 200, "{}", replaced.body);

    assert_eq!(*events.lock().unwrap(), ["read 192.0.2.1", "discard"]);
}

#[test]
fn the_status_of_a_run_that_does_not_exist_is_not_found_with_404() {
    let api = Api::start();
    let reader = api.token("reader", "read");

    let missing = api.get("/api/v1/runs/run-0-0", &reader);

    assert_eq!(missing.status, 404, "{}", missing.body);
    let message = missing.body["error"].as_str().unwrap();
    assert!(message.contains("run-0-0"), "{message}");
}

// Verifies: ARC-forwarding-links-only-beyond-doubt G-9 Q-3
#[test]
fn a_link_of_forwarding_entries_is_listed_in_the_state_derived() {
    let api = Api::start();
    let interface = Interface {
        index: 1,
        name: "ge1".into(),
        ..Interface::default()
    };
    let entry = Forwarding {
        mac: "00:00:5e:00:53:01".into(),
        interface_index: 1,
        bridge_port: 1,
        vlan: 0,
        status: kinds::forwarding_status::LEARNED.into(),
    };
    let observations = vec![
        observation(
            &format!("{A}/ge1"),
            A,
            kinds::INTERFACE,
            true,
            interface.encode_to_vec(),
        ),
        observation(
            &format!("{A}/forwarding"),
            A,
            kinds::FORWARDING,
            true,
            entry.encode_to_vec(),
        ),
    ];
    api.define("lab");
    api.submit(Batch { observations });
    let reader = api.token("dashboard", "read");

    let links = api.get("/api/v1/links?scope=lab", &reader);
    assert_eq!(links.status, 200, "{}", links.body);
    let items = links.body["items"].as_array().unwrap();
    assert_eq!(items.len(), 1, "{items:#?}");
    let link = &items[0];
    assert_eq!(link["state"], "derived", "{link:#}");
    assert_eq!(link["evidence"], json!([format!("{A}/forwarding")]));
    assert_eq!(
        link["ends"][0]["port"],
        json!({ "interface": 1, "name": "ge1" })
    );
    assert_eq!(
        link["ends"][1]["port"],
        json!({ "interface": null, "name": "" })
    );
}

const MAC_E: &str = "00:00:5e:00:53:01";
const MAC_F: &str = "00:00:5e:00:53:02";

/// What switch A answered in `run`, observed at `at_ms`: its system, its interfaces `ge1` to `ge3`,
/// and its forwarding table read to its end, with each MAC address at the port of its index.
fn table(run: &str, at_ms: i64, entries: &[(&str, u32)]) -> Batch {
    let mut observations = Vec::new();
    let mut add = |kind: (&str, u32), complete: bool, payload: Vec<u8>| {
        let id = format!("{run}/{}", observations.len());
        let mut made = observation(&id, A, kind, complete, payload);
        made.observed_at_ms = at_ms;
        made.source = Some(Source {
            collector: "c1".into(),
            adapter: "test".into(),
            run: run.into(),
        });
        observations.push(made);
    };
    add(kinds::SYSTEM, false, System::default().encode_to_vec());
    for index in 1..=3 {
        let interface = Interface {
            index,
            name: format!("ge{index}"),
            ..Interface::default()
        };
        add(kinds::INTERFACE, true, interface.encode_to_vec());
    }
    for (mac, port) in entries {
        let entry = Forwarding {
            mac: (*mac).into(),
            interface_index: *port,
            bridge_port: *port,
            vlan: 0,
            status: kinds::forwarding_status::LEARNED.into(),
        };
        add(kinds::FORWARDING, true, entry.encode_to_vec());
    }
    Batch { observations }
}

/// Two runs of switch A in the scope `lab`: E at `ge1` and F at `ge2`, then E at `ge3`, observed a
/// minute later. Returns the time of the second.
fn e_moves(api: &Api) -> i64 {
    api.define("lab");
    let first = 1_766_400_000_000;
    api.submit(table("r1", first, &[(MAC_E, 1), (MAC_F, 2)]));
    api.submit(table("r2", first + 60_000, &[(MAC_E, 3), (MAC_F, 2)]));
    first + 60_000
}

// Verifies: ARC-moves-kept-by-the-topology G-7 G-16 Q-7
/// After a run that moved E from `ge1` to `ge3`, each role lists the move of the scope with its
/// device, both locations, its time, and its evidence, and the latest locations of the scope; a
/// request without a token gets 401.
#[test]
fn each_role_lists_the_locations_and_moves_of_a_scope() {
    let api = Api::start();
    let moved_at = e_moves(&api);
    let devices = api.get("/api/v1/devices?scope=lab", &api.admin);
    let switch = devices.body["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|device| device["identifiers"].to_string().contains(A))
        .unwrap_or_else(|| panic!("no device of {A}: {}", devices.body))["id"]
        .clone();
    let place = |port: u32| {
        json!({
            "switch": switch,
            "port": { "interface": port, "name": format!("ge{port}") },
            "vlan": null,
            "addresses": [],
        })
    };
    for token in [
        api.token("reader", "read"),
        api.token("operator", "operate"),
        api.admin.clone(),
    ] {
        let moves = api.get("/api/v1/moves?scope=lab", &token);
        assert_eq!(moves.status, 200, "{}", moves.body);
        assert_eq!(moves.body["total"], 1, "{}", moves.body);
        let moved = &moves.body["items"][0];
        assert_eq!(moved["scope"], "lab", "{moved:#}");
        assert!(
            moved["device"].as_str().unwrap().starts_with("lab/"),
            "{moved:#}"
        );
        assert_eq!(moved["before"], place(1), "{moved:#}");
        assert_eq!(moved["after"], place(3), "{moved:#}");
        assert_eq!(moved["at_ms"], moved_at, "{moved:#}");
        assert_eq!(moved["evidence"], json!(["r2/4"]), "{moved:#}");

        let locations = api.get("/api/v1/locations?scope=lab", &token);
        assert_eq!(locations.status, 200, "{}", locations.body);
        assert_eq!(locations.body["total"], 2, "{}", locations.body);
        let e = locations.body["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|location| location["device"] == moved["device"])
            .unwrap_or_else(|| panic!("no location of E: {}", locations.body))
            .clone();
        assert_eq!(e["scope"], "lab", "{e:#}");
        assert_eq!(e["place"], place(3), "{e:#}");
        assert_eq!(e["first_seen_ms"], moved_at, "{e:#}");
        assert_eq!(e["evidence"], json!(["r2/4"]), "{e:#}");
        assert_eq!(e["placed"], true, "{e:#}");
        assert_eq!(e["left_ms"], Value::Null, "{e:#}");

        assert_eq!(
            api.get("/api/v1/moves?scope=office", &token).body["total"],
            0
        );
        let page = api.get("/api/v1/locations?scope=lab&offset=1&limit=1", &token);
        assert_eq!(page.body["items"], json!([locations.body["items"][1]]));
        assert_eq!(page.body["total"], 2);
    }
    for path in ["/api/v1/moves?scope=lab", "/api/v1/locations?scope=lab"] {
        let answer = api.send("GET", path, None, None);
        assert_eq!(answer.status, 401, "{path}: {}", answer.body);
    }
}

// Verifies: ARC-moves-kept-by-the-topology G-7 G-16
/// Of E at `ge3` and F at `ge2`, the filter by E's device lists only E's latest location, and
/// the moves by F's device list none.
#[test]
fn the_locations_are_filtered_by_a_device() {
    let api = Api::start();
    e_moves(&api);
    let reader = api.token("reader", "read");
    let all = api.get("/api/v1/locations?scope=lab", &reader);
    assert_eq!(all.body["total"], 2, "{}", all.body);
    let moved = api.get("/api/v1/moves", &reader).body["items"][0].clone();
    let e = moved["device"].as_str().unwrap().to_owned();
    let f = all.body["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|location| location["device"].as_str().unwrap().to_owned())
        .find(|device| *device != e)
        .unwrap();

    let only = api.get(&format!("/api/v1/locations?device={e}"), &reader);
    assert_eq!(only.status, 200, "{}", only.body);
    assert_eq!(only.body["total"], 1, "{}", only.body);
    assert_eq!(only.body["items"][0]["device"], e.as_str());
    assert_eq!(only.body["items"][0]["place"]["port"]["name"], "ge3");
    let scoped = api.get(&format!("/api/v1/locations?scope=lab&device={e}"), &reader);
    assert_eq!(scoped.body["items"], only.body["items"]);
    let none = api.get(&format!("/api/v1/moves?device={f}"), &reader);
    assert_eq!(none.body["total"], 0, "{}", none.body);
}
