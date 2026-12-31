//! A run end to end: an operator starts it through the REST API, the core plans its targets with
//! `mod-discovery`, dispatches its jobs to the collector, takes the observations in, and derives
//! the inventory and the topology; the API lists what was found and how far the run came.
//!
//! The SNMP agents are those of the simulator of `adapter-snmp`, in the test process, each on an
//! address of its own in 127.0.0.0/8 (API-snmp-through-proto-snmp §1). The secrets are obvious
//! fakes (SEC-secret-scan-as-declared-check).

mod common;

use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use adapter_rest::Listen;
use adapter_snmp::simulator::Aggregates;
use adapter_snmp::simulator::Bridge;
use adapter_snmp::simulator::Members;
use adapter_snmp::simulator::Resolver;
use adapter_snmp::simulator::SpanningTree;
use adapter_snmp::simulator::VlanBridge;
use adapter_snmp::simulator::Vlans;
use adapter_snmp::simulator::{Agent, Device, Neighbour};
use app::{App, Config, Parts};
use collector::{Collector, Pace, Rates, Reader};
use core_app::{Credentials, Inquiry, Role, ScanDispatch, ScopeDefinition};
use core_model::kinds::{self, identifier};
use core_model::schema::collect::failure::v1::Failure;
use core_model::schema::inventory::system::v1::System;
use core_model::{Credential, Identifier, Kind, Observation, Secret};
use prost::Message;
use serde_json::{Value, json};
use tempfile::TempDir;
use tokio::runtime::Runtime;

const FAKE_COMMUNITY: &str = "fake-community-run-1";
const FAKE_ROTATED: &str = "fake-community-run-rotated-2";

/// The API of the application on a SQLite file, served on loopback, with an administrator's and
/// an operator's token.
struct Api {
    app: App,
    address: SocketAddr,
    admin: String,
    operator: String,
    _dir: TempDir,
    _runtime: Runtime,
}

struct Answer {
    status: u16,
    body: Value,
}

impl Api {
    fn start(collector: Arc<dyn ScanDispatch>) -> Self {
        let dir = TempDir::new().unwrap();
        let key = dir.path().join("scout.key");
        app::create_key(&key).unwrap();
        let config = Config::new(dir.path().join("scout.db"), key);
        let app = App::open(&config, Parts::new(collector)).unwrap();
        let admin = app.create_token("admin", Role::Administer).unwrap();
        let operator = app.create_token("operator", Role::Operate).unwrap();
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
            admin: admin.expose().to_owned(),
            operator: operator.expose().to_owned(),
            _dir: dir,
            _runtime: runtime,
        }
    }

    fn send(&self, method: &str, path: &str, token: &str, body: Option<&Value>) -> Answer {
        let body = body.map(Value::to_string).unwrap_or_default();
        let request = format!(
            "{method} {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\
             Authorization: Bearer {token}\r\nContent-Type: application/json\r\n\
             Content-Length: {}\r\n\r\n{body}",
            body.len()
        );
        let mut stream = TcpStream::connect(self.address).unwrap();
        stream.write_all(request.as_bytes()).unwrap();
        let mut bytes = Vec::new();
        stream.read_to_end(&mut bytes).unwrap();
        let response = String::from_utf8(bytes).unwrap();
        let (head, body) = response.split_once("\r\n\r\n").unwrap();
        Answer {
            status: head.split(' ').nth(1).unwrap().parse().unwrap(),
            body: serde_json::from_str(body).unwrap_or(Value::Null),
        }
    }

    /// Defines the scope `lab` and gives it the community of the tests.
    fn define(&self, scope: &Value) {
        let defined = self.send("PUT", "/api/v1/scopes/lab", &self.operator, Some(scope));
        assert_eq!(defined.status, 200, "{}", defined.body);
        let credential = json!({ "name": "lab-v2c", "scope": "lab", "community": FAKE_COMMUNITY });
        let added = self.send(
            "POST",
            "/api/v1/credentials",
            &self.admin,
            Some(&credential),
        );
        assert_eq!(added.status, 201, "{}", added.body);
    }

    /// Starts a run over `lab` as the operator and returns its identifier.
    fn start_run(&self, body: &Value) -> String {
        let started = self.send("POST", "/api/v1/runs", &self.operator, Some(body));
        assert_eq!(started.status, 202, "{}", started.body);
        started.body["id"].as_str().unwrap().to_owned()
    }

    fn status(&self, id: &str) -> Value {
        let answer = self.send("GET", &format!("/api/v1/runs/{id}"), &self.operator, None);
        assert_eq!(answer.status, 200, "{}", answer.body);
        answer.body
    }

    /// Waits until the status of the run meets `until`, and returns it.
    fn wait(&self, id: &str, until: impl Fn(&Value) -> bool) -> Value {
        let deadline = Instant::now() + Duration::from_secs(60);
        loop {
            let status = self.status(id);
            if until(&status) {
                return status;
            }
            assert!(
                Instant::now() < deadline,
                "the run did not get there: {status}"
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    fn completed(&self, id: &str) -> Value {
        self.wait(id, |status| status["state"] == "completed")
    }

    fn list(&self, what: &str) -> Vec<Value> {
        let answer = self.send("GET", &format!("/api/v1/{what}"), &self.operator, None);
        assert_eq!(answer.status, 200, "{}", answer.body);
        answer.body["items"].as_array().unwrap().clone()
    }
}

fn texts(value: &Value) -> Vec<&str> {
    value
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect()
}

/// The simulated devices, each an agent on its own address on one port.
struct Lab {
    agents: Vec<Agent>,
    port: u16,
}

impl Lab {
    /// Agents at 127.0.0.2 and onwards, one per device.
    fn start(devices: &[Device]) -> Self {
        let mut agents = Vec::new();
        let mut port = 0;
        for (n, device) in (2u8..).zip(devices) {
            let address = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, n)), port);
            let agent = Agent::start(address, FAKE_COMMUNITY, device.objects()).unwrap();
            port = agent.address().port();
            agents.push(agent);
        }
        Self { agents, port }
    }

    /// The collector of SNMP that queries the agents.
    fn collector(&self, state: &TempDir) -> Arc<dyn ScanDispatch> {
        let mut settings = adapter_snmp::Settings::new(state.path().to_path_buf());
        settings.port = self.port;
        settings.timeout = Duration::from_millis(300);
        settings.retries = 0;
        app::snmp_collector("c1", settings, Rates::default()).unwrap()
    }
}

