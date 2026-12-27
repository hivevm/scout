//! The endpoints of the inventory, through its deriver: a MAC address that a switch learned and no
//! device holds founds a device of its own, known by its `learned-mac`
//! (API-endpoints-by-learned-mac). The MAC addresses are those of RFC 7042 for documentation, and
//! the multicast, broadcast, and virtual router addresses that name no device.

use core_app::{DeriveInput, Derived, Deriver};
use core_model::schema::discovery::reachable::v1::Reachable;
use core_model::schema::topology::forwarding::v1::Forwarding;
use core_model::{Device, Identifier, Kind, Observation, Source};
use mod_inventory::Inventory;
use prost::Message;

const SWITCH: &str = "192.0.2.10";
const OTHER_SWITCH: &str = "192.0.2.11";

/// An observation of the switch at the address in the run, at the time, with the payload.
fn of_switch(
    switch: &str,
    (id, run, at_ms): (&str, &str, i64),
    kind: (&str, u32),
    payload: Vec<u8>,
) -> Observation {
    Observation {
        id: id.into(),
        source: Some(Source {
            collector: "c1".into(),
            adapter: "test".into(),
            run: run.into(),
        }),
        observed_at_ms: at_ms,
        scope: "lab".into(),
        subject: vec![Identifier::of("address", switch)],
        kind: Some(Kind::of(kind.0, kind.1)),
        complete: true,
        payload,
    }
}

/// The query of the switch in a run: it answered, and its forwarding table, read to its end, holds
/// a learned entry of each MAC address given, at bridge port 1.
fn query(run: &str, at_ms: i64, macs: &[&str]) -> Vec<Observation> {
    query_of(SWITCH, run, at_ms, macs)
}

/// The query of the switch at the address, as [`query`] makes it.
fn query_of(switch: &str, run: &str, at_ms: i64, macs: &[&str]) -> Vec<Observation> {
    let reachable = Reachable {
        address: switch.into(),
    };
    let mut observations = vec![of_switch(
        switch,
        (&format!("{run}/{switch}/reachable"), run, at_ms),
        ("discovery.reachable", 1),
        reachable.encode_to_vec(),
    )];
    for (n, mac) in macs.iter().enumerate() {
        let entry = Forwarding {
            mac: (*mac).into(),
            interface_index: 1,
            bridge_port: 1,
            vlan: 0,
            status: "learned".into(),
        };
        let id = if switch == SWITCH {
            format!("{run}/forwarding/{n}")
        } else {
            format!("{run}/{switch}/forwarding/{n}")
        };
        observations.push(of_switch(
            switch,
            (&id, run, at_ms),
            ("topology.forwarding", 1),
            entry.encode_to_vec(),
        ));
    }
    observations
}

fn derive_after(earlier: &[Device], observations: Vec<Observation>) -> Vec<Device> {
    Inventory
        .derive(&DeriveInput {
            scope: "lab".into(),
            observations,
            earlier: Derived {
                devices: earlier.to_vec(),
                ..Derived::default()
            },
            ..DeriveInput::default()
        })
        .devices
}

/// The devices known by a `learned-mac`, each by its identifier, its identifiers, and its evidence.
fn endpoints(devices: &[Device]) -> Vec<(String, Vec<Identifier>, Vec<String>)> {
    devices
        .iter()
        .filter(|d| d.identifiers.iter().any(|i| i.kind == "learned-mac"))
        .map(|d| (d.id.0.clone(), d.identifiers.clone(), d.evidence.clone()))
        .collect()
}

fn learned_mac(mac: &str) -> Vec<Identifier> {
    vec![Identifier::of("learned-mac", mac)]
}

