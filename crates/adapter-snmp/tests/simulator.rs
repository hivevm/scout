//! The agents of the simulator, which other crates reach an SNMP agent through
//! (API-proto-snmp-on-the-release §1), queried by the adapter itself at the scan dispatch port.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::time::Duration;

use adapter_snmp::simulator::Aggregates;
use adapter_snmp::simulator::SpanningTree;
use adapter_snmp::simulator::Vlans;
use adapter_snmp::simulator::{Agent, Device, Neighbour, Resolver};
use adapter_snmp::simulator::{Bridge, Members, Value};
use adapter_snmp::{Settings, Snmp};
use collector::{Collector, Rates};
use core_app::ScanDispatch;
use core_model::schema::collect::failure::v1::Failure;
use core_model::schema::inventory::aggregate_port::v1::AggregatePort;
use core_model::schema::inventory::bridge_port::v1::BridgePort;
use core_model::schema::inventory::spanning_tree::v1::SpanningTree as Tree;
use core_model::schema::inventory::system::v1::System;
use core_model::schema::inventory::vlan::v1::Vlan;
use core_model::schema::net::resolution::v1::Resolution;
use core_model::schema::topology::neighbor::v1::Neighbor;
use core_model::{Batch, Credential, Job, Kind, Observation, Secret, kinds};
use prost::Message;

const FAKE_COMMUNITY: &str = "fake-community-simulator";

fn device() -> Device {
    Device {
        name: "sim-1".into(),
        engine_id: b"\x80\x00\x1f\x88\x04sim-1".to_vec(),
        interfaces: vec![(1, "ge1".into()), (2, "ge2".into())],
        neighbours: vec![Neighbour {
            local_port: 2,
            port: "ge1".into(),
            name: "sim-2".into(),
            address: Ipv4Addr::new(127, 0, 0, 3),
        }],
    }
}

fn query(agent: &Agent, community: &str) -> Batch {
    let state = tempfile::tempdir().unwrap();
    let mut settings = Settings::new(state.path().to_path_buf());
    settings.port = agent.address().port();
    settings.timeout = Duration::from_millis(300);
    settings.retries = 0;
    let collector = Collector::new("c1", Snmp::open(settings).unwrap(), Rates::default());
    let job = Job {
        run: "r1".into(),
        scope: "lab".into(),
        target: agent.address().ip().to_string(),
        hop: 0,
    };
    collector.dispatch(&job, &[Credential::Community(Secret::new(community))])
}

fn of_kind<M: Message + Default>(batch: &Batch, kind: (&str, u32)) -> Vec<M> {
    batch
        .observations
        .iter()
        .filter(|o| o.kind == Some(Kind::of(kind.0, kind.1)))
        .map(|o| M::decode(o.payload.as_slice()).unwrap())
        .collect()
}

// Verifies: API-proto-snmp-on-the-release
#[test]
fn the_adapter_reads_a_simulated_device_and_its_lldp_neighbour() {
    let address: SocketAddr = "127.0.0.2:0".parse().unwrap();
    let agent = Agent::start(address, FAKE_COMMUNITY, device().objects()).unwrap();
    let batch = query(&agent, FAKE_COMMUNITY);

    let failures: Vec<Failure> = of_kind(&batch, kinds::FAILURE);
    assert_eq!(failures.len(), 1, "{failures:?}");
    assert!(failures[0].step.is_empty(), "{failures:?}");
    let system: Vec<System> = of_kind(&batch, kinds::SYSTEM);
    assert_eq!(system[0].name, "sim-1");
    let subject = &batch.observations[0].subject;
    assert!(
        subject
            .iter()
            .any(|i| i.kind == kinds::identifier::ENGINE_ID),
        "{subject:?}"
    );
    let neighbours: Vec<Neighbor> = of_kind(&batch, kinds::NEIGHBOR);
    let lldp: Vec<_> = neighbours.iter().filter(|n| n.name == "sim-2").collect();
    assert_eq!(lldp.len(), 1, "{neighbours:?}");
    assert_eq!(lldp[0].management_addresses, ["127.0.0.3"]);
    assert_eq!(lldp[0].local_port.as_ref().unwrap().id, "ge2");
    assert_eq!(lldp[0].port.as_ref().unwrap().id, "ge1");
    assert!(agent.requests() > 0);
}

// Verifies: API-proto-snmp-on-the-release
#[test]
fn a_silent_agent_or_another_community_is_not_answered() {
    let address: SocketAddr = "127.0.0.2:0".parse().unwrap();
    let agent = Agent::start(address, FAKE_COMMUNITY, device().objects()).unwrap();
    let other = query(&agent, "fake-community-other");
    let failures: Vec<Failure> = of_kind(&other, kinds::FAILURE);
    assert!(!failures[0].answered, "{failures:?}");

    agent.set_silent(true);
    let seen = agent.requests();
    let silent = query(&agent, FAKE_COMMUNITY);
    let failures: Vec<Failure> = of_kind(&silent, kinds::FAILURE);
    assert!(!failures[0].answered, "{failures:?}");
    assert!(agent.requests() > seen);
}