/// A switch of the lab at 127.0.0.`n`, with the ports `ge1` and `ge2`, that reports the switches
/// at the others by LLDP, each at its port `ge1`, from its own port `ge2`.
fn switch(n: u8, neighbours: &[u8]) -> Device {
    Device {
        name: format!("sw-{n}"),
        engine_id: [
            b"\x80\x00\x1f\x88\x04".as_slice(),
            format!("sim-{n}").as_bytes(),
        ]
        .concat(),
        interfaces: vec![(1, "ge1".into()), (2, "ge2".into())],
        neighbours: neighbours
            .iter()
            .map(|&other| Neighbour {
                local_port: if other < n { 1 } else { 2 },
                port: if other < n { "ge2" } else { "ge1" }.into(),
                name: format!("sw-{other}"),
                address: Ipv4Addr::new(127, 0, 0, other),
            })
            .collect(),
    }
}

// Verifies: G-1 G-2 G-8 Q-2
/// Two switches that report each other by LLDP and an excluded third: the run completes, the
/// excluded agent sees no request, and the API lists the two devices and one confirmed link.
#[test]
fn a_run_finds_two_neighbours_and_leaves_the_excluded_agent_alone() {
    let lab = Lab::start(&[switch(2, &[3]), switch(3, &[2]), switch(4, &[])]);
    let state = TempDir::new().unwrap();
    let api = Api::start(lab.collector(&state));
    api.define(&json!({
        "ranges": ["127.0.0.2-127.0.0.4"],
        "exclusions": ["127.0.0.4"],
        "hop_limit": 1,
    }));

    let id = api.start_run(&json!({ "scope": "lab" }));
    let status = api.completed(&id);

    assert_eq!(
        texts(&status["done"]),
        ["127.0.0.2", "127.0.0.3"],
        "{status}"
    );
    assert_eq!(status["failed"], json!([]), "{status}");
    assert_eq!(lab.agents[2].requests(), 0, "the excluded agent was asked");
    let devices = api.list("devices");
    assert_eq!(devices.len(), 2, "{devices:?}");
    let links = api.list("links");
    assert_eq!(links.len(), 1, "{links:?}");
    assert_eq!(links[0]["state"], "confirmed", "{links:?}");
}

// Verifies: G-9 API-endpoints-joined-by-one-device
/// A switch at 127.0.0.1 whose forwarding table holds two learned entries: the run completes, and
/// the API lists the switch and two endpoints, each known by its `learned-mac`.
#[test]
fn a_run_over_a_switch_lists_the_endpoints_it_learned() {
    let bridge = Bridge {
        ports: vec![(1, 1), (2, 2)],
        learned: vec![
            ([0x00, 0x00, 0x5e, 0x00, 0x53, 0x01], 1),
            ([0x00, 0x00, 0x5e, 0x00, 0x53, 0x02], 2),
        ],
    };
    let mut objects = switch(1, &[]).objects();
    objects.extend(bridge.objects());
    let address = "127.0.0.1:0".parse().unwrap();
    let agent = Agent::start(address, FAKE_COMMUNITY, objects).unwrap();
    let lab = Lab {
        port: agent.address().port(),
        agents: vec![agent],
    };
    let state = TempDir::new().unwrap();
    let api = Api::start(lab.collector(&state));
    api.define(&json!({ "ranges": ["127.0.0.1/32"], "hop_limit": 1 }));

    let id = api.start_run(&json!({ "scope": "lab" }));
    let status = api.completed(&id);

    assert_eq!(texts(&status["done"]), ["127.0.0.1"], "{status}");
    let devices = api.list("devices");
    assert_eq!(devices.len(), 3, "{devices:?}");
    let of_kind = |kind: &str| -> Vec<String> {
        let mut values: Vec<String> = devices
            .iter()
            .flat_map(|d| d["identifiers"].as_array().unwrap().iter())
            .filter(|i| i["kind"] == kind)
            .map(|i| i["value"].as_str().unwrap().to_owned())
            .collect();
        values.sort();
        values
    };
    assert_eq!(
        of_kind("learned-mac"),
        ["00:00:5e:00:53:01", "00:00:5e:00:53:02"],
        "{devices:?}"
    );
    assert_eq!(of_kind("engine-id").len(), 1, "{devices:?}");
}

// Verifies: G-9 API-endpoints-joined-by-one-device API-forwarding-and-resolution-entries
/// A switch at 127.0.0.1 that gives its forwarding table by Q-BRIDGE-MIB alone, two learned entries
/// in the filtering database of VLAN 1: the run completes, and the API lists the switch and two
/// endpoints, each known by its `learned-mac`, as of a switch of BRIDGE-MIB.
#[test]
fn a_run_over_a_vlan_aware_switch_lists_the_endpoints_it_learned() {
    let bridge = VlanBridge {
        ports: vec![(1, 1), (2, 2)],
        vlans: vec![(1, 1)],
        learned: vec![
            ([0x00, 0x00, 0x5e, 0x00, 0x53, 0x01], 1, 1),
            ([0x00, 0x00, 0x5e, 0x00, 0x53, 0x02], 1, 2),
        ],
    };
    let mut objects = switch(1, &[]).objects();
    objects.extend(bridge.objects());
    let address = "127.0.0.1:0".parse().unwrap();
    let agent = Agent::start(address, FAKE_COMMUNITY, objects).unwrap();
    let lab = Lab {
        port: agent.address().port(),
        agents: vec![agent],
    };
    let state = TempDir::new().unwrap();
    let api = Api::start(lab.collector(&state));
    api.define(&json!({ "ranges": ["127.0.0.1/32"], "hop_limit": 1 }));

    let id = api.start_run(&json!({ "scope": "lab" }));
    let status = api.completed(&id);

    assert_eq!(texts(&status["done"]), ["127.0.0.1"], "{status}");
    let devices = api.list("devices");
    assert_eq!(devices.len(), 3, "{devices:?}");
    let of_kind = |kind: &str| -> Vec<String> {
        let mut values: Vec<String> = devices
            .iter()
            .flat_map(|d| d["identifiers"].as_array().unwrap().iter())
            .filter(|i| i["kind"] == kind)
            .map(|i| i["value"].as_str().unwrap().to_owned())
            .collect();
        values.sort();
        values
    };
    assert_eq!(
        of_kind("learned-mac"),
        ["00:00:5e:00:53:01", "00:00:5e:00:53:02"],
        "{devices:?}"
    );
    assert_eq!(of_kind("engine-id").len(), 1, "{devices:?}");
}