// Verifies: API-endpoints-by-learned-mac G-5
#[test]
fn a_learned_mac_address_no_device_holds_founds_an_endpoint() {
    let devices = derive_after(&[], query("r1", 1_000, &["00:00:5e:00:53:01"]));
    assert_eq!(
        endpoints(&devices),
        [(
            "lab/learned-mac=00:00:5e:00:53:01".into(),
            learned_mac("00:00:5e:00:53:01"),
            vec!["r1/forwarding/0".into()],
        )],
        "{devices:#?}"
    );
    let endpoint = devices
        .iter()
        .find(|d| d.id.0 == "lab/learned-mac=00:00:5e:00:53:01")
        .unwrap();
    assert_eq!(endpoint.first_seen_ms, 1_000);
    assert!(endpoint.addresses.is_empty(), "{endpoint:#?}");
    // The switch stays a device of its own.
    assert_eq!(devices.len(), 2, "{devices:#?}");
}

// Verifies: API-endpoints-by-learned-mac G-5
#[test]
fn the_same_learned_mac_address_in_a_later_run_stays_one_endpoint() {
    let first = query("r1", 1_000, &["00:00:5e:00:53:01"]);
    let earlier = derive_after(&[], first.clone());
    // The second run's table, read to its end, holds the entry again and one more: it replaces the
    // first run's list.
    let second = query("r2", 2_000, &["00:00:5e:00:53:01", "00:00:5e:00:53:02"]);
    let stored: Vec<Observation> = first.into_iter().chain(second.clone()).collect();
    let devices = derive_after(&earlier, stored);
    let ids = |devices: &[Device]| -> Vec<String> {
        endpoints(devices).into_iter().map(|(id, ..)| id).collect()
    };
    assert_eq!(
        ids(&devices),
        [
            "lab/learned-mac=00:00:5e:00:53:01",
            "lab/learned-mac=00:00:5e:00:53:02",
        ],
        "{devices:#?}"
    );
    let endpoint = &devices
        .iter()
        .find(|d| d.id.0 == "lab/learned-mac=00:00:5e:00:53:01")
        .unwrap();
    assert_eq!(endpoint.evidence, ["r2/forwarding/0"], "{endpoint:#?}");
    assert_eq!(endpoint.first_seen_ms, 1_000, "{endpoint:#?}");
    // With the first run's observations pruned, the endpoint still keeps its identifier.
    let pruned = derive_after(&devices, second);
    assert_eq!(ids(&pruned), ids(&devices), "{pruned:#?}");

    // Another switch learns the MAC address in a later run, while the first switch's list stays in
    // force: the two sightings are one endpoint, on the evidence of both.
    let first = query("r1", 1_000, &["00:00:5e:00:53:01"]);
    let other = query_of(OTHER_SWITCH, "r2", 2_000, &["00:00:5e:00:53:01"]);
    let both = derive_after(&[], first.into_iter().chain(other).collect());
    assert_eq!(
        endpoints(&both),
        [(
            "lab/learned-mac=00:00:5e:00:53:01".into(),
            learned_mac("00:00:5e:00:53:01"),
            vec![
                "r1/forwarding/0".into(),
                "r2/192.0.2.11/forwarding/0".into(),
            ],
        )],
        "{both:#?}"
    );
}

// Verifies: API-endpoints-by-learned-mac G-5
#[test]
fn a_group_or_virtual_router_mac_address_founds_no_endpoint() {
    let named_none = [
        "01:00:5e:00:00:01",
        "ff:ff:ff:ff:ff:ff",
        "00:00:5e:00:01:01",
        "00:00:00:00:00:00",
        "",
    ];
    let devices = derive_after(&[], query("r1", 1_000, &named_none));
    assert_eq!(endpoints(&devices), [], "{devices:#?}");
    assert_eq!(devices.len(), 1, "{devices:#?}");
}

// Verifies: API-endpoints-by-learned-mac G-5
#[test]
fn the_endpoints_of_the_same_entries_get_the_same_identifiers() {
    let observations = query("r1", 1_000, &["00:00:5e:00:53:02", "00:00:5e:00:53:01"]);
    let once = derive_after(&[], observations.clone());
    let twice = derive_after(&[], observations);
    assert_eq!(endpoints(&once), endpoints(&twice));
    assert_eq!(endpoints(&once).len(), 2, "{once:#?}");
}