/// The simulator is the oracle of the tests that query it: a constant of the adapter's `mib` that
/// it took its identifiers from would pass them however wrong it is.
#[test]
fn the_simulator_names_no_item_of_the_adapters_mib() {
    let source = include_str!("../src/simulator.rs");
    for line in source.lines().filter(|l| !l.trim_start().starts_with("//")) {
        assert!(
            !line.contains("mib::") && !line.contains("crate::mib"),
            "the simulator names the adapter's mib: {line}"
        );
    }
}

#[test]
fn of_kind_leaves_an_observation_of_another_version_out() {
    let system = System {
        name: "sim-1".into(),
        ..System::default()
    };
    let observation = |version| Observation {
        kind: Some(Kind::of(kinds::SYSTEM.0, version)),
        payload: system.encode_to_vec(),
        ..Observation::default()
    };
    let batch = Batch {
        observations: vec![observation(kinds::SYSTEM.1 + 1)],
    };
    assert!(of_kind::<System>(&batch, kinds::SYSTEM).is_empty());
    let batch = Batch {
        observations: vec![observation(kinds::SYSTEM.1)],
    };
    assert_eq!(of_kind::<System>(&batch, kinds::SYSTEM), [system]);
}

// Verifies: API-bridge-and-resolution-entries G-10
#[test]
fn the_agents_serve_both_resolution_tables() {
    // `2001:db8::37` of RFC 3849 alone in the physical table, so that the media table is read
    // too; the MAC address is of RFC 7042.
    let mac = [0x00, 0x00, 0x5e, 0x00, 0x53, 0x37];
    let ipv6 = IpAddr::V6(Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 0x37));
    let resolver = Resolver {
        physical: vec![(2, ipv6, mac)],
        media: vec![(2, Ipv4Addr::new(192, 0, 2, 37), mac)],
    };
    let mut objects = device().objects();
    objects.extend(resolver.objects());
    let address: SocketAddr = "127.0.0.2:0".parse().unwrap();
    let agent = Agent::start(address, FAKE_COMMUNITY, objects).unwrap();
    let batch = query(&agent, FAKE_COMMUNITY);
    let entry = |address: &str| Resolution {
        address: address.into(),
        mac: "00:00:5e:00:53:37".into(),
        interface_index: 2,
        r#type: "dynamic".into(),
    };
    let entries: Vec<Resolution> = of_kind(&batch, kinds::RESOLUTION);
    assert_eq!(entries, [entry("2001:db8::37"), entry("192.0.2.37")]);
}

// Verifies: API-bridge-and-resolution-entries G-11
#[test]
fn the_agents_serve_the_vlan_tables() {
    let vlans = Vlans {
        named: vec![(10, "alpha".into()), (20, "beta".into())],
        current: vec![(10, 2), (20, 3)],
    };
    let mut objects = device().objects();
    objects.extend(vlans.objects());
    let address: SocketAddr = "127.0.0.2:0".parse().unwrap();
    let agent = Agent::start(address, FAKE_COMMUNITY, objects).unwrap();
    let batch = query(&agent, FAKE_COMMUNITY);
    let vlan = |number: u32, name: &str, status: &str| Vlan {
        vlan: number,
        name: name.into(),
        status: status.into(),
    };
    let listed: Vec<Vlan> = of_kind(&batch, kinds::VLAN);
    assert_eq!(
        listed,
        [vlan(10, "alpha", "permanent"), vlan(20, "beta", "dynamic")]
    );
}