// Verifies: G-11 G-16 API-bridge-and-resolution-entries
/// A switch at 127.0.0.1 with two VLANs and an empty forwarding table: the run completes, and the
/// API lists the switch with both VLANs, each with its name and status.
#[test]
fn a_run_over_an_idle_switch_lists_its_vlans() {
    let vlans = Vlans {
        named: vec![(10, "alpha".into()), (20, "beta".into())],
        current: vec![(10, 2)],
    };
    let mut objects = switch(1, &[]).objects();
    objects.extend(vlans.objects());
    let address = "127.0.0.1:0".parse().unwrap();
    let agent = Agent::start(address, FAKE_COMMUNITY, objects).unwrap();
    let lab = Lab {
        port: agent.address().port(),
        agents: vec![agent],
    };
    let state = TempDir::new().unwrap();
    let api = Api::start(lab.collector(&state));
    api.define(&json!({ "ranges": ["127.0.0.1/32"], "hop_limit": 1 }));

    let id = api.start_run(&json!({ "scope": "lab" }));
    let status = api.completed(&id);

    assert_eq!(texts(&status["done"]), ["127.0.0.1"], "{status}");
    let devices = api.list("devices");
    let [switch] = devices.as_slice() else {
        panic!("{devices:?}");
    };
    assert_eq!(
        switch["vlans"],
        json!([
            { "vlan": 10, "name": "alpha", "status": "permanent" },
            { "vlan": 20, "name": "beta", "status": "inactive" },
        ]),
        "{switch}"
    );
}

// Verifies: G-11 G-16 API-bridge-and-resolution-entries
/// A switch at 127.0.0.1 with an empty forwarding table, bridge ports 1 to 4 on its interfaces 1 to
/// 4, VLAN 10 with the egress and untagged ports 1 to 4, VLAN 20 with the egress port 4 alone, and
/// the PVID 10 on each port: the API lists the switch with its bridge ports, port 4 a trunk with
/// its tagged VLAN 20 and native VLAN 10.
#[test]
fn a_run_over_a_switch_lists_its_trunk_with_its_native_vlan() {
    let vlans = Vlans {
        named: vec![(10, "alpha".into()), (20, "beta".into())],
        current: vec![(10, 2), (20, 2)],
    };
    let members = Members {
        current: vec![
            (10, vec![1, 2, 3, 4], vec![1, 2, 3, 4]),
            (20, vec![4], Vec::new()),
        ],
        configured: Vec::new(),
        pvids: (1..=4).map(|port| (port, 10)).collect(),
    };
    let bridge = Bridge {
        ports: (1..=4).map(|port| (port, port)).collect(),
        learned: Vec::new(),
    };
    let mut objects = switch(1, &[]).objects();
    objects.extend(vlans.objects());
    objects.extend(members.objects());
    objects.extend(bridge.objects());
    let address = "127.0.0.1:0".parse().unwrap();
    let agent = Agent::start(address, FAKE_COMMUNITY, objects).unwrap();
    let lab = Lab {
        port: agent.address().port(),
        agents: vec![agent],
    };
    let state = TempDir::new().unwrap();
    let api = Api::start(lab.collector(&state));
    api.define(&json!({ "ranges": ["127.0.0.1/32"], "hop_limit": 1 }));

    let id = api.start_run(&json!({ "scope": "lab" }));
    let status = api.completed(&id);

    assert_eq!(texts(&status["done"]), ["127.0.0.1"], "{status}");
    let devices = api.list("devices");
    let [switch] = devices.as_slice() else {
        panic!("{devices:?}");
    };
    let access = |port: u32| {
        json!({
            "bridge_port": port,
            "interface_index": port,
            "tagged": [],
            "untagged": [10],
            "native_vlan": 10,
            "state": "",
            "trunk": false,
        })
    };
    assert_eq!(
        switch["bridge_ports"],
        json!([
            access(1),
            access(2),
            access(3),
            {
                "bridge_port": 4,
                "interface_index": 4,
                "tagged": [20],
                "untagged": [10],
                "native_vlan": 10,
                "state": "",
                "trunk": true,
            },
        ]),
        "{switch}"
    );
}

// Verifies: G-11 G-16 API-bridge-and-resolution-entries
/// A switch at 127.0.0.1 whose aggregate port table attaches its interfaces 1 and 2 to the
/// aggregate 100 with the partner system `00:00:5e:00:53:01`, and its interface 3 to none: the API
/// lists the switch with the aggregate 100 of its two ports.
#[test]
fn a_run_over_a_switch_lists_its_aggregate_with_its_ports() {
    let partner = [0x00, 0x00, 0x5e, 0x00, 0x53, 0x01];
    let aggregates = Aggregates {
        ports: vec![(1, 100, partner), (2, 100, partner), (3, 0, [0; 6])],
        interfaces: Vec::new(),
        stack: Vec::new(),
    };
    let mut objects = switch(1, &[]).objects();
    objects.extend(aggregates.objects());
    let address = "127.0.0.1:0".parse().unwrap();
    let agent = Agent::start(address, FAKE_COMMUNITY, objects).unwrap();
    let lab = Lab {
        port: agent.address().port(),
        agents: vec![agent],
    };
    let state = TempDir::new().unwrap();
    let api = Api::start(lab.collector(&state));
    api.define(&json!({ "ranges": ["127.0.0.1/32"], "hop_limit": 1 }));

    let id = api.start_run(&json!({ "scope": "lab" }));
    let status = api.completed(&id);

    assert_eq!(texts(&status["done"]), ["127.0.0.1"], "{status}");
    let devices = api.list("devices");
    let [switch] = devices.as_slice() else {
        panic!("{devices:?}");
    };
    let member = |port: u32| {
        json!({
            "interface_index": port,
            "partner_system": "00:00:5e:00:53:01",
        })
    };
    assert_eq!(
        switch["aggregates"],
        json!([{ "index": 100, "ports": [member(1), member(2)] }]),
        "{switch}"
    );
}

// Verifies: G-11 G-16 API-bridge-and-resolution-entries
/// A switch at 127.0.0.1 under a rapid spanning tree of the priority 32768, whose root of the
/// priority 4096 and the MAC address `00:00:5e:00:53:01` lies at the cost 4 beyond bridge port 3,
/// and whose bridge ports 1 to 3 on its interfaces 101 to 103 forward: the API lists the switch
/// with its spanning tree, its root port on interface 103, and port 3's state.
#[test]
fn a_run_over_a_switch_lists_its_spanning_tree_and_the_state_of_its_ports() {
    let tree = SpanningTree {
        priority: 32_768,
        root: vec![0x10, 0x00, 0x00, 0x00, 0x5e, 0x00, 0x53, 0x01],
        root_cost: 4,
        root_port: 3,
        version: Some(2),
        states: (1..=3).map(|port| (port, 5)).collect(),
    };
    let bridge = Bridge {
        ports: (1..=3).map(|port| (port, 100 + port)).collect(),
        learned: Vec::new(),
    };
    let mut objects = switch(1, &[]).objects();
    objects.extend(bridge.objects());
    objects.extend(tree.objects());
    let address = "127.0.0.1:0".parse().unwrap();
    let agent = Agent::start(address, FAKE_COMMUNITY, objects).unwrap();
    let lab = Lab {
        port: agent.address().port(),
        agents: vec![agent],
    };
    let state = TempDir::new().unwrap();
    let api = Api::start(lab.collector(&state));
    api.define(&json!({ "ranges": ["127.0.0.1/32"], "hop_limit": 1 }));

    let id = api.start_run(&json!({ "scope": "lab" }));
    let status = api.completed(&id);

    assert_eq!(texts(&status["done"]), ["127.0.0.1"], "{status}");
    let devices = api.list("devices");
    let [switch] = devices.as_slice() else {
        panic!("{devices:?}");
    };
    assert_eq!(
        switch["spanning_tree"],
        json!({
            "version": "rapid",
            "priority": 32_768,
            "root_priority": 4_096,
            "root_mac": "00:00:5e:00:53:01",
            "root_cost": 4,
            "root_port": 3,
            "root_interface_index": 103,
        }),
        "{switch}"
    );
    assert_eq!(switch["bridge_ports"][2]["bridge_port"], 3, "{switch}");
    assert_eq!(switch["bridge_ports"][2]["state"], "forwarding", "{switch}");
}

// Verifies: G-10 API-endpoints-joined-by-one-device API-forwarding-and-resolution-entries
/// A router at 127.0.0.1 whose resolution table resolves an IPv4 and an IPv6 address outside the
/// allowed ranges to one MAC address: the run queries the router alone, and the API lists the
/// router and the endpoint of that MAC address, which lists both addresses as resolved, each with
/// its MAC address and evidence, and neither among the addresses it holds.
#[test]
fn a_run_over_a_router_lists_the_addresses_it_resolves() {
    let mac = [0x00, 0x00, 0x5e, 0x00, 0x53, 0x30];
    let resolver = Resolver {
        physical: vec![
            (1, "192.0.2.30".parse().unwrap(), mac),
            (1, "2001:db8::30".parse().unwrap(), mac),
        ],
        media: Vec::new(),
    };
    let mut objects = switch(1, &[]).objects();
    objects.extend(resolver.objects());
    let address = "127.0.0.1:0".parse().unwrap();
    let agent = Agent::start(address, FAKE_COMMUNITY, objects).unwrap();
    let lab = Lab {
        port: agent.address().port(),
        agents: vec![agent],
    };
    let state = TempDir::new().unwrap();
    let api = Api::start(lab.collector(&state));
    api.define(&json!({ "ranges": ["127.0.0.1/32"], "hop_limit": 1 }));

    let id = api.start_run(&json!({ "scope": "lab" }));
    let status = api.completed(&id);

    assert_eq!(texts(&status["done"]), ["127.0.0.1"], "{status}");
    assert_eq!(status["failed"], json!([]), "{status}");
    let devices = api.list("devices");
    assert_eq!(devices.len(), 2, "{devices:?}");
    let endpoint = devices
        .iter()
        .find(|d| {
            d["identifiers"] == json!([{ "kind": "learned-mac", "value": "00:00:5e:00:53:30" }])
        })
        .unwrap_or_else(|| panic!("no endpoint: {devices:?}"));
    assert_eq!(endpoint["addresses"], json!([]), "{endpoint}");
    let resolved = endpoint["resolved"].as_array().unwrap();
    let listed: Vec<(&str, &str)> = resolved
        .iter()
        .map(|r| (r["address"].as_str().unwrap(), r["mac"].as_str().unwrap()))
        .collect();
    assert_eq!(
        listed,
        [
            ("192.0.2.30", "00:00:5e:00:53:30"),
            ("2001:db8::30", "00:00:5e:00:53:30"),
        ],
        "{endpoint}"
    );
    for r in resolved {
        assert_eq!(r["evidence"].as_array().unwrap().len(), 1, "{endpoint}");
    }
}