// Verifies: API-bridge-and-resolution-entries G-11
#[test]
fn the_agents_serve_the_port_lists_of_both_vlan_tables_and_the_pvids() {
    let vlans = Vlans {
        named: vec![
            (10, "alpha".into()),
            (20, "beta".into()),
            (30, "gamma".into()),
        ],
        current: vec![(10, 2), (20, 2), (30, 2)],
    };
    let members = Members {
        // The ports of a list in any order, and a port 0 that names no bit.
        current: vec![(10, vec![1, 2], vec![1, 2]), (20, vec![9, 2], Vec::new())],
        configured: vec![(30, vec![0, 1], Vec::new())],
        pvids: vec![(1, 10), (2, 10)],
    };
    let bridge = Bridge {
        ports: vec![(1, 1), (2, 2)],
        learned: Vec::new(),
    };
    let mut objects = device().objects();
    objects.extend(vlans.objects());
    objects.extend(members.objects());
    objects.extend(bridge.objects());
    let address: SocketAddr = "127.0.0.2:0".parse().unwrap();
    let agent = Agent::start(address, FAKE_COMMUNITY, objects).unwrap();
    let batch = query(&agent, FAKE_COMMUNITY);
    let port =
        |number: u32, interface_index: u32, tagged: &[u32], untagged: &[u32], pvid| BridgePort {
            bridge_port: number,
            interface_index,
            tagged: tagged.to_vec(),
            untagged: untagged.to_vec(),
            native_vlan: pvid,
            state: String::new(),
        };
    let listed: Vec<BridgePort> = of_kind(&batch, kinds::BRIDGE_PORT);
    assert_eq!(
        listed,
        [
            port(1, 1, &[30], &[10], 10),
            port(2, 2, &[20], &[10], 10),
            port(9, 0, &[20], &[], 0),
        ]
    );
    // A list is as long as its last port needs, and grows across octets: bridge port 1 is the
    // first bit of the first octet of `dot1qVlanCurrentEgressPorts`
    // (`{ dot1qVlanCurrentEntry 4 }`), and bridge port 17 the first bit of the third.
    let members = Members {
        current: vec![(40, vec![1, 17], Vec::new())],
        ..Members::default()
    };
    let egress = [1, 3, 6, 1, 2, 1, 17, 7, 1, 4, 2, 1, 4, 0, 40];
    assert_eq!(
        members.objects().get(egress.as_slice()),
        Some(&Value::Octets(vec![0x80, 0, 0x80]))
    );
}

// Verifies: API-bridge-and-resolution-entries G-11
#[test]
fn the_agents_serve_the_aggregate_port_table_and_else_the_stack_table() {
    let partner = [0x00, 0x00, 0x5e, 0x00, 0x53, 0x01];
    let port = |interface_index: u32, aggregate_index: u32, partner_system: &str| AggregatePort {
        interface_index,
        aggregate_index,
        partner_system: partner_system.into(),
    };
    let listed = |aggregates: &Aggregates| {
        let mut objects = device().objects();
        objects.extend(aggregates.objects());
        let address: SocketAddr = "127.0.0.2:0".parse().unwrap();
        let agent = Agent::start(address, FAKE_COMMUNITY, objects).unwrap();
        let batch = query(&agent, FAKE_COMMUNITY);
        of_kind::<AggregatePort>(&batch, kinds::AGGREGATE_PORT)
    };
    let attached = Aggregates {
        ports: vec![(1, 100, partner), (2, 100, partner)],
        interfaces: Vec::new(),
        stack: Vec::new(),
    };
    let system = "00:00:5e:00:53:01";
    assert_eq!(
        listed(&attached),
        [port(1, 100, system), port(2, 100, system)]
    );
    let stacked = Aggregates {
        ports: Vec::new(),
        interfaces: vec![100],
        stack: vec![(100, 1), (100, 2), (0, 100)],
    };
    assert_eq!(listed(&stacked), [port(1, 100, ""), port(2, 100, "")]);
}

// Verifies: API-bridge-and-resolution-entries G-11
#[test]
fn the_agents_serve_the_spanning_tree_group_its_version_and_its_port_table() {
    let tree = SpanningTree {
        priority: 32_768,
        root: vec![0x10, 0x00, 0x00, 0x00, 0x5e, 0x00, 0x53, 0x01],
        root_cost: 4,
        root_port: 2,
        version: Some(2),
        states: vec![(1, 2), (2, 5)],
    };
    let bridge = Bridge {
        ports: vec![(1, 101), (2, 102)],
        learned: Vec::new(),
    };
    let mut objects = device().objects();
    objects.extend(bridge.objects());
    objects.extend(tree.objects());
    let address: SocketAddr = "127.0.0.2:0".parse().unwrap();
    let agent = Agent::start(address, FAKE_COMMUNITY, objects).unwrap();
    let batch = query(&agent, FAKE_COMMUNITY);
    let trees: Vec<Tree> = of_kind(&batch, kinds::SPANNING_TREE);
    assert_eq!(
        trees,
        [Tree {
            version: "rapid".into(),
            priority: 32_768,
            root_priority: 4_096,
            root_mac: "00:00:5e:00:53:01".into(),
            root_cost: 4,
            root_port: 2,
            root_interface_index: 102,
        }]
    );
    let ports: Vec<BridgePort> = of_kind(&batch, kinds::BRIDGE_PORT);
    let states: Vec<_> = ports
        .iter()
        .map(|p| (p.bridge_port, p.state.as_str()))
        .collect();
    assert_eq!(states, [(1, "blocking"), (2, "forwarding")]);
}