// Verifies: G-2
/// A run that starts from the first switch alone queries its neighbour, which lies in the allowed
/// ranges, in the same run, once; the neighbour's report of the first queries nothing more.
#[test]
fn a_neighbour_in_the_allowed_ranges_is_queried_in_the_same_run_once() {
    let lab = Lab::start(&[switch(2, &[3]), switch(3, &[2])]);
    let state = TempDir::new().unwrap();
    let api = Api::start(lab.collector(&state));
    api.define(&json!({ "ranges": ["127.0.0.2-127.0.0.3"], "hop_limit": 1 }));

    let id = api.start_run(&json!({ "scope": "lab", "start": ["127.0.0.2"] }));
    let status = api.completed(&id);

    assert_eq!(
        texts(&status["done"]),
        ["127.0.0.2", "127.0.0.3"],
        "{status}"
    );
    let first = lab.agents[0].requests();
    let second = lab.agents[1].requests();
    assert!(second > 0);
    // Each query of a switch sends the same requests, so a second query of the neighbour would
    // show as twice the requests of the first switch.
    assert_eq!(first, second, "the neighbour was queried more than once");
}

// Verifies: G-17
/// In a second run, one switch is silent: the link it had is stale, and its device is kept.
#[test]
fn a_silent_agent_leaves_its_links_stale_and_its_device_kept() {
    let lab = Lab::start(&[switch(2, &[3]), switch(3, &[2])]);
    let state = TempDir::new().unwrap();
    let api = Api::start(lab.collector(&state));
    api.define(&json!({ "ranges": ["127.0.0.2-127.0.0.3"], "hop_limit": 1 }));
    let first = api.start_run(&json!({ "scope": "lab" }));
    api.completed(&first);
    assert_eq!(api.list("links")[0]["state"], "confirmed");

    lab.agents[1].set_silent(true);
    let second = api.start_run(&json!({ "scope": "lab" }));
    let status = api.completed(&second);

    assert_eq!(texts(&status["done"]), ["127.0.0.2"], "{status}");
    let failed = status["failed"].as_array().unwrap();
    assert_eq!(failed.len(), 1, "{status}");
    assert_eq!(failed[0]["target"], "127.0.0.3");
    assert_eq!(failed[0]["fault"], "target");
    assert_eq!(api.list("devices").len(), 2);
    let links = api.list("links");
    assert_eq!(links.len(), 1, "{links:?}");
    assert_eq!(links[0]["state"], "stale", "{links:?}");
}

// Verifies: API-rest-on-axum-with-tokens Q-7
/// A reader may follow a run and may not start one.
#[test]
fn a_reader_who_starts_a_run_is_refused_with_403() {
    let lab = Lab::start(&[]);
    let state = TempDir::new().unwrap();
    let api = Api::start(lab.collector(&state));
    api.define(&json!({ "ranges": ["192.0.2.0/30"] }));
    let reader = api.app.create_token("reader", Role::Read).unwrap();
    let refused = api.send(
        "POST",
        "/api/v1/runs",
        reader.expose(),
        Some(&json!({ "scope": "lab" })),
    );
    assert_eq!(refused.status, 403, "{}", refused.body);
}

// Verifies: API-rest-on-axum-with-tokens
/// Start ranges of more than 65,536 addresses, a /16 of IPv4 or a /112 of IPv6, are refused with
/// their size and the limit; a scope not defined is refused too.
#[test]
fn start_ranges_over_the_limit_are_refused_with_their_size_and_the_limit() {
    let lab = Lab::start(&[]);
    let state = TempDir::new().unwrap();
    let api = Api::start(lab.collector(&state));
    api.define(&json!({ "ranges": ["192.0.2.0/30"] }));
    for (start, size) in [
        ("10.0.0.0/15", "131072"),
        ("2001:db8::/111", "131072"),
        ("10.0.0.0-10.1.0.0", "65537"),
    ] {
        let refused = api.send(
            "POST",
            "/api/v1/runs",
            &api.operator,
            Some(&json!({ "scope": "lab", "start": [start] })),
        );
        assert_eq!(refused.status, 422, "{start}: {}", refused.body);
        let message = refused.body["error"].as_str().unwrap();
        assert!(message.contains(size), "{start}: {message}");
        assert!(message.contains("65536"), "{start}: {message}");
    }
    for start in ["10.0.0.0/16", "2001:db8::/112"] {
        let defined = api.send(
            "PUT",
            "/api/v1/scopes/lab",
            &api.operator,
            Some(&json!({ "ranges": [start], "exclusions": [start] })),
        );
        assert_eq!(defined.status, 200, "{}", defined.body);
        let id = api.start_run(&json!({ "scope": "lab", "start": [start] }));
        api.completed(&id);
    }
    let unknown = api.send(
        "POST",
        "/api/v1/runs",
        &api.operator,
        Some(&json!({ "scope": "nowhere" })),
    );
    assert_eq!(unknown.status, 422, "{}", unknown.body);
}

// Verifies: G-1
/// A start range outside the allowed ranges of the scope, or in part outside, is refused with 422
/// naming it, and no run starts. A range lies within when every address of it lies in an allowed
/// range, also across allowed ranges that meet.
#[test]
fn start_ranges_outside_the_allowed_ranges_are_refused_with_the_range() {
    let reader = Scripted::new();
    reader.release();
    let api = scripted_api(&reader);
    api.define(&json!({ "ranges": ["192.0.2.0/24", "192.0.3.0-192.0.3.9"] }));
    for (start, named) in [
        ("198.51.100.0/24", "198.51.100.0-198.51.100.255"),
        ("192.0.3.0-192.0.3.10", "192.0.3.0-192.0.3.10"),
        ("192.0.1.255-192.0.2.1", "192.0.1.255-192.0.2.1"),
        ("2001:db8::1", "2001:db8::1"),
    ] {
        let refused = api.send(
            "POST",
            "/api/v1/runs",
            &api.operator,
            Some(&json!({ "scope": "lab", "start": ["192.0.2.2", start] })),
        );
        assert_eq!(refused.status, 422, "{start}: {}", refused.body);
        let message = refused.body["error"].as_str().unwrap();
        assert!(message.contains(named), "{start}: {message}");
        assert!(message.contains("lab"), "{start}: {message}");
    }

    let id = api.start_run(&json!({ "scope": "lab", "start": ["192.0.2.255-192.0.3.0"] }));
    let status = api.completed(&id);
    assert_eq!(
        texts(&status["done"]),
        ["192.0.2.255", "192.0.3.0"],
        "{status}"
    );
    let mut read: Vec<String> = reader.events.lock().unwrap().clone();
    read.sort();
    assert_eq!(
        read,
        [
            "end 192.0.2.255",
            "end 192.0.3.0",
            "read 192.0.2.255",
            "read 192.0.3.0"
        ],
        "a refused run read a target"
    );
}

/// A reader of the tests: each target answers, fails, or waits, as its last octet says.
struct Scripted {
    /// Whether the targets that wait may go on.
    released: Mutex<bool>,
    wake: Condvar,
    /// The communities each read was given, in order.
    communities: Mutex<Vec<String>>,
    /// How many reads are in flight.
    reading: AtomicUsize,
    /// What happened, in order: reads begun and ended, and discards.
    events: Mutex<Vec<String>>,
}

impl Scripted {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            released: Mutex::new(false),
            wake: Condvar::new(),
            communities: Mutex::new(Vec::new()),
            reading: AtomicUsize::new(0),
            events: Mutex::new(Vec::new()),
        })
    }

    fn release(&self) {
        *self.released.lock().unwrap() = true;
        self.wake.notify_all();
    }

    fn event(&self, event: String) {
        self.events.lock().unwrap().push(event);
    }
}

fn system(name: &str) -> Observation {
    Observation {
        subject: Vec::new(),
        kind: Some(Kind::of(kinds::SYSTEM.0, kinds::SYSTEM.1)),
        complete: true,
        payload: System {
            name: name.into(),
            ..System::default()
        }
        .encode_to_vec(),
        ..Observation::default()
    }
}

fn failure(target: &str, step: &str, reason: &str) -> Observation {
    Observation {
        subject: vec![Identifier::of(identifier::ADDRESS, target)],
        kind: Some(Kind::of(kinds::FAILURE.0, kinds::FAILURE.1)),
        complete: true,
        payload: Failure {
            target: target.into(),
            step: step.into(),
            reason: reason.into(),
            answered: false,
        }
        .encode_to_vec(),
        ..Observation::default()
    }
}

/// The reader the collector owns, sharing the script with the test.
struct Shared(Arc<Scripted>);

impl Reader for Shared {
    fn adapter(&self) -> &str {
        "scripted"
    }

    fn read(&self, target: IpAddr, credentials: &[Credential], _: &Pace<'_>) -> Vec<Observation> {
        let address = target.to_string();
        for credential in credentials {
            if let Credential::Community(secret) = credential {
                self.0
                    .communities
                    .lock()
                    .unwrap()
                    .push(secret.expose().to_owned());
            }
        }
        self.0.reading.fetch_add(1, Ordering::SeqCst);
        self.0.event(format!("read {address}"));
        let IpAddr::V4(v4) = target else {
            unreachable!()
        };
        let observations = match v4.octets()[3] {
            2 => {
                let mut answered = system("answers");
                answered.subject = vec![Identifier::of(identifier::ADDRESS, &address)];
                vec![answered]
            }
            3 => vec![failure(&address, "system", "no answer in 300 ms")],
            4 => vec![failure(
                &address,
                kinds::step::CLIENT,
                "the client did not open: the state directory is gone",
            )],
            _ => {
                let mut released = self.0.released.lock().unwrap();
                while !*released {
                    released = self.0.wake.wait(released).unwrap();
                }
                Vec::new()
            }
        };
        self.0.event(format!("end {address}"));
        self.0.reading.fetch_sub(1, Ordering::SeqCst);
        observations
    }

    fn discard(&self) {
        self.0.event("discard".into());
    }
}

fn scripted_api(reader: &Arc<Scripted>) -> Api {
    let collector = Collector::new("c1", Shared(reader.clone()), Rates::default());
    Api::start(Arc::new(collector))
}

// Verifies: G-1
/// While a run is in progress, its status names the targets done, open, and failed; a failure of
/// the server is told apart from one of the target.
#[test]
fn the_status_of_a_run_in_progress_names_its_targets_done_open_and_failed() {
    let reader = Scripted::new();
    let api = scripted_api(&reader);
    api.define(&json!({ "ranges": ["127.0.0.2-127.0.0.5"] }));

    let id = api.start_run(&json!({ "scope": "lab" }));
    let status = api.wait(&id, |s| {
        s["done"].as_array().unwrap().len() == 1 && s["failed"].as_array().unwrap().len() == 2
    });
    assert_eq!(status["state"], "running", "{status}");
    assert_eq!(texts(&status["done"]), ["127.0.0.2"], "{status}");
    assert_eq!(texts(&status["open"]), ["127.0.0.5"], "{status}");
    let failed: Vec<_> = status["failed"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| (f["target"].as_str().unwrap(), f["fault"].as_str().unwrap()))
        .collect();
    assert!(failed.contains(&("127.0.0.3", "target")), "{status}");
    assert!(failed.contains(&("127.0.0.4", "server")), "{status}");

    reader.release();
    let status = api.completed(&id);
    assert_eq!(
        texts(&status["done"]),
        ["127.0.0.2", "127.0.0.5"],
        "{status}"
    );
    assert_eq!(status["open"], json!([]), "{status}");
}

// Verifies: SEC-credentials-sealed-in-sqlite API-subject-data-ends-after-absence
/// A query whose client did not open is a fault of the server: the run goes on, and nothing of it
/// is stored, so the target does not count as silent.
#[test]
fn a_client_that_did_not_open_is_no_silence_of_the_target() {
    let reader = Scripted::new();
    reader.release();
    let api = scripted_api(&reader);
    api.define(&json!({ "ranges": ["127.0.0.4"] }));
    let id = api.start_run(&json!({ "scope": "lab" }));
    let status = api.completed(&id);
    assert_eq!(status["failed"][0]["fault"], "server", "{status}");
    assert_eq!(status["failed"][0]["step"], kinds::step::CLIENT, "{status}");
    let stored = api
        .app
        .core()
        .devices(
            &core_app::DeviceFilter::default(),
            core_app::Page::default(),
        )
        .unwrap();
    assert_eq!(stored.total, 0, "the failure of the server was stored");
}

// Verifies: SEC-credentials-sealed-in-sqlite Q-1
/// A credential replaced while a job holds the one it opened before: the replacement waits until
/// the job's read ends, then commits and discards, so no client opened with the old credential
/// outlives it, and the next job opens the new one.
#[test]
fn a_replacement_while_a_job_holds_its_credentials_discards_after_the_job() {
    let reader = Scripted::new();
    let api = scripted_api(&reader);
    api.define(&json!({ "ranges": ["127.0.0.5"] }));
    let first = api.start_run(&json!({ "scope": "lab" }));
    let deadline = Instant::now() + Duration::from_secs(10);
    while reader.reading.load(Ordering::SeqCst) == 0 {
        assert!(Instant::now() < deadline, "the job did not begin");
        std::thread::sleep(Duration::from_millis(5));
    }

    let keyring = api.app.keyring();
    std::thread::scope(|scope| {
        let replaced = scope.spawn(|| {
            keyring
                .replace_credential(
                    "lab-v2c",
                    "lab",
                    &Credential::Community(Secret::new(FAKE_ROTATED)),
                )
                .unwrap();
        });
        std::thread::sleep(Duration::from_millis(200));
        assert!(
            !replaced.is_finished(),
            "the discard did not wait for the job"
        );
        reader.release();
    });
    api.completed(&first);
    let events = reader.events.lock().unwrap().clone();
    assert_eq!(events, ["read 127.0.0.5", "end 127.0.0.5", "discard"]);

    let second = api.start_run(&json!({ "scope": "lab" }));
    api.completed(&second);
    let communities = reader.communities.lock().unwrap().clone();
    assert_eq!(communities, [FAKE_COMMUNITY, FAKE_ROTATED]);
}

// Verifies: SEC-credentials-sealed-in-sqlite Q-1
/// A credential of the scope that does not open is shown in the failures of the run by its name
/// and scope alone; the jobs go out with the others.
#[test]
fn a_credential_that_does_not_open_is_named_in_the_failures_of_the_run() {
    let dir = TempDir::new().unwrap();
    let key = dir.path().join("scout.key");
    app::create_key(&key).unwrap();
    let config = Config::new(dir.path().join("scout.db"), key);
    {
        let app = App::open(&config, common::idle()).unwrap();
        app.keyring()
            .add_credential(
                "lab-v2c",
                "lab",
                &Credential::Community(Secret::new(FAKE_COMMUNITY)),
            )
            .unwrap();
    }
    // Another key seals the second credential: it does not open under the server's key.
    {
        let other = dir.path().join("other.key");
        app::create_key(&other).unwrap();
        let foreign = adapter_sqlite::SqliteRepository::open(
            &config.database,
            Arc::new(adapter_sqlite::SystemClock),
        )
        .unwrap();
        let sealed = core_app::SealedCredential {
            entry: core_app::CredentialEntry {
                name: "lab-foreign".into(),
                scope: "lab".into(),
                kind: core_app::CredentialKind::Community,
                user: None,
            },
            sealed: vec![0; 64],
        };
        assert!(core_app::CredentialStore::add_sealed(&foreign, &sealed).unwrap());
    }
    let reader = Scripted::new();
    reader.release();
    let collector = Arc::new(Collector::new(
        "c1",
        Shared(reader.clone()),
        Rates::default(),
    ));
    let app = App::open(&config, Parts::new(collector)).unwrap();
    app.core()
        .define_scope(&core_model::Scope {
            ranges: vec![
                core_model::AddressRange::new(
                    "127.0.0.2".parse().unwrap(),
                    "127.0.0.2".parse().unwrap(),
                )
                .unwrap(),
            ],
            ..core_model::Scope::named(core_model::Name::new("lab").unwrap())
        })
        .unwrap();
    let runs = app.services().runs;
    let started = runs.start("lab", None).unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    let status = loop {
        let status = runs.status(&started.id).unwrap();
        if status.completed {
            break status;
        }
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(10));
    };
    assert_eq!(
        status.unopened,
        [("lab-foreign".to_owned(), "lab".to_owned())]
    );
    assert_eq!(status.done, ["127.0.0.2"]);
    assert_eq!(*reader.communities.lock().unwrap(), [FAKE_COMMUNITY]);
}

// Verifies: SEC-credentials-sealed-in-sqlite Q-1
/// A credential deleted while a job holds it and its dispatch has not ended: the deletion does not
/// commit until the dispatch ends, so no dispatch goes out with a credential whose deletion
/// committed; it is answered after the discard.
#[test]
fn a_deletion_while_a_job_holds_its_credential_commits_after_the_dispatch_ends() {
    let reader = Scripted::new();
    let api = scripted_api(&reader);
    api.define(&json!({ "ranges": ["127.0.0.5"] }));
    let id = api.start_run(&json!({ "scope": "lab" }));
    let deadline = Instant::now() + Duration::from_secs(10);
    while reader.reading.load(Ordering::SeqCst) == 0 {
        assert!(Instant::now() < deadline, "the job did not begin");
        std::thread::sleep(Duration::from_millis(5));
    }

    let keyring = api.app.keyring();
    // The reader is released before any assertion, so a failing one does not leave the scope
    // waiting for a deletion that waits for the job.
    let listed = std::thread::scope(|scope| {
        let deleted = scope.spawn(|| keyring.delete_credential("lab-v2c").unwrap());
        std::thread::sleep(Duration::from_millis(200));
        let waited = !deleted.is_finished();
        let listed: Vec<_> = keyring
            .credentials()
            .unwrap()
            .into_iter()
            .map(|entry| entry.name)
            .collect();
        reader.release();
        assert!(waited, "the deletion did not wait");
        listed
    });
    assert_eq!(
        listed,
        ["lab-v2c"],
        "the deletion committed during the dispatch"
    );
    api.completed(&id);
    assert!(keyring.credentials().unwrap().is_empty());
    let events = reader.events.lock().unwrap().clone();
    assert_eq!(events, ["read 127.0.0.5", "end 127.0.0.5", "discard"]);
}

// Verifies: SEC-credentials-sealed-in-sqlite
/// A replacement and a deletion while no job runs are answered as before, each with one discard;
/// one of a name no credential has is refused without a discard; the gate is free after them, and
/// a run dispatches with what is stored.
#[test]
fn a_change_while_no_job_runs_is_answered_as_before_and_frees_the_gate() {
    let reader = Scripted::new();
    reader.release();
    let api = scripted_api(&reader);
    api.define(&json!({ "ranges": ["127.0.0.2"] }));
    let keyring = api.app.keyring();
    let rotated = Credential::Community(Secret::new(FAKE_ROTATED));

    let entry = keyring
        .replace_credential("lab-v2c", "lab", &rotated)
        .unwrap();
    assert_eq!(entry.name, "lab-v2c");
    assert_eq!(entry.scope, "lab");
    assert_eq!(
        keyring.replace_credential("nowhere", "lab", &rotated).err(),
        Some(core_app::CredentialError::Unknown)
    );
    assert_eq!(
        keyring.delete_credential("nowhere").err(),
        Some(core_app::CredentialError::Unknown)
    );
    let id = api.start_run(&json!({ "scope": "lab" }));
    api.completed(&id);
    keyring.delete_credential("lab-v2c").unwrap();
    let second = api.start_run(&json!({ "scope": "lab" }));
    api.completed(&second);

    let events = reader.events.lock().unwrap().clone();
    assert_eq!(
        events,
        [
            "discard",
            "read 127.0.0.2",
            "end 127.0.0.2",
            "discard",
            "read 127.0.0.2",
            "end 127.0.0.2"
        ]
    );
    assert_eq!(*reader.communities.lock().unwrap(), [FAKE_ROTATED]);
}

// Verifies: G-9 G-10 API-forwarding-and-resolution-entries API-endpoints-joined-by-one-device
// Verifies: ARC-forwarding-links-only-beyond-doubt
/// The network of the simulator binary, four devices in a ring with two endpoints each, served to
/// a run: the API lists the 8 endpoints, each with one link in the state derived at an access
/// port of its switch and with its resolved address, and no link in the state derived between two
/// devices of the ring, which LLDP reports.
#[test]
fn a_run_over_the_network_derives_its_endpoints() {
    // From 127.0.0.2 on, as `Lab::start`: the port is chosen where every lab binds first.
    let network = simulator::network(4, Ipv4Addr::new(127, 0, 0, 2), 5, 2).unwrap();
    let mut agents = Vec::new();
    let mut port = 0;
    for (address, objects) in network.objects() {
        let at = SocketAddr::new(IpAddr::V4(address), port);
        let agent = Agent::start(at, FAKE_COMMUNITY, objects).unwrap();
        port = agent.address().port();
        agents.push(agent);
    }
    let lab = Lab { agents, port };
    let state = TempDir::new().unwrap();
    let api = Api::start(lab.collector(&state));
    api.define(&json!({ "ranges": ["127.0.0.2-127.0.0.5"], "hop_limit": 1 }));

    let id = api.start_run(&json!({ "scope": "lab" }));
    let status = api.completed(&id);

    assert_eq!(texts(&status["done"]).len(), 4, "{status}");
    assert_eq!(status["failed"], json!([]), "{status}");
    let devices = api.list("devices");
    let learned = |d: &Value| -> Option<String> {
        match d["identifiers"].as_array().unwrap().as_slice() {
            [only] if only["kind"] == "learned-mac" => Some(only["value"].as_str()?.to_owned()),
            _ => None,
        }
    };
    let endpoints: Vec<&Value> = devices.iter().filter(|d| learned(d).is_some()).collect();
    assert_eq!(endpoints.len(), 8, "{devices:#?}");
    assert_eq!(devices.len(), 12, "{devices:#?}");
    for endpoint in &endpoints {
        let resolved = endpoint["resolved"].as_array().unwrap();
        assert_eq!(resolved.len(), 1, "{endpoint}");
        assert_eq!(resolved[0]["mac"].as_str(), learned(endpoint).as_deref());
        let address = resolved[0]["address"].as_str().unwrap();
        assert!(address.parse::<Ipv4Addr>().is_ok(), "{endpoint}");
    }
    let id_of = |d: &&Value| d["id"].as_str().unwrap().to_owned();
    let endpoint_ids: Vec<String> = endpoints.iter().map(id_of).collect();
    let links = api.list("links");
    let derived: Vec<&Value> = links.iter().filter(|l| l["state"] == "derived").collect();
    assert_eq!(derived.len(), 8, "{links:#?}");
    assert_eq!(links.len() - derived.len(), 4, "{links:#?}");
    let mut linked = Vec::new();
    let mut access_ports = Vec::new();
    for link in derived {
        let ends = link["ends"].as_array().unwrap();
        let (switch, endpoint): (Vec<&Value>, Vec<&Value>) = ends
            .iter()
            .partition(|end| !endpoint_ids.contains(&end["device"].as_str().unwrap().to_owned()));
        assert_eq!((switch.len(), endpoint.len()), (1, 1), "{link:#}");
        assert_eq!(endpoint[0]["port"]["name"], "", "{link:#}");
        let name = switch[0]["port"]["name"].as_str().unwrap();
        assert!(!["ge1", "ge2"].contains(&name), "a ring port: {link:#}");
        assert!(switch[0]["port"]["interface"].is_u64(), "{link:#}");
        linked.push(endpoint[0]["device"].as_str().unwrap().to_owned());
        access_ports.push((
            switch[0]["device"].as_str().unwrap().to_owned(),
            name.to_owned(),
        ));
    }
    linked.sort();
    let mut expected = endpoint_ids.clone();
    expected.sort();
    assert_eq!(linked, expected, "each endpoint has one derived link");
    access_ports.sort();
    access_ports.dedup();
    assert_eq!(
        access_ports.len(),
        8,
        "each endpoint at an access port of its own"
    );
}
