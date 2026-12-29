//! The links of the topology, through its derivation, fed with generated observations and the
//! devices of the inventory: the cases T1–T9, which decide when reports give a confirmed or a
//! one-sided link, one link of two protocols, a placeholder, a conflict, a shared port, a stale
//! link, or a loop hint, and which neighbour table replaces the one before; R2–R5 of the Zyxel
//! GS1915-26HPv2, with made-up port names and from its recording; and the links set by hand
//! (ARC-hand-set-links-are-corrections).

use core_app::{DeriveInput, Deriver};
use core_model::kinds::{self, identifier, port_id};
use core_model::schema::collect::failure::v1::Failure;
use core_model::schema::discovery::reachable::v1::Reachable;
use core_model::schema::inventory::correction::v1::{Correction, correction::Action};
use core_model::schema::inventory::interface::v1::Interface;
use core_model::schema::topology::correction::v1::{
    Correction as LinkCorrection, End as HandEnd, Port as HandPort,
    correction::Action as LinkAction,
};
use core_model::schema::topology::neighbor::v1::{Neighbor, Port as Reported};
use core_model::topology::{End, EndDevice, Link, PortHint, PortRef, State, Topology};
use core_model::{AddressSeen, Alias, Device, DeviceId, Identifier, Kind, Observation, Source};
use mod_topology::Links;
use prost::Message;

/// A device of the inventory at an address, with a chassis ID and interfaces of index and name.
fn device(name: &str, address: &str, interfaces: &[(u32, &str)]) -> Device {
    Device {
        id: DeviceId(name.into()),
        scope: "lab".into(),
        identifiers: vec![
            Identifier::of(identifier::ADDRESS, address),
            Identifier::of(identifier::CHASSIS_ID, &chassis(name)),
        ],
        interfaces: interfaces
            .iter()
            .map(|&(index, name)| Interface {
                index,
                name: name.into(),
                ..Interface::default()
            })
            .collect(),
        ..Device::default()
    }
}

fn chassis(name: &str) -> String {
    format!("chassis-{name}")
}

fn a() -> Device {
    device("a", "192.0.2.1", &[(1, "ge1"), (2, "ge2"), (3, "ge3")])
}

fn b() -> Device {
    device("b", "192.0.2.2", &[(1, "ge1"), (2, "ge2")])
}

fn c() -> Device {
    device("c", "192.0.2.3", &[(1, "ge1")])
}

fn port(id: &str, id_type: &str) -> Reported {
    Reported {
        id: id.into(),
        id_type: id_type.into(),
        ..Reported::default()
    }
}

fn named(id: &str) -> Reported {
    port(id, port_id::INTERFACE_NAME)
}

/// A neighbour seen at a local port, named by its chassis ID and seen at its port.
fn sees(local: Reported, neighbour: &str, remote: Reported) -> Neighbor {
    Neighbor {
        protocol: "lldp".into(),
        local_port: Some(local),
        chassis_id: chassis(neighbour),
        port: Some(remote),
        ..Neighbor::default()
    }
}

/// The observations of the sources, each stamped with its run and the time it was added at.
#[derive(Default)]
struct Observations(Vec<Observation>);

impl Observations {
    fn add(
        &mut self,
        run: &str,
        address: &str,
        kind: (&str, u32),
        complete: bool,
        payload: Vec<u8>,
    ) {
        let n = self.0.len();
        self.0.push(Observation {
            id: format!("o{n}"),
            source: Some(Source {
                collector: "c1".into(),
                adapter: "test".into(),
                run: run.into(),
            }),
            observed_at_ms: 1_000 * i64::try_from(n).unwrap(),
            scope: "lab".into(),
            subject: vec![Identifier::of(identifier::ADDRESS, address)],
            kind: Some(Kind::of(kind.0, kind.1)),
            complete,
            payload,
        });
    }

    /// A device at an address reports a neighbour in a list read to its end.
    fn report(&mut self, run: &str, address: &str, neighbor: &Neighbor) -> &mut Self {
        self.add(
            run,
            address,
            kinds::NEIGHBOR,
            true,
            neighbor.encode_to_vec(),
        );
        self
    }

    /// The same, in a list not read to its end.
    fn partial(&mut self, run: &str, address: &str, neighbor: &Neighbor) -> &mut Self {
        self.add(
            run,
            address,
            kinds::NEIGHBOR,
            false,
            neighbor.encode_to_vec(),
        );
        self
    }

    /// A device at an address answers the reachability probe.
    fn reachable(&mut self, run: &str, address: &str) -> &mut Self {
        let payload = Reachable {
            address: address.into(),
        }
        .encode_to_vec();
        self.add(run, address, kinds::REACHABLE, false, payload);
        self
    }

    /// A correction by hand that merges the device at an address with a device named `other`:
    /// its subject holds the identifiers of both sides, and it comes from no query.
    fn correction(&mut self, address: &str, other: &str) -> &mut Self {
        let first = vec![Identifier::of(identifier::ADDRESS, address)];
        let second = vec![Identifier::of(identifier::NAME, other)];
        let mut payload = Correction {
            first: first.clone(),
            second: second.clone(),
            ..Correction::default()
        };
        payload.set_action(Action::Merge);
        self.add(
            "",
            address,
            kinds::CORRECTION,
            true,
            payload.encode_to_vec(),
        );
        let last = self.0.last_mut().expect("just added");
        last.subject = [first, second].concat();
        last.source = Some(Source {
            collector: String::new(),
            adapter: "by-hand".into(),
            run: String::new(),
        });
        self
    }

    /// A link set by hand between two ends, with the action given: its subject holds both ends,
    /// the end whose items sort first first, and it comes from no query.
    fn by_hand_with(&mut self, action: LinkAction, one: HandEnd, other: HandEnd) -> &mut Self {
        let items = |end: &HandEnd| {
            let port = end.port.clone().unwrap_or_default();
            let device = if end.device.is_empty() {
                ("placeholder", end.placeholder.clone())
            } else {
                ("device", end.device.clone())
            };
            let port = if port.interface == 0 {
                ("port", port.name.clone())
            } else {
                ("interface", port.interface.to_string())
            };
            vec![device, port]
        };
        let mut ends = [one, other];
        ends.sort_by_key(|end| items(end));
        let subject = [items(&ends[0]), items(&ends[1])]
            .concat()
            .into_iter()
            .map(|(kind, value)| Identifier::of(kind, &value))
            .collect();
        let [first, second] = ends;
        let mut payload = LinkCorrection {
            first: Some(first),
            second: Some(second),
            ..LinkCorrection::default()
        };
        payload.set_action(action);
        self.add(
            "",
            "",
            kinds::LINK_CORRECTION,
            false,
            payload.encode_to_vec(),
        );
        let last = self.0.last_mut().expect("just added");
        last.subject = subject;
        last.source = Some(Source {
            collector: String::new(),
            adapter: "rest".into(),
            run: last.id.clone(),
        });
        self
    }

    /// A link set by hand between two ends.
    fn by_hand(&mut self, one: HandEnd, other: HandEnd) -> &mut Self {
        self.by_hand_with(LinkAction::Set, one, other)
    }

    /// A query of the address in which the target did not answer: its failure list.
    fn failure(&mut self, run: &str, address: &str) -> &mut Self {
        self.failed(run, address, "system", false)
    }

    /// The failure list of a query of the address, of one failure of `step`, with whether the
    /// target answered.
    fn failed(&mut self, run: &str, address: &str, step: &str, answered: bool) -> &mut Self {
        let payload = Failure {
            target: address.into(),
            step: step.into(),
            reason: "timeout".into(),
            answered,
        }
        .encode_to_vec();
        self.add(run, address, kinds::FAILURE, true, payload);
        self
    }

    /// A query of the address in which the target answered without a failure: the complete,
    /// empty failure list.
    fn answered(&mut self, run: &str, address: &str) -> &mut Self {
        let payload = Failure {
            target: address.into(),
            answered: true,
            ..Failure::default()
        }
        .encode_to_vec();
        self.add(run, address, kinds::FAILURE, true, payload);
        self
    }

    fn derive(&self, devices: &[Device]) -> Topology {
        let derived = Links.derive(&DeriveInput {
            scope: "lab".into(),
            observations: self.0.clone(),
            devices: devices.to_vec(),
            ..DeriveInput::default()
        });
        assert!(derived.devices.is_empty(), "the topology derives no device");
        derived.topology
    }
}

fn end(owner: &str, interface: u32, name: &str) -> End {
    End {
        device: EndDevice::Known(DeviceId(owner.into())),
        port: PortRef {
            interface: Some(interface),
            name: name.into(),
        },
    }
}

/// The two end devices of a link and its state, ends in the order of the link.
fn summary(link: &Link) -> (EndDevice, EndDevice, State) {
    (
        link.ends[0].device.clone(),
        link.ends[1].device.clone(),
        link.state,
    )
}

fn known(name: &str) -> EndDevice {
    EndDevice::Known(DeviceId(name.into()))
}

// Verifies: G-8 Q-3
#[test]
fn t1_two_devices_reporting_each_other_have_one_confirmed_link() {
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.1", &sees(named("ge1"), "b", named("ge2")))
        .report("r1", "192.0.2.2", &sees(named("ge2"), "a", named("ge1")));
    let topology = seen.derive(&[a(), b()]);
    assert_eq!(topology.links.len(), 1);
    let link = &topology.links[0];
    assert_eq!(link.ends, [end("a", 1, "ge1"), end("b", 2, "ge2")]);
    assert_eq!(link.state, State::Confirmed);
    assert_eq!(link.evidence, ["o0", "o1"]);
}

// Verifies: G-8
#[test]
fn t2_a_device_reported_by_one_side_alone_has_a_one_sided_link() {
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.1", &sees(named("ge1"), "b", named("ge2")));
    let topology = seen.derive(&[a(), b()]);
    assert_eq!(topology.links.len(), 1);
    assert_eq!(topology.links[0].state, State::OneSided);
    assert!(topology.placeholders.is_empty());
}

// Verifies: G-8 Q-3
#[test]
fn t3_two_protocols_reporting_the_same_pair_give_one_link_with_two_pieces_of_evidence() {
    let by_index = Neighbor {
        protocol: "cdp".into(),
        local_port: Some(port("1", port_id::INTERFACE_INDEX)),
        management_addresses: vec!["192.0.2.2".into()],
        name: "b.example".into(),
        port: Some(named("ge2")),
        ..Neighbor::default()
    };
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.1", &sees(named("ge1"), "b", named("ge2")))
        .report("r1", "192.0.2.1", &by_index);
    let topology = seen.derive(&[a(), b()]);
    assert_eq!(topology.links.len(), 1);
    assert_eq!(
        topology.links[0].ends,
        [end("a", 1, "ge1"), end("b", 2, "ge2")]
    );
    assert_eq!(topology.links[0].evidence, ["o0", "o1"]);
}

// Verifies: G-8
#[test]
fn t4_a_neighbour_no_device_matches_is_a_placeholder_until_one_does() {
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.1", &sees(named("ge1"), "b", named("ge2")));
    let before = seen.derive(&[a()]);
    let placeholder = EndDevice::Placeholder(format!("chassis-id:{}", chassis("b")));
    assert_eq!(before.links[0].ends[1].device, placeholder);
    assert_eq!(before.links[0].ends[1].port.interface, None);
    assert_eq!(before.links[0].ends[1].port.name, "ge2");
    assert_eq!(before.placeholders.len(), 1);
    assert_eq!(
        before.placeholders[0].id,
        format!("chassis-id:{}", chassis("b"))
    );

    let after = seen.derive(&[a(), b()]);
    assert_eq!(after.links[0].ends[1], end("b", 2, "ge2"));
    assert!(after.placeholders.is_empty());
}

// Verifies: G-8
#[test]
fn t5_contradicting_neighbours_on_one_port_are_a_conflict() {
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.1", &sees(named("ge1"), "b", named("ge2")))
        .report("r1", "192.0.2.2", &sees(named("ge2"), "c", named("ge1")));
    let topology = seen.derive(&[a(), b(), c()]);
    let states: Vec<_> = topology.links.iter().map(summary).collect();
    assert_eq!(
        states,
        [
            (known("a"), known("b"), State::Conflict),
            (known("b"), known("c"), State::Conflict),
        ]
    );
}

// Verifies: G-8
#[test]
fn t5_a_device_that_reports_the_other_at_another_port_contradicts() {
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.1", &sees(named("ge1"), "b", named("ge2")))
        .report("r1", "192.0.2.2", &sees(named("ge2"), "a", named("ge3")));
    let topology = seen.derive(&[a(), b()]);
    assert_eq!(topology.links.len(), 2);
    assert!(topology.links.iter().all(|l| l.state == State::Conflict));
}

// Verifies: G-8 Q-3
#[test]
fn t5_a_neighbour_port_no_interface_matches_does_not_contradict() {
    let mut seen = Observations::default();
    seen.report(
        "r1",
        "192.0.2.1",
        &sees(named("ge1"), "b", named("GigabitEthernet2")),
    )
    .report("r1", "192.0.2.2", &sees(named("ge2"), "a", named("ge1")));
    let topology = seen.derive(&[a(), b()]);
    assert_eq!(topology.links.len(), 1);
    let link = &topology.links[0];
    assert_eq!(link.ends, [end("a", 1, "ge1"), end("b", 2, "ge2")]);
    assert_eq!(link.state, State::Confirmed);
    assert_eq!(link.evidence, ["o0", "o1"]);
    assert_eq!(
        link.port_hints,
        [PortHint {
            device: DeviceId("b".into()),
            name: "GigabitEthernet2".into(),
        }]
    );
}

// Verifies: G-8
#[test]
fn t5_ports_no_interface_matches_on_both_sides_confirm_no_link() {
    let mut seen = Observations::default();
    seen.report(
        "r1",
        "192.0.2.1",
        &sees(named("ge1"), "b", named("GigabitEthernet2")),
    )
    .report(
        "r1",
        "192.0.2.2",
        &sees(named("ge2"), "a", named("GigabitEthernet1")),
    );
    let topology = seen.derive(&[a(), b()]);
    assert_eq!(topology.links.len(), 2, "{:#?}", topology.links);
    assert!(topology.links.iter().all(|l| l.state == State::OneSided));
    assert!(topology.links.iter().all(|l| l.port_hints.is_empty()));
    let mut names: Vec<[&str; 2]> = topology
        .links
        .iter()
        .map(|l| [l.ends[0].port.name.as_str(), l.ends[1].port.name.as_str()])
        .collect();
    names.sort();
    assert_eq!(
        names,
        [["ge1", "GigabitEthernet2"], ["ge2", "GigabitEthernet1"]]
    );
}

/// The edge of N6, as the dispatcher read the maintainer's decision: two reports that name each
/// other's ports by the same names, none resolving, agree, so nothing contradicts and the link is
/// confirmed. Devices whose interfaces the inventory lacks can still confirm a link.
// Verifies: G-8
#[test]
fn t5_ports_no_interface_matches_but_named_alike_on_both_sides_confirm_the_link() {
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.1", &sees(named("x"), "b", named("y")))
        .report("r1", "192.0.2.2", &sees(named("y"), "a", named("x")));
    let bare = |name, address| device(name, address, &[]);
    let topology = seen.derive(&[bare("a", "192.0.2.1"), bare("b", "192.0.2.2")]);
    assert_eq!(topology.links.len(), 1, "{:#?}", topology.links);
    let link = &topology.links[0];
    assert_eq!(link.state, State::Confirmed);
    assert_eq!(link.evidence.len(), 2);
    assert!(link.port_hints.is_empty());
    let mut ends: Vec<(&str, Option<u32>)> = link
        .ends
        .iter()
        .map(|e| (e.port.name.as_str(), e.port.interface))
        .collect();
    ends.sort();
    assert_eq!(ends, [("x", None), ("y", None)]);
}

// Verifies: G-8
#[test]
fn t5_a_neighbour_port_no_interface_matches_names_no_link_of_two_it_could_be() {
    let mut seen = Observations::default();
    seen.report(
        "r1",
        "192.0.2.1",
        &sees(named("ge1"), "b", named("GigabitEthernet2")),
    )
    .report("r1", "192.0.2.2", &sees(named("ge1"), "a", named("ge1")))
    .report("r1", "192.0.2.2", &sees(named("ge2"), "a", named("ge1")));
    let topology = seen.derive(&[a(), b()]);
    assert_eq!(topology.links.len(), 3);
    assert!(topology.links.iter().all(|l| l.port_hints.is_empty()));
    assert!(topology.links.iter().all(|l| l.state == State::OneSided));
}

/// The same neighbour, reported by CDP.
fn by_cdp(neighbor: Neighbor) -> Neighbor {
    Neighbor {
        protocol: "cdp".into(),
        ..neighbor
    }
}

fn hint(device: &str, name: &str) -> PortHint {
    PortHint {
        device: DeviceId(device.into()),
        name: name.into(),
    }
}

// Verifies: G-8 Q-3
#[test]
fn t3_two_protocols_of_which_one_names_no_interface_give_one_confirmed_link() {
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.1", &sees(named("ge1"), "b", named("ge2")))
        .report(
            "r1",
            "192.0.2.1",
            &by_cdp(sees(named("ge1"), "b", named("GigabitEthernet2"))),
        )
        .report("r1", "192.0.2.2", &sees(named("ge2"), "a", named("ge1")))
        .report(
            "r1",
            "192.0.2.2",
            &by_cdp(sees(named("ge2"), "a", named("GigabitEthernet1"))),
        );
    let topology = seen.derive(&[a(), b()]);
    assert_eq!(topology.links.len(), 1);
    let link = &topology.links[0];
    assert_eq!(link.ends, [end("a", 1, "ge1"), end("b", 2, "ge2")]);
    assert_eq!(link.state, State::Confirmed);
    assert_eq!(link.evidence, ["o0", "o1", "o2", "o3"]);
    assert_eq!(
        link.port_hints,
        [hint("b", "GigabitEthernet2"), hint("a", "GigabitEthernet1")]
    );
}

// Verifies: G-8
#[test]
fn t3_one_device_naming_the_neighbours_port_by_two_protocols_gives_one_link() {
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.1", &sees(named("ge1"), "b", named("ge2")))
        .report(
            "r1",
            "192.0.2.1",
            &by_cdp(sees(named("ge1"), "b", named("GigabitEthernet2"))),
        );
    let topology = seen.derive(&[a(), b()]);
    assert_eq!(topology.links.len(), 1);
    let link = &topology.links[0];
    assert_eq!(link.ends, [end("a", 1, "ge1"), end("b", 2, "ge2")]);
    assert_eq!(link.state, State::OneSided);
    assert_eq!(link.evidence, ["o0", "o1"]);
    assert_eq!(link.port_hints, [hint("b", "GigabitEthernet2")]);
}

// Verifies: G-8
#[test]
fn t3_a_second_protocol_naming_no_interface_joins_a_confirmed_link() {
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.1", &sees(named("ge1"), "b", named("ge2")))
        .report(
            "r1",
            "192.0.2.1",
            &by_cdp(sees(named("ge1"), "b", named("GigabitEthernet2"))),
        )
        .report("r1", "192.0.2.2", &sees(named("ge2"), "a", named("ge1")));
    let topology = seen.derive(&[a(), b()]);
    assert_eq!(topology.links.len(), 1);
    let link = &topology.links[0];
    assert_eq!(link.ends, [end("a", 1, "ge1"), end("b", 2, "ge2")]);
    assert_eq!(link.state, State::Confirmed);
    assert_eq!(link.evidence, ["o0", "o1", "o2"]);
    assert_eq!(link.port_hints, [hint("b", "GigabitEthernet2")]);
}

// Verifies: G-8
#[test]
fn t5_two_names_no_interface_matches_at_one_port_of_the_reporter_are_one_link() {
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.1", &sees(named("ge1"), "b", named("Gi2")))
        .report(
            "r1",
            "192.0.2.1",
            &by_cdp(sees(named("ge1"), "b", named("GigabitEthernet2"))),
        )
        .report("r1", "192.0.2.2", &sees(named("ge2"), "a", named("ge1")));
    let topology = seen.derive(&[a(), b()]);
    assert_eq!(topology.links.len(), 1);
    let link = &topology.links[0];
    assert_eq!(link.ends, [end("a", 1, "ge1"), end("b", 2, "ge2")]);
    assert_eq!(link.state, State::Confirmed);
    assert_eq!(link.evidence, ["o0", "o1", "o2"]);
    assert_eq!(
        link.port_hints,
        [hint("b", "Gi2"), hint("b", "GigabitEthernet2")]
    );
}

// Verifies: G-8
#[test]
fn a_local_port_no_interface_matches_is_folded_into_no_link() {
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.1", &sees(named("ge1"), "b", named("ge2")))
        .report("r1", "192.0.2.2", &sees(named("99"), "a", named("ge1")));
    let topology = seen.derive(&[a(), b()]);
    let states: Vec<_> = topology.links.iter().map(summary).collect();
    assert_eq!(
        states,
        [
            (known("a"), known("b"), State::OneSided),
            (known("b"), known("a"), State::OneSided),
        ]
    );
    assert!(topology.links.iter().all(|l| l.port_hints.is_empty()));
}

// Verifies: G-8
#[test]
fn t6_several_neighbours_behind_one_port_are_each_recorded_and_the_port_is_shared() {
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.1", &sees(named("ge1"), "b", named("ge2")))
        .report("r1", "192.0.2.1", &sees(named("ge1"), "c", named("ge1")))
        .report("r1", "192.0.2.2", &sees(named("ge2"), "a", named("ge1")));
    let topology = seen.derive(&[a(), b(), c()]);
    let states: Vec<_> = topology.links.iter().map(summary).collect();
    assert_eq!(
        states,
        [
            (known("a"), known("b"), State::Confirmed),
            (known("a"), known("c"), State::OneSided),
        ]
    );
    let shared: Vec<_> = topology
        .ports
        .iter()
        .map(|p| (p.device.0.as_str(), p.port.name.as_str(), p.shared))
        .collect();
    assert_eq!(shared, [("a", "ge1", true), ("b", "ge2", false)]);
}

// Verifies: API-subject-data-ends-after-absence G-8 G-17
#[test]
fn t7_a_neighbour_table_read_incompletely_removes_no_link() {
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.1", &sees(named("ge1"), "b", named("ge2")))
        .report("r1", "192.0.2.1", &sees(named("ge2"), "c", named("ge1")))
        .partial("r2", "192.0.2.1", &sees(named("ge1"), "b", named("ge2")));
    let topology = seen.derive(&[a(), b(), c()]);
    let devices: Vec<_> = topology
        .links
        .iter()
        .map(|l| l.ends[1].device.clone())
        .collect();
    assert_eq!(devices, [known("b"), known("c")]);
    assert_eq!(topology.links[0].evidence, ["o0", "o2"]);
}

// Verifies: API-subject-data-ends-after-absence G-8 G-17
#[test]
fn t7_a_complete_table_replaces_the_one_before() {
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.1", &sees(named("ge1"), "b", named("ge2")))
        .report("r1", "192.0.2.1", &sees(named("ge2"), "c", named("ge1")))
        .report("r2", "192.0.2.1", &sees(named("ge1"), "b", named("ge2")));
    let topology = seen.derive(&[a(), b(), c()]);
    assert_eq!(topology.links.len(), 1);
    assert_eq!(topology.links[0].ends[1].device, known("b"));
    assert_eq!(topology.links[0].evidence, ["o2"]);
}

// Verifies: API-subject-data-ends-after-absence G-17
#[test]
fn t7_of_two_complete_tables_the_one_stored_last_replaces_though_observed_earlier() {
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.1", &sees(named("ge1"), "b", named("ge2")))
        .report("r2", "192.0.2.1", &sees(named("ge2"), "c", named("ge1")));
    seen.0[1].observed_at_ms = seen.0[0].observed_at_ms - 1;
    let topology = seen.derive(&[a(), b(), c()]);
    assert_eq!(topology.links.len(), 1);
    assert_eq!(topology.links[0].ends[1].device, known("c"));
    assert_eq!(topology.links[0].evidence, ["o1"]);
}

// Verifies: G-8 G-17
#[test]
fn t7_a_complete_table_of_one_protocol_removes_no_link_of_another() {
    let by_cdp = Neighbor {
        protocol: "cdp".into(),
        ..sees(named("ge2"), "c", named("ge1"))
    };
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.1", &sees(named("ge1"), "b", named("ge2")))
        .report("r1", "192.0.2.1", &by_cdp)
        .report("r2", "192.0.2.1", &sees(named("ge1"), "b", named("ge2")));
    let topology = seen.derive(&[a(), b(), c()]);
    let devices: Vec<_> = topology
        .links
        .iter()
        .map(|l| (l.ends[1].device.clone(), l.evidence.clone()))
        .collect();
    assert_eq!(
        devices,
        [
            (known("c"), vec!["o1".to_owned()]),
            (known("b"), vec!["o2".to_owned()]),
        ]
    );
}

// Verifies: G-8 G-17
#[test]
fn t8_the_links_of_a_device_that_does_not_answer_are_stale_not_deleted() {
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.1", &sees(named("ge1"), "b", named("ge2")))
        .report("r1", "192.0.2.2", &sees(named("ge2"), "a", named("ge1")))
        .report("r1", "192.0.2.1", &sees(named("ge2"), "c", named("ge1")))
        .failure("r2", "192.0.2.2");
    let topology = seen.derive(&[a(), b(), c()]);
    let states: Vec<_> = topology.links.iter().map(summary).collect();
    assert_eq!(
        states,
        [
            (known("a"), known("b"), State::Stale),
            (known("a"), known("c"), State::OneSided),
        ]
    );
}

// Verifies: G-8
#[test]
fn t8_a_device_that_answers_again_after_a_failure_is_not_silent() {
    let mut seen = Observations::default();
    seen.failure("r1", "192.0.2.2")
        .report("r2", "192.0.2.1", &sees(named("ge1"), "b", named("ge2")))
        .report("r2", "192.0.2.2", &sees(named("ge2"), "a", named("ge1")))
        .answered("r2", "192.0.2.2");
    let topology = seen.derive(&[a(), b()]);
    assert_eq!(topology.links[0].state, State::Confirmed);
}

// Verifies: G-8
#[test]
fn t8_a_device_that_answered_in_the_run_of_its_failure_is_not_silent() {
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.1", &sees(named("ge1"), "b", named("ge2")))
        .report("r1", "192.0.2.2", &sees(named("ge2"), "a", named("ge1")))
        .failed("r1", "192.0.2.2", "interfaces", true);
    let topology = seen.derive(&[a(), b()]);
    assert_eq!(topology.links[0].state, State::Confirmed);
}

// Verifies: G-8
#[test]
fn t8_a_device_that_is_reachable_but_answers_no_query_is_silent() {
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.1", &sees(named("ge1"), "b", named("ge2")))
        .report("r1", "192.0.2.2", &sees(named("ge2"), "a", named("ge1")))
        .reachable("r2", "192.0.2.2")
        .failure("r2", "192.0.2.2");
    let topology = seen.derive(&[a(), b()]);
    assert_eq!(topology.links[0].state, State::Stale);
}

// Verifies: G-8
#[test]
fn t8_a_device_only_reachable_in_a_later_run_without_a_failure_is_not_silent() {
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.1", &sees(named("ge1"), "b", named("ge2")))
        .report("r1", "192.0.2.2", &sees(named("ge2"), "a", named("ge1")))
        .reachable("r2", "192.0.2.2");
    let topology = seen.derive(&[a(), b()]);
    assert_eq!(topology.links[0].state, State::Confirmed);
}

// Verifies: G-8
#[test]
fn t8_reachability_after_a_failure_is_no_answer() {
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.1", &sees(named("ge1"), "b", named("ge2")))
        .report("r1", "192.0.2.2", &sees(named("ge2"), "a", named("ge1")))
        .failure("r2", "192.0.2.2")
        .reachable("r3", "192.0.2.2");
    let topology = seen.derive(&[a(), b()]);
    assert_eq!(topology.links[0].state, State::Stale);
}

// Verifies: G-8
#[test]
fn t8_a_correction_by_hand_after_a_failure_is_no_answer() {
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.1", &sees(named("ge1"), "b", named("ge2")))
        .report("r1", "192.0.2.2", &sees(named("ge2"), "a", named("ge1")))
        .failure("r2", "192.0.2.2")
        .correction("192.0.2.2", "elsewhere");
    let topology = seen.derive(&[a(), b()]);
    assert_eq!(topology.links[0].state, State::Stale);
}

// Verifies: API-subject-data-ends-after-absence G-8
#[test]
fn t8_of_two_failure_lists_of_one_address_the_one_stored_last_is_the_latest() {
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.1", &sees(named("ge1"), "b", named("ge2")))
        .report("r1", "192.0.2.2", &sees(named("ge2"), "a", named("ge1")))
        .answered("r1", "192.0.2.2")
        .failure("r2", "192.0.2.2");
    // Two failure lists of one address: the one stored last decides, though its time is earlier.
    seen.0[3].observed_at_ms = seen.0[2].observed_at_ms - 1;
    for _ in 0..200 {
        let topology = seen.derive(&[a(), b()]);
        assert_eq!(topology.links[0].state, State::Stale);
    }
}

/// Device b asked at a second address too.
fn b_at_two_addresses() -> Device {
    let mut b = b();
    b.identifiers
        .push(Identifier::of(identifier::ADDRESS, "192.0.2.12"));
    b
}

// Verifies: API-subject-data-ends-after-absence G-17
/// One address of b stops answering while the other answers unchanged and stores nothing more: b
/// answers, in either order of its addresses. Once both stop answering, b is silent.
#[test]
fn t8_a_device_asked_at_two_addresses_is_silent_only_where_both_stop_answering() {
    for (up, down) in [("192.0.2.2", "192.0.2.12"), ("192.0.2.12", "192.0.2.2")] {
        let mut seen = Observations::default();
        seen.report("r1", "192.0.2.1", &sees(named("ge1"), "b", named("ge2")))
            .answered("r1", "192.0.2.1")
            .report("r1", up, &sees(named("ge2"), "a", named("ge1")))
            .answered("r1", up)
            .answered("r1", down)
            .failure("r2", down);
        let topology = seen.derive(&[a(), b_at_two_addresses()]);
        assert_eq!(topology.links[0].state, State::Confirmed, "{up} answers");

        seen.failure("r3", up);
        let topology = seen.derive(&[a(), b_at_two_addresses()]);
        assert_eq!(topology.links[0].state, State::Stale, "neither answers");
    }
}

// Verifies: API-subject-data-ends-after-absence
/// The failure list of an address no device of the inventory holds makes no device silent.
#[test]
fn t8_a_failure_of_an_address_no_device_holds_makes_none_silent() {
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.1", &sees(named("ge1"), "b", named("ge2")))
        .failure("r2", "192.0.2.99");
    let topology = seen.derive(&[a(), b()]);
    assert_eq!(topology.links[0].state, State::OneSided);
}

// Verifies: API-subject-data-ends-after-absence
/// A device whose latest failure list says it did not answer stays silent, whatever other kind
/// follows it: only a failure list decides.
#[test]
fn t8_an_observation_of_another_kind_does_not_end_silence() {
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.1", &sees(named("ge1"), "b", named("ge2")))
        .failure("r1", "192.0.2.2")
        .report("r2", "192.0.2.2", &sees(named("ge2"), "a", named("ge1")));
    let topology = seen.derive(&[a(), b()]);
    assert_eq!(topology.links[0].state, State::Stale);
}

// Verifies: API-subject-data-ends-after-absence
/// A failure list that does not decode counts as a target that did not answer: a device that
/// answered and then sends a corrupt list is silent, erring towards stale.
#[test]
fn t8_a_failure_that_does_not_decode_counts_as_no_answer() {
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.1", &sees(named("ge1"), "b", named("ge2")))
        .report("r1", "192.0.2.2", &sees(named("ge2"), "a", named("ge1")))
        .answered("r1", "192.0.2.2");
    seen.add("r2", "192.0.2.2", kinds::FAILURE, true, vec![0xff]);
    let topology = seen.derive(&[a(), b()]);
    assert_eq!(topology.links[0].state, State::Stale);
}

// Verifies: G-8
#[test]
fn t9_a_device_that_reports_itself_as_its_neighbour_records_a_loop_hint() {
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.1", &sees(named("ge1"), "a", named("ge3")));
    let topology = seen.derive(&[a()]);
    assert_eq!(topology.loops.len(), 1);
    let hint = &topology.loops[0];
    assert_eq!(hint.device, DeviceId("a".into()));
    assert_eq!(
        hint.ports.each_ref().map(|p| p.name.as_str()),
        ["ge1", "ge3"]
    );
    assert_eq!(hint.evidence, ["o0"]);
}

/// The Zyxel GS1915-26HPv2 as R2 has it, its port names made up: ifIndex 23 is named eth22.
fn zyxel() -> Device {
    device(
        "zyxel",
        "192.0.2.50",
        &[(22, "eth21"), (23, "eth22"), (24, "eth23")],
    )
}

// Verifies: G-8
#[test]
fn r2_the_local_port_resolves_to_its_interface_and_takes_no_name_from_its_number() {
    let local = Reported {
        number: 23,
        ..port("23", port_id::LOCAL)
    };
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.50", &sees(local, "b", named("ge2")));
    let topology = seen.derive(&[zyxel(), b()]);
    assert_eq!(topology.links[0].ends[0], end("zyxel", 23, "eth22"));
}

// Verifies: G-8
#[test]
fn r2_the_number_of_a_local_port_is_not_taken_for_an_interface_index() {
    let local = Reported {
        number: 22,
        ..port("23", port_id::LOCAL)
    };
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.50", &sees(local, "b", named("ge2")));
    let topology = seen.derive(&[zyxel(), b()]);
    assert_eq!(topology.links[0].ends[0], end("zyxel", 23, "eth22"));
}

// Verifies: G-8
#[test]
fn r2_a_local_port_no_interface_matches_keeps_its_name_without_an_interface() {
    let mut seen = Observations::default();
    seen.report(
        "r1",
        "192.0.2.50",
        &sees(port("99", port_id::LOCAL), "b", named("ge2")),
    );
    let topology = seen.derive(&[zyxel(), b()]);
    assert_eq!(
        topology.links[0].ends[0].port,
        PortRef {
            interface: None,
            name: "99".into(),
        }
    );
}

/// The FRITZ!Box the Zyxel reports at port 23, seen at its port of a MAC and a description.
fn fritz_box() -> Neighbor {
    Neighbor {
        protocol: "lldp".into(),
        local_port: Some(port("23", port_id::LOCAL)),
        chassis_id: "00:00:5e:00:53:af".into(),
        port: Some(Reported {
            description: "LAN:3".into(),
            ..port("00:00:5e:00:53:b0", port_id::MAC)
        }),
        name: "fritz.box".into(),
        ..Neighbor::default()
    }
}

// Verifies: G-8
#[test]
fn r3_a_neighbour_port_named_by_a_mac_is_shown_by_its_description() {
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.50", &fritz_box());
    let topology = seen.derive(&[zyxel()]);
    assert_eq!(topology.links[0].ends[1].port.name, "LAN:3");
    assert_eq!(topology.links[0].ends[1].port.interface, None);
}

// Verifies: G-8
#[test]
fn r3_a_port_identifier_that_only_looks_like_a_mac_is_shown_as_it_is() {
    let neighbour = Neighbor {
        port: Some(Reported {
            description: "LAN:3".into(),
            ..port("00:00:5e:00:53:b0", port_id::LOCAL)
        }),
        ..fritz_box()
    };
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.50", &neighbour);
    let topology = seen.derive(&[zyxel()]);
    assert_eq!(topology.links[0].ends[1].port.name, "00:00:5e:00:53:b0");
}

// Verifies: G-8
#[test]
fn r4_a_neighbour_that_is_not_queried_is_a_placeholder_at_a_one_sided_link() {
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.50", &fritz_box());
    let topology = seen.derive(&[zyxel()]);
    assert_eq!(topology.links.len(), 1);
    assert_eq!(topology.links[0].state, State::OneSided);
    assert_eq!(
        topology.links[0].ends[1].device,
        EndDevice::Placeholder("chassis-id:00:00:5e:00:53:af".into())
    );
    assert_eq!(
        topology.placeholders[0].identifiers,
        [
            Identifier::of(identifier::CHASSIS_ID, "00:00:5e:00:53:af"),
            Identifier::of(identifier::NAME, "fritz.box"),
        ]
    );
}

/// The Zyxel with the descriptions its interfaces list: eth21 "Camera", eth22 "Uplink".
fn described_zyxel() -> Device {
    let mut zyxel = zyxel();
    zyxel.interfaces[0].description = "Camera".into();
    zyxel.interfaces[1].description = "Uplink".into();
    zyxel
}

// Verifies: G-8
#[test]
fn r5_a_port_description_alone_derives_no_link() {
    let mut seen = Observations::default();
    seen.report(
        "r1",
        "192.0.2.50",
        &sees(port("23", port_id::LOCAL), "b", named("ge2")),
    );
    let topology = seen.derive(&[described_zyxel(), b()]);
    assert_eq!(topology.links.len(), 1);
    assert_eq!(topology.links[0].ends[0].port.name, "eth22");
    assert!(topology.placeholders.is_empty());
    let ports: Vec<_> = topology
        .ports
        .iter()
        .map(|p| (p.port.name.as_str(), p.description.as_str()))
        .collect();
    assert_eq!(ports, [("eth22", "Uplink")]);
}

// Verifies: G-8
#[test]
fn a_port_the_inventory_lists_no_interface_for_keeps_the_description_its_report_gives() {
    let local = Reported {
        description: "Uplink".into(),
        ..port("99", port_id::LOCAL)
    };
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.50", &sees(local, "b", named("ge2")));
    let topology = seen.derive(&[described_zyxel(), b()]);
    assert_eq!(topology.ports[0].description, "Uplink");
}

// Verifies: G-8
#[test]
fn a_report_that_names_no_neighbour_is_dropped() {
    let camera = Reported {
        description: "Camera".into(),
        ..port("22", port_id::LOCAL)
    };
    let mut seen = Observations::default();
    seen.report(
        "r1",
        "192.0.2.50",
        &Neighbor {
            protocol: "lldp".into(),
            local_port: Some(camera),
            ..Neighbor::default()
        },
    );
    let topology = seen.derive(&[described_zyxel()]);
    assert_eq!(topology, Topology::default());
}

// Verifies: G-5 G-8
#[test]
fn a_neighbour_is_the_device_its_strongest_identifier_names() {
    let neighbour = Neighbor {
        management_addresses: vec!["192.0.2.3".into()],
        ..sees(named("ge1"), "b", named("ge2"))
    };
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.1", &neighbour);
    let topology = seen.derive(&[a(), b(), c()]);
    assert_eq!(topology.links[0].ends[1].device, known("b"));
}

// Verifies: G-5 G-8
#[test]
fn a_weaker_identifier_names_no_device_whose_stronger_one_differs() {
    let mut named_c = c();
    named_c
        .identifiers
        .push(Identifier::of(identifier::NAME, "c"));
    let neighbour = Neighbor {
        chassis_id: "chassis-x".into(),
        name: "c".into(),
        ..sees(named("ge1"), "x", named("ge1"))
    };
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.1", &neighbour);
    let topology = seen.derive(&[a(), named_c]);
    assert_eq!(
        topology.links[0].ends[1].device,
        EndDevice::Placeholder("chassis-id:chassis-x".into())
    );
}

// Verifies: G-5 G-8
#[test]
fn a_weaker_identifier_names_a_device_that_holds_none_of_the_stronger_kind() {
    let mut by_address = c();
    by_address.identifiers = vec![Identifier::of(identifier::ADDRESS, "192.0.2.3")];
    let neighbour = Neighbor {
        chassis_id: "chassis-x".into(),
        management_addresses: vec!["192.0.2.3".into()],
        ..sees(named("ge1"), "x", named("ge1"))
    };
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.1", &neighbour);
    let topology = seen.derive(&[a(), by_address]);
    assert_eq!(topology.links[0].ends[1].device, known("c"));
}

/// A neighbour named `name`, seen at a local port and at its port `ge1`, that announces the
/// chassis ID and the management addresses given.
fn announcing(local: &str, name: &str, chassis_id: &str, addresses: &[&str]) -> Neighbor {
    Neighbor {
        chassis_id: chassis_id.into(),
        management_addresses: addresses.iter().map(|&a| a.into()).collect(),
        name: name.into(),
        ..sees(named(local), name, named("ge1"))
    }
}

/// The identifiers of the placeholders, sorted.
fn placeholder_ids(topology: &Topology) -> Vec<&str> {
    let mut ids: Vec<&str> = topology
        .placeholders
        .iter()
        .map(|p| p.id.as_str())
        .collect();
    ids.sort_unstable();
    ids
}

// Verifies: API-neighbours-end-at-their-endpoint G-8 Q-3
#[test]
fn two_neighbours_announcing_one_chassis_id_that_names_no_device_are_two_placeholders() {
    for chassis_id in ["0.0.0.0", "::", "::ffff:0.0.0.0", "fe80::1"] {
        let mut seen = Observations::default();
        seen.report("r1", "192.0.2.1", &announcing("ge1", "x", chassis_id, &[]))
            .report("r1", "192.0.2.2", &announcing("ge1", "y", chassis_id, &[]));
        let topology = seen.derive(&[a(), b()]);
        assert_eq!(
            placeholder_ids(&topology),
            ["name:x", "name:y"],
            "{chassis_id}: {topology:#?}"
        );
        assert!(
            topology.placeholders.iter().all(|p| p
                .identifiers
                .iter()
                .all(|i| i.kind != identifier::CHASSIS_ID)),
            "{chassis_id}: {topology:#?}"
        );
        assert_eq!(topology.links.len(), 2, "{chassis_id}: {topology:#?}");
    }
}

// Verifies: API-neighbours-end-at-their-endpoint G-8
#[test]
fn a_chassis_id_with_a_percent_after_no_ipv6_address_stays_as_written() {
    let mut seen = Observations::default();
    seen.report(
        "r1",
        "192.0.2.1",
        &announcing("ge1", "x", "169.254.0.1%eth0", &[]),
    )
    .report(
        "r1",
        "192.0.2.2",
        &announcing("ge1", "y", "169.254.0.1%eth0", &[]),
    );
    let topology = seen.derive(&[a(), b()]);
    assert_eq!(
        placeholder_ids(&topology),
        ["chassis-id:169.254.0.1%eth0"],
        "{topology:#?}"
    );
}

// Verifies: API-neighbours-end-at-their-endpoint G-8 Q-3
#[test]
fn two_neighbours_announcing_one_zoned_link_local_chassis_id_are_two_placeholders() {
    let mut seen = Observations::default();
    seen.report(
        "r1",
        "192.0.2.1",
        &announcing("ge1", "x", "fe80::1%eth0", &[]),
    )
    .report(
        "r1",
        "192.0.2.2",
        &announcing("ge1", "y", "fe80::1%eth0", &[]),
    );
    let topology = seen.derive(&[a(), b()]);
    assert_eq!(
        placeholder_ids(&topology),
        ["name:x", "name:y"],
        "{topology:#?}"
    );
    assert!(
        topology.placeholders.iter().all(|p| p
            .identifiers
            .iter()
            .all(|i| i.kind != identifier::CHASSIS_ID)),
        "{topology:#?}"
    );
    assert_eq!(topology.links.len(), 2, "{topology:#?}");
}

// Verifies: API-neighbours-end-at-their-endpoint G-8 Q-3
#[test]
fn two_neighbours_announcing_one_management_address_that_names_no_device_are_two_placeholders() {
    for address in ["fe80::1", "169.254.0.1", "::ffff:0.0.0.0"] {
        let mut seen = Observations::default();
        seen.report("r1", "192.0.2.1", &announcing("ge1", "x", "", &[address]))
            .report("r1", "192.0.2.2", &announcing("ge1", "y", "", &[address]));
        let topology = seen.derive(&[a(), b()]);
        assert_eq!(
            placeholder_ids(&topology),
            ["name:x", "name:y"],
            "{address}: {topology:#?}"
        );
        assert!(
            topology
                .placeholders
                .iter()
                .all(|p| p.identifiers.iter().all(|i| i.kind != identifier::ADDRESS)),
            "{address}: {topology:#?}"
        );
    }
}

// Verifies: API-neighbours-end-at-their-endpoint G-8 Q-3
#[test]
fn two_neighbours_announcing_one_zoned_link_local_management_address_are_two_placeholders() {
    let mut seen = Observations::default();
    seen.report(
        "r1",
        "192.0.2.1",
        &announcing("ge1", "x", "", &["fe80::1%eth0"]),
    )
    .report(
        "r1",
        "192.0.2.2",
        &announcing("ge1", "y", "", &["fe80::1%eth0"]),
    );
    let topology = seen.derive(&[a(), b()]);
    assert_eq!(
        placeholder_ids(&topology),
        ["name:x", "name:y"],
        "{topology:#?}"
    );
}

// Verifies: API-neighbours-end-at-their-endpoint G-8
#[test]
fn a_neighbour_with_an_unspecified_chassis_id_finds_its_device_by_its_management_address() {
    let d = device("d", "192.0.2.10", &[(1, "ge1")]);
    let mut seen = Observations::default();
    seen.report(
        "r1",
        "192.0.2.1",
        &announcing("ge1", "", "0.0.0.0", &["192.0.2.10"]),
    );
    let topology = seen.derive(&[a(), d]);
    assert_eq!(
        topology.links[0].ends[1],
        end("d", 1, "ge1"),
        "{topology:#?}"
    );
    assert!(topology.placeholders.is_empty(), "{topology:#?}");
}

// Verifies: API-neighbours-end-at-their-endpoint G-8
#[test]
fn a_neighbour_announcing_an_ipv4_mapped_address_finds_its_device_at_the_ipv4_address() {
    let d = device("d", "192.0.2.10", &[(1, "ge1")]);
    let mut seen = Observations::default();
    seen.report(
        "r1",
        "192.0.2.1",
        &announcing("ge1", "", "", &["::ffff:192.0.2.10"]),
    );
    let topology = seen.derive(&[a(), d]);
    assert_eq!(
        topology.links[0].ends[1],
        end("d", 1, "ge1"),
        "{topology:#?}"
    );
    assert!(topology.placeholders.is_empty(), "{topology:#?}");
}

// Verifies: API-neighbours-end-at-their-endpoint G-8
#[test]
fn a_neighbour_announcing_a_zoned_address_finds_its_device_at_the_address_without_the_zone() {
    let d = device("d", "2001:db8::10", &[(1, "ge1")]);
    let mut seen = Observations::default();
    seen.report(
        "r1",
        "192.0.2.1",
        &announcing("ge1", "", "", &["2001:db8::10%eth0"]),
    );
    let topology = seen.derive(&[a(), d]);
    assert_eq!(
        topology.links[0].ends[1],
        end("d", 1, "ge1"),
        "{topology:#?}"
    );
    assert!(topology.placeholders.is_empty(), "{topology:#?}");
}

// Verifies: API-neighbours-end-at-their-endpoint G-8 Q-3
#[test]
fn a_neighbour_known_only_by_what_names_no_device_gives_no_link_and_no_placeholder() {
    for (chassis_id, addresses) in [("0.0.0.0", &[][..]), ("", &["fe80::1"][..])] {
        let mut seen = Observations::default();
        seen.report(
            "r1",
            "192.0.2.1",
            &announcing("ge1", "", chassis_id, addresses),
        );
        let topology = seen.derive(&[a()]);
        assert!(topology.links.is_empty(), "{topology:#?}");
        assert!(topology.placeholders.is_empty(), "{topology:#?}");
    }
}

/// The ports of a topology, as their device, their port's name, and whether they are shared.
fn port_summary(topology: &Topology) -> Vec<(&str, &str, bool)> {
    topology
        .ports
        .iter()
        .map(|p| (p.device.0.as_str(), p.port.name.as_str(), p.shared))
        .collect()
}

// Verifies: API-neighbours-end-at-their-endpoint G-8 Q-3
#[test]
fn a_neighbour_with_no_identifier_keeps_its_reporters_port_listed() {
    let mut described = a();
    described.interfaces[1].description = "to the lab".into();
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.1", &announcing("ge2", "", "", &["fe80::2"]));
    let topology = seen.derive(&[described]);
    assert_eq!(
        port_summary(&topology),
        [("a", "ge2", false)],
        "{topology:#?}"
    );
    assert_eq!(topology.ports[0].description, "to the lab");
    assert!(topology.links.is_empty(), "{topology:#?}");
    assert!(topology.placeholders.is_empty(), "{topology:#?}");
}

// Verifies: API-neighbours-end-at-their-endpoint G-8 Q-3
#[test]
fn a_neighbour_with_no_identifier_keeps_the_description_its_report_gives() {
    let unnamed = Neighbor {
        local_port: Some(Reported {
            description: "to the lab".into(),
            ..named("ge2")
        }),
        ..announcing("ge2", "", "", &["fe80::2"])
    };
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.1", &unnamed);
    let topology = seen.derive(&[a()]);
    assert_eq!(
        port_summary(&topology),
        [("a", "ge2", false)],
        "{topology:#?}"
    );
    assert_eq!(topology.ports[0].description, "to the lab");
}

/// Two neighbours named `x` and `y` that no device holds, each announcing the chassis ID and no
/// management address, reported by one device at two of its ports.
fn two_neighbours_announcing(chassis_id: &str) -> Topology {
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.1", &announcing("ge1", "x", chassis_id, &[]))
        .report("r1", "192.0.2.1", &announcing("ge2", "y", chassis_id, &[]));
    seen.derive(&[a()])
}

/// Asserts that a virtual MAC address announced as the chassis ID of two neighbours founds no
/// placeholder by it: they are the placeholders of their names, with two links.
fn assert_no_placeholder_by_a_virtual_mac(chassis_id: &str) {
    let topology = two_neighbours_announcing(chassis_id);
    assert_eq!(
        placeholder_ids(&topology),
        ["name:x", "name:y"],
        "{chassis_id}: {topology:#?}"
    );
    assert!(
        topology.placeholders.iter().all(|p| p
            .identifiers
            .iter()
            .all(|i| i.kind != identifier::CHASSIS_ID)),
        "{chassis_id}: {topology:#?}"
    );
    assert_eq!(topology.links.len(), 2, "{chassis_id}: {topology:#?}");
}

// Verifies: API-neighbours-end-at-their-endpoint G-8 Q-3
#[test]
fn two_neighbours_announcing_one_virtual_mac_as_their_chassis_id_are_two_placeholders() {
    assert_no_placeholder_by_a_virtual_mac("00:00:5e:00:01:01");
}

// Verifies: API-neighbours-end-at-their-endpoint G-8 Q-3
#[test]
fn every_form_of_a_virtual_mac_as_a_chassis_id_founds_no_placeholder() {
    for chassis_id in [
        "00:00:5e:00:01:07",
        "00:00:5E:00:02:07",
        "0000.0c07.ac01",
        "00:00:0c:9f:f0:01",
        "0005.73a0.0fff",
    ] {
        assert_no_placeholder_by_a_virtual_mac(chassis_id);
    }
}

// Verifies: API-neighbours-end-at-their-endpoint G-8 Q-3
#[test]
fn a_neighbour_known_only_by_a_virtual_mac_gives_no_link_and_keeps_its_reporters_port_listed() {
    let mut seen = Observations::default();
    seen.report(
        "r1",
        "192.0.2.1",
        &announcing("ge2", "", "00:00:5e:00:01:01", &[]),
    );
    let topology = seen.derive(&[a()]);
    assert!(topology.links.is_empty(), "{topology:#?}");
    assert!(topology.placeholders.is_empty(), "{topology:#?}");
    assert_eq!(
        port_summary(&topology),
        [("a", "ge2", false)],
        "{topology:#?}"
    );
}

// Verifies: API-neighbours-end-at-their-endpoint G-8
#[test]
fn a_mac_of_the_documentation_range_as_a_chassis_id_is_one_placeholder() {
    let topology = two_neighbours_announcing("00:00:5e:00:53:01");
    assert_eq!(
        placeholder_ids(&topology),
        ["chassis-id:00:00:5e:00:53:01"],
        "{topology:#?}"
    );
    assert_eq!(topology.links.len(), 2, "{topology:#?}");
}

// Verifies: API-neighbours-end-at-their-endpoint G-8 Q-3
#[test]
fn a_neighbour_with_no_identifier_makes_no_port_shared() {
    let named_b = sees(named("ge1"), "b", named("ge2"));
    let unnamed = announcing("ge1", "", "", &["fe80::1"]);
    for (first, second) in [(&named_b, &unnamed), (&unnamed, &named_b)] {
        let mut seen = Observations::default();
        seen.report("r1", "192.0.2.1", first)
            .report("r1", "192.0.2.1", second);
        let topology = seen.derive(&[a(), b()]);
        assert_eq!(
            port_summary(&topology),
            [("a", "ge1", false)],
            "{topology:#?}"
        );
        let ends: Vec<_> = topology.links.iter().map(summary).collect();
        assert_eq!(
            ends,
            [(known("a"), known("b"), State::OneSided)],
            "{topology:#?}"
        );
        assert_eq!(topology.links[0].ends[0].port.name, "ge1");
    }
}

// Verifies: API-neighbours-end-at-their-endpoint G-8 Q-3
#[test]
fn a_neighbour_with_no_identifier_neither_confirms_nor_contradicts_a_link() {
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.2", &sees(named("ge1"), "a", named("ge1")))
        .report("r1", "192.0.2.1", &announcing("ge1", "", "", &["fe80::1"]));
    let topology = seen.derive(&[a(), b()]);
    let states: Vec<_> = topology.links.iter().map(summary).collect();
    assert_eq!(
        states,
        [(known("b"), known("a"), State::OneSided)],
        "{topology:#?}"
    );
}

/// The topology a report by `a` at its port `ge1` derives, of a neighbour that announces the
/// name and the management addresses given and no chassis ID, `a` the only device.
fn derived_from(name: &str, addresses: &[&str]) -> Topology {
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.1", &announcing("ge1", name, "", addresses));
    seen.derive(&[a()])
}

// Verifies: G-8
#[test]
fn a_neighbour_announcing_only_empty_addresses_is_dropped_with_its_port() {
    assert_eq!(
        derived_from("", &[""]),
        Observations::default().derive(&[a()])
    );
}

// Verifies: G-8
#[test]
fn a_neighbour_announcing_only_several_empty_addresses_is_dropped_with_its_port() {
    assert_eq!(
        derived_from("", &["", ""]),
        Observations::default().derive(&[a()])
    );
}

// Verifies: G-8
#[test]
fn a_named_neighbour_announcing_an_empty_address_is_the_placeholder_of_its_name() {
    let topology = derived_from("x", &[""]);
    let ends: Vec<_> = topology.links.iter().map(summary).collect();
    assert_eq!(
        ends,
        [(
            known("a"),
            EndDevice::Placeholder("name:x".into()),
            State::OneSided
        )],
        "{topology:#?}"
    );
    assert_eq!(placeholder_ids(&topology), ["name:x"], "{topology:#?}");
    assert!(
        topology.placeholders[0]
            .identifiers
            .iter()
            .all(|i| i.kind != identifier::ADDRESS),
        "{topology:#?}"
    );
}

// Verifies: G-8
#[test]
fn an_empty_address_beside_an_address_is_no_identifier_of_its_placeholder() {
    let topology = derived_from("", &["", "192.0.2.5"]);
    assert_eq!(
        placeholder_ids(&topology),
        ["address:192.0.2.5"],
        "{topology:#?}"
    );
}

// Verifies: API-neighbours-end-at-their-endpoint G-8 Q-3
#[test]
fn an_empty_address_beside_one_that_names_no_device_keeps_its_reporters_port_listed() {
    let topology = derived_from("", &["", "fe80::1"]);
    assert!(topology.links.is_empty(), "{topology:#?}");
    assert!(topology.placeholders.is_empty(), "{topology:#?}");
    assert_eq!(
        port_summary(&topology),
        [("a", "ge1", false)],
        "{topology:#?}"
    );
}

// Verifies: API-neighbours-end-at-their-endpoint G-8
#[test]
fn a_neighbour_announcing_a_loopback_management_address_finds_its_device() {
    let d = device("d", "127.0.0.2", &[(1, "ge1")]);
    let mut seen = Observations::default();
    seen.report(
        "r1",
        "192.0.2.1",
        &announcing("ge1", "", "", &["127.0.0.2"]),
    );
    let topology = seen.derive(&[a(), d]);
    assert_eq!(
        topology.links[0].ends[1],
        end("d", 1, "ge1"),
        "{topology:#?}"
    );
}

/// The far end of the one link at the port of `a` named `port`.
fn far_end_at<'t>(topology: &'t Topology, port: &str) -> &'t EndDevice {
    let at: Vec<&Link> = topology
        .links
        .iter()
        .filter(|l| l.ends[0].device == known("a") && l.ends[0].port.name == port)
        .collect();
    assert_eq!(at.len(), 1, "one link at a {port}: {topology:#?}");
    &at[0].ends[1].device
}

/// A placeholder end by its identifier.
fn placeholder(id: &str) -> EndDevice {
    EndDevice::Placeholder(id.into())
}

/// The identifiers of the placeholder `id` as kind and value, sorted.
fn held_by<'t>(topology: &'t Topology, id: &str) -> Vec<(&'t str, &'t str)> {
    let found = topology
        .placeholders
        .iter()
        .find(|p| p.id == id)
        .unwrap_or_else(|| panic!("no placeholder {id}: {topology:#?}"));
    let mut held: Vec<(&str, &str)> = found
        .identifiers
        .iter()
        .map(|i| (i.kind.as_str(), i.value.as_str()))
        .collect();
    held.sort_unstable();
    held
}

/// Reports of `a`, each stored in the order given.
fn reported_by_a(reports: &[Neighbor]) -> Topology {
    let mut seen = Observations::default();
    for report in reports {
        seen.report("r1", "192.0.2.1", report);
    }
    seen.derive(&[device(
        "a",
        "192.0.2.1",
        &[(1, "ge1"), (2, "ge2"), (3, "ge3"), (4, "ge4")],
    )])
}

// Verifies: API-neighbours-end-at-their-endpoint G-8 Q-3
#[test]
fn two_neighbours_at_one_address_with_two_names_by_one_protocol_are_two_placeholders() {
    let topology = reported_by_a(&[
        announcing("ge1", "alpha", "", &["198.51.100.7"]),
        announcing("ge2", "beta", "", &["198.51.100.7"]),
    ]);
    assert_eq!(
        placeholder_ids(&topology),
        ["address:198.51.100.7", "name:beta"],
        "{topology:#?}"
    );
    assert_eq!(
        held_by(&topology, "address:198.51.100.7"),
        [("address", "198.51.100.7"), ("name", "alpha")]
    );
    assert_eq!(
        held_by(&topology, "name:beta"),
        [("address", "198.51.100.7"), ("name", "beta")]
    );
    assert_eq!(
        far_end_at(&topology, "ge1"),
        &placeholder("address:198.51.100.7")
    );
    assert_eq!(far_end_at(&topology, "ge2"), &placeholder("name:beta"));
}

// Verifies: API-neighbours-end-at-their-endpoint G-8 Q-3
#[test]
fn the_second_neighbour_at_a_shared_address_is_the_placeholder_of_its_name() {
    let topology = reported_by_a(&[
        announcing("ge2", "beta", "", &["198.51.100.7"]),
        announcing("ge1", "alpha", "", &["198.51.100.7"]),
    ]);
    assert_eq!(
        placeholder_ids(&topology),
        ["address:198.51.100.7", "name:alpha"],
        "{topology:#?}"
    );
    assert_eq!(
        held_by(&topology, "address:198.51.100.7"),
        [("address", "198.51.100.7"), ("name", "beta")]
    );
    assert_eq!(
        held_by(&topology, "name:alpha"),
        [("address", "198.51.100.7"), ("name", "alpha")]
    );
}

// Verifies: API-neighbours-end-at-their-endpoint G-8 Q-3
#[test]
fn one_neighbour_reported_by_lldp_and_by_cdp_is_one_placeholder_in_either_order() {
    let lldp = announcing("ge1", "zeta", "chassis-z", &["198.51.100.8"]);
    let cdp = by_cdp(announcing("ge1", "zeta", "", &["198.51.100.8"]));
    for reports in [[lldp.clone(), cdp.clone()], [cdp, lldp]] {
        let topology = reported_by_a(&reports);
        assert_eq!(
            placeholder_ids(&topology),
            ["chassis-id:chassis-z"],
            "{topology:#?}"
        );
        assert_eq!(
            held_by(&topology, "chassis-id:chassis-z"),
            [
                ("address", "198.51.100.8"),
                ("chassis-id", "chassis-z"),
                ("name", "zeta")
            ]
        );
        assert_eq!(topology.links.len(), 1, "{topology:#?}");
        assert_eq!(
            far_end_at(&topology, "ge1"),
            &placeholder("chassis-id:chassis-z")
        );
        assert_eq!(topology.links[0].ends[1].port.name, "ge1");
        assert_eq!(topology.links[0].evidence, ["o0", "o1"], "{topology:#?}");
        assert_eq!(
            port_summary(&topology),
            [("a", "ge1", false)],
            "{topology:#?}"
        );
    }
}

// Verifies: API-neighbours-end-at-their-endpoint G-8 Q-3
#[test]
fn names_announced_by_two_protocols_tell_no_two_placeholders_apart() {
    let topology = reported_by_a(&[
        announcing("ge1", "eta", "", &["198.51.100.9"]),
        by_cdp(announcing("ge1", "theta", "", &["198.51.100.9"])),
    ]);
    assert_eq!(
        placeholder_ids(&topology),
        ["address:198.51.100.9"],
        "{topology:#?}"
    );
    assert_eq!(
        held_by(&topology, "address:198.51.100.9"),
        [
            ("address", "198.51.100.9"),
            ("name", "eta"),
            ("name", "theta")
        ]
    );
}

// Verifies: API-neighbours-end-at-their-endpoint G-8 Q-3
#[test]
fn a_neighbour_whose_address_names_two_placeholders_joins_the_one_founded_first() {
    let topology = reported_by_a(&[
        announcing("ge1", "alpha", "", &["198.51.100.7"]),
        announcing("ge2", "beta", "", &["198.51.100.7"]),
        announcing("ge3", "", "", &["198.51.100.7"]),
    ]);
    assert_eq!(
        placeholder_ids(&topology),
        ["address:198.51.100.7", "name:beta"],
        "{topology:#?}"
    );
    assert_eq!(
        far_end_at(&topology, "ge3"),
        &placeholder("address:198.51.100.7")
    );
}

// Verifies: API-neighbours-end-at-their-endpoint G-8 Q-3
#[test]
fn two_neighbours_with_two_chassis_ids_at_one_address_stay_two_placeholders() {
    let topology = reported_by_a(&[
        announcing("ge1", "", "chassis-x", &["198.51.100.10"]),
        announcing("ge2", "", "chassis-y", &["198.51.100.10"]),
    ]);
    assert_eq!(
        placeholder_ids(&topology),
        ["chassis-id:chassis-x", "chassis-id:chassis-y"],
        "{topology:#?}"
    );
}

// Verifies: API-neighbours-end-at-their-endpoint G-8 Q-3
#[test]
fn three_neighbours_at_one_address_with_three_names_are_three_placeholders() {
    let topology = reported_by_a(&[
        announcing("ge1", "alpha", "", &["198.51.100.7"]),
        announcing("ge2", "beta", "", &["198.51.100.7"]),
        announcing("ge3", "gamma", "", &["198.51.100.7"]),
    ]);
    assert_eq!(
        placeholder_ids(&topology),
        ["address:198.51.100.7", "name:beta", "name:gamma"],
        "{topology:#?}"
    );
    assert_eq!(far_end_at(&topology, "ge3"), &placeholder("name:gamma"));
}

// Verifies: API-neighbours-end-at-their-endpoint G-8 Q-3
#[test]
fn two_reports_that_share_a_chassis_id_are_one_placeholder_whatever_their_names() {
    let topology = reported_by_a(&[
        announcing("ge1", "omega", "chassis-w", &[]),
        announcing("ge2", "psi", "chassis-w", &[]),
    ]);
    assert_eq!(
        placeholder_ids(&topology),
        ["chassis-id:chassis-w"],
        "{topology:#?}"
    );
    assert_eq!(
        held_by(&topology, "chassis-id:chassis-w"),
        [
            ("chassis-id", "chassis-w"),
            ("name", "omega"),
            ("name", "psi")
        ]
    );
}

// Verifies: API-neighbours-end-at-their-endpoint G-8 Q-3
#[test]
fn a_placeholder_whose_every_identifier_is_taken_joins_the_first_that_holds_its_first() {
    let at = |local: &str, name: &str| announcing(local, name, "", &["198.51.100.11"]);
    let topology = reported_by_a(&[
        at("ge1", "alpha"),
        by_cdp(at("ge1", "mu")),
        at("ge2", "beta"),
        by_cdp(at("ge2", "kappa")),
        by_cdp(at("ge3", "beta")),
    ]);
    assert_eq!(
        placeholder_ids(&topology),
        ["address:198.51.100.11", "name:beta"],
        "{topology:#?}"
    );
    assert_eq!(
        far_end_at(&topology, "ge3"),
        &placeholder("address:198.51.100.11")
    );
}

// Verifies: API-neighbours-end-at-their-endpoint G-8 Q-3
#[test]
fn a_name_finds_its_placeholder_whichever_protocol_reported_it() {
    let topology = reported_by_a(&[
        announcing("ge1", "alpha", "", &["198.51.100.7"]),
        announcing("ge2", "beta", "", &["198.51.100.7"]),
        by_cdp(announcing("ge3", "beta", "", &["198.51.100.7"])),
    ]);
    assert_eq!(
        placeholder_ids(&topology),
        ["address:198.51.100.7", "name:beta"],
        "{topology:#?}"
    );
    assert_eq!(far_end_at(&topology, "ge3"), &placeholder("name:beta"));
}

// Verifies: API-neighbours-end-at-their-endpoint G-8 Q-3
#[test]
fn a_neighbour_whose_two_addresses_name_two_placeholders_joins_the_one_founded_first() {
    let topology = reported_by_a(&[
        announcing("ge1", "", "", &["198.51.100.12"]),
        announcing("ge2", "", "", &["198.51.100.13"]),
        announcing("ge3", "", "", &["198.51.100.13", "198.51.100.12"]),
    ]);
    assert_eq!(
        placeholder_ids(&topology),
        ["address:198.51.100.12", "address:198.51.100.13"],
        "{topology:#?}"
    );
    assert_eq!(
        far_end_at(&topology, "ge3"),
        &placeholder("address:198.51.100.12")
    );
}

// Verifies: API-neighbours-end-at-their-endpoint G-8 Q-3
#[test]
fn a_placeholder_with_two_addresses_takes_the_one_that_sorts_first_as_text() {
    let topology = reported_by_a(&[announcing(
        "ge1",
        "",
        "",
        &["198.51.100.9", "198.51.100.10"],
    )]);
    assert_eq!(
        placeholder_ids(&topology),
        ["address:198.51.100.10"],
        "{topology:#?}"
    );
    assert_eq!(
        held_by(&topology, "address:198.51.100.10"),
        [("address", "198.51.100.10"), ("address", "198.51.100.9")]
    );
    assert_eq!(
        far_end_at(&topology, "ge1"),
        &placeholder("address:198.51.100.10")
    );
}

// Verifies: API-neighbours-end-at-their-endpoint G-8 Q-3
#[test]
fn a_chassis_id_that_names_one_placeholder_wins_over_an_address_that_names_another() {
    let topology = reported_by_a(&[
        announcing("ge1", "", "", &["198.51.100.14"]),
        announcing("ge2", "", "chassis-v", &[]),
        announcing("ge3", "nu", "", &[]),
        announcing("ge4", "nu", "chassis-v", &["198.51.100.14"]),
    ]);
    assert_eq!(
        placeholder_ids(&topology),
        ["address:198.51.100.14", "chassis-id:chassis-v", "name:nu"],
        "{topology:#?}"
    );
    assert_eq!(
        far_end_at(&topology, "ge4"),
        &placeholder("chassis-id:chassis-v")
    );
}

// Verifies: API-neighbours-end-at-their-endpoint G-8 Q-3
#[test]
fn a_neighbour_without_a_name_does_not_contradict_a_placeholder_that_holds_names() {
    let topology = reported_by_a(&[
        announcing("ge1", "alpha", "", &["198.51.100.7"]),
        announcing("ge2", "beta", "", &["198.51.100.7"]),
        announcing("ge3", "", "", &["198.51.100.7", "198.51.100.9"]),
    ]);
    assert_eq!(
        placeholder_ids(&topology),
        ["address:198.51.100.7", "name:beta"],
        "{topology:#?}"
    );
    assert_eq!(
        held_by(&topology, "address:198.51.100.7"),
        [
            ("address", "198.51.100.7"),
            ("address", "198.51.100.9"),
            ("name", "alpha")
        ]
    );
    assert_eq!(
        far_end_at(&topology, "ge3"),
        &placeholder("address:198.51.100.7")
    );
}

// Verifies: API-neighbours-end-at-their-endpoint G-8 Q-3
#[test]
fn identifiers_of_one_strength_that_each_name_another_placeholder_find_none() {
    let topology = reported_by_a(&[
        announcing("ge1", "alpha", "", &["198.51.100.30"]),
        announcing("ge2", "beta", "", &["198.51.100.30"]),
        announcing("ge3", "", "", &["198.51.100.31"]),
        by_cdp(announcing(
            "ge4",
            "beta",
            "",
            &["198.51.100.30", "198.51.100.31"],
        )),
    ]);
    assert_eq!(
        placeholder_ids(&topology),
        [
            "address:198.51.100.30",
            "address:198.51.100.31",
            "name:beta"
        ],
        "{topology:#?}"
    );
    assert_eq!(
        far_end_at(&topology, "ge4"),
        &placeholder("address:198.51.100.30")
    );
}

// Verifies: API-neighbours-end-at-their-endpoint G-8 Q-3
#[test]
fn the_placeholder_joined_by_one_that_does_not_stay_holds_its_identifiers() {
    let at = |local: &str, name: &str| announcing(local, name, "", &["198.51.100.16"]);
    let topology = reported_by_a(&[
        at("ge1", "alpha"),
        by_cdp(at("ge1", "mu")),
        at("ge2", "beta"),
        by_cdp(at("ge2", "kappa")),
        by_cdp(at("ge3", "beta")),
    ]);
    assert_eq!(
        placeholder_ids(&topology),
        ["address:198.51.100.16", "name:beta"],
        "{topology:#?}"
    );
    assert_eq!(
        held_by(&topology, "address:198.51.100.16"),
        [
            ("address", "198.51.100.16"),
            ("name", "alpha"),
            ("name", "beta"),
            ("name", "mu")
        ]
    );
    assert_eq!(
        held_by(&topology, "name:beta"),
        [
            ("address", "198.51.100.16"),
            ("name", "beta"),
            ("name", "kappa")
        ]
    );
}

/// The chassis MAC address of the FRITZ!Box of [`fritz_box`], which the Zyxel learned at port 23.
const FRITZ_BOX_MAC: &str = "00:00:5e:00:53:af";

/// An endpoint of the inventory: known by its `learned-mac` alone, and asked at no address.
fn endpoint(name: &str, mac: &str) -> Device {
    Device {
        id: DeviceId(name.into()),
        scope: "lab".into(),
        identifiers: vec![Identifier::of(identifier::LEARNED_MAC, mac)],
        ..Device::default()
    }
}

/// What the Zyxel's report of the FRITZ!Box at port 23 ends at, beside the Zyxel and the devices
/// given, and the placeholders of the topology.
fn fritz_box_ends_at(devices: &[Device]) -> (EndDevice, Vec<String>) {
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.50", &fritz_box());
    let known: Vec<Device> = std::iter::once(zyxel())
        .chain(devices.iter().cloned())
        .collect();
    let topology = seen.derive(&known);
    assert_eq!(topology.links.len(), 1, "{topology:#?}");
    assert_eq!(topology.links[0].state, State::OneSided, "{topology:#?}");
    let placeholders = topology.placeholders.iter().map(|p| p.id.clone()).collect();
    (topology.links[0].ends[1].device.clone(), placeholders)
}

// Verifies: API-neighbours-end-at-their-endpoint G-5 G-8 Q-3
/// The neighbour that is not queried, whose chassis MAC address the switch learned at the port
/// of the report, is one device: the endpoint ends the report's link, and no placeholder holds it.
/// Its port of the neighbour resolves to no interface of the endpoint, which has none.
#[test]
fn a_neighbour_whose_chassis_id_is_the_learned_mac_of_one_endpoint_ends_at_that_endpoint() {
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.50", &fritz_box());
    let topology = seen.derive(&[zyxel(), endpoint("e", FRITZ_BOX_MAC)]);
    assert_eq!(topology.links.len(), 1, "{topology:#?}");
    assert_eq!(topology.links[0].state, State::OneSided);
    assert_eq!(topology.links[0].ends[0], end("zyxel", 23, "eth22"));
    assert_eq!(topology.links[0].ends[1].device, known("e"));
    assert_eq!(
        topology.links[0].ends[1].port,
        PortRef {
            interface: None,
            name: "LAN:3".into(),
        }
    );
    assert!(topology.placeholders.is_empty(), "{topology:#?}");
}

// Verifies: API-neighbours-end-at-their-endpoint G-5 G-8 Q-3
#[test]
fn a_neighbour_whose_chassis_id_two_devices_hold_as_their_learned_mac_is_a_placeholder() {
    let (far, placeholders) =
        fritz_box_ends_at(&[endpoint("e", FRITZ_BOX_MAC), endpoint("f", FRITZ_BOX_MAC)]);
    assert_eq!(
        far,
        EndDevice::Placeholder("chassis-id:00:00:5e:00:53:af".into())
    );
    assert_eq!(placeholders, ["chassis-id:00:00:5e:00:53:af"]);
}

// Verifies: API-neighbours-end-at-their-endpoint G-5 G-8 Q-3
/// A device that holds the `learned-mac` beside a medium or a strong identifier is known by more
/// than weak identifiers, and the report finds no endpoint in it.
#[test]
fn a_neighbour_whose_chassis_id_is_the_learned_mac_of_a_device_with_a_stronger_identifier_is_a_placeholder()
 {
    for (kind, value) in [
        (identifier::MAC, "00:00:5e:00:53:01"),
        (identifier::SERIAL, "890:S1"),
    ] {
        let mut device = endpoint("e", FRITZ_BOX_MAC);
        device.identifiers.push(Identifier::of(kind, value));
        let (far, placeholders) = fritz_box_ends_at(&[device]);
        assert_eq!(
            far,
            EndDevice::Placeholder("chassis-id:00:00:5e:00:53:af".into()),
            "{kind}"
        );
        assert_eq!(placeholders, ["chassis-id:00:00:5e:00:53:af"], "{kind}");
    }
}

// Verifies: API-neighbours-end-at-their-endpoint G-5 G-8 Q-3
/// A device known by weak identifiers alone that a query joined: it was asked at an address, which
/// it holds, and it gave its name. The report finds no endpoint in it.
#[test]
fn a_neighbour_whose_chassis_id_is_the_learned_mac_of_an_endpoint_a_query_joined_is_a_placeholder()
{
    let mut device = endpoint("e", FRITZ_BOX_MAC);
    device.identifiers.extend([
        Identifier::of(identifier::ADDRESS, "192.0.2.60"),
        Identifier::of(identifier::NAME, "printer"),
    ]);
    device.address_history = vec![AddressSeen {
        address: "192.0.2.60".into(),
        ..AddressSeen::default()
    }];
    let (far, placeholders) = fritz_box_ends_at(&[device]);
    assert_eq!(
        far,
        EndDevice::Placeholder("chassis-id:00:00:5e:00:53:af".into())
    );
    assert_eq!(placeholders, ["chassis-id:00:00:5e:00:53:af"]);
}

// Verifies: API-neighbours-end-at-their-endpoint G-5 G-8 Q-3
/// A device that a query joined at an address another device was asked at later: it holds the
/// address no longer, and its query gave no name, so it holds no identifier but its `learned-mac`.
/// The address it was asked at still shows the query, and the report finds no endpoint in it.
#[test]
fn an_endpoint_asked_at_an_address_ends_no_report_of_its_learned_mac() {
    let mut device = endpoint("e", FRITZ_BOX_MAC);
    device.address_history = vec![AddressSeen {
        address: "192.0.2.60".into(),
        ..AddressSeen::default()
    }];
    let (far, placeholders) = fritz_box_ends_at(&[device]);
    assert_eq!(
        far,
        EndDevice::Placeholder("chassis-id:00:00:5e:00:53:af".into())
    );
    assert_eq!(placeholders, ["chassis-id:00:00:5e:00:53:af"]);
}

// Verifies: API-neighbours-end-at-their-endpoint G-5 G-8 Q-3
/// A report whose management address a device holds, and whose chassis ID that device does not
/// contradict, is a report of a neighbour that device holds: its link ends at that device, though
/// an endpoint holds its chassis ID as its `learned-mac`.
#[test]
fn a_neighbour_whose_address_names_a_device_ends_at_that_device_beside_the_endpoint_of_its_chassis_id()
 {
    let neighbour = Neighbor {
        management_addresses: vec!["192.0.2.70".into()],
        ..fritz_box()
    };
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.50", &neighbour);
    let topology = seen.derive(&[
        zyxel(),
        endpoint("e", FRITZ_BOX_MAC),
        Device {
            identifiers: vec![Identifier::of(identifier::ADDRESS, "192.0.2.70")],
            ..device("d", "192.0.2.70", &[])
        },
    ]);
    assert_eq!(topology.links.len(), 1, "{topology:#?}");
    assert_eq!(topology.links[0].ends[0], end("zyxel", 23, "eth22"));
    assert_eq!(topology.links[0].ends[1].device, known("d"));
    assert!(topology.placeholders.is_empty(), "{topology:#?}");
}

/// A device whose interface named "23" is not interface 23.
fn misnumbered() -> Device {
    device("m", "192.0.2.60", &[(5, "23"), (23, "eth22")])
}

// Verifies: G-8
#[test]
fn a_local_port_resolves_by_name_before_index() {
    let mut seen = Observations::default();
    seen.report(
        "r1",
        "192.0.2.50",
        &sees(port("eth23", port_id::LOCAL), "b", named("ge2")),
    )
    .report(
        "r1",
        "192.0.2.60",
        &sees(port("23", port_id::LOCAL), "b", named("ge1")),
    );
    let topology = seen.derive(&[zyxel(), misnumbered(), b()]);
    assert_eq!(topology.links[0].ends[0], end("zyxel", 24, "eth23"));
    assert_eq!(topology.links[1].ends[0], end("m", 5, "23"));
}

// Verifies: G-8
#[test]
fn a_neighbour_port_resolves_against_the_neighbours_interfaces() {
    let mut seen = Observations::default();
    seen.report(
        "r1",
        "192.0.2.1",
        &sees(named("ge1"), "b", port("2", port_id::LOCAL)),
    );
    let topology = seen.derive(&[a(), b()]);
    assert_eq!(topology.links[0].ends[1], end("b", 2, "ge2"));
}

// Verifies: G-8
#[test]
fn a_port_named_by_a_mac_resolves_to_the_interface_of_that_mac() {
    let mut with_mac = b();
    with_mac.interfaces[1].mac = "00:00:5e:00:53:02".into();
    let mut seen = Observations::default();
    seen.report(
        "r1",
        "192.0.2.1",
        &sees(
            named("ge1"),
            "b",
            Reported {
                description: "LAN:2".into(),
                ..port("00:00:5e:00:53:02", port_id::MAC)
            },
        ),
    );
    let topology = seen.derive(&[a(), with_mac]);
    assert_eq!(topology.links[0].ends[1], end("b", 2, "ge2"));
}

// Verifies: G-8
#[test]
fn a_port_without_an_identifier_is_shown_by_its_description() {
    let unnamed = Reported {
        description: "LAN:4".into(),
        ..Reported::default()
    };
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.1", &sees(named("ge1"), "b", unnamed));
    let topology = seen.derive(&[a()]);
    assert_eq!(topology.links[0].ends[1].port.name, "LAN:4");
}

// Verifies: G-5 G-8
#[test]
fn an_identifier_several_devices_hold_names_none() {
    let mut twin = c();
    twin.identifiers[0] = Identifier::of(identifier::ADDRESS, "192.0.2.2");
    let neighbour = Neighbor {
        chassis_id: String::new(),
        management_addresses: vec!["192.0.2.2".into()],
        ..sees(named("ge1"), "b", named("ge2"))
    };
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.1", &neighbour);
    let topology = seen.derive(&[a(), b(), twin]);
    assert_eq!(
        topology.links[0].ends[1].device,
        EndDevice::Placeholder("address:192.0.2.2".into())
    );
}

// Verifies: G-8
#[test]
fn a_report_that_does_not_decode_or_names_no_device_is_dropped() {
    let mut seen = Observations::default();
    seen.add("r1", "192.0.2.1", kinds::NEIGHBOR, true, vec![0xff]);
    seen.report("r1", "192.0.2.99", &sees(named("ge1"), "b", named("ge2")));
    let topology = seen.derive(&[a(), b()]);
    assert_eq!(topology, Topology::default());
}

/// An end set by hand at a device, by its identifier or an alias, and a port by its index, 0 for
/// none, and its name.
fn at_device(device: &str, interface: u32, name: &str) -> HandEnd {
    HandEnd {
        device: device.into(),
        placeholder: String::new(),
        port: Some(HandPort {
            interface,
            name: name.into(),
        }),
    }
}

/// An end set by hand at a placeholder, by its identifier, and a port by its name.
fn at_placeholder(placeholder: &str, name: &str) -> HandEnd {
    HandEnd {
        device: String::new(),
        placeholder: placeholder.into(),
        port: Some(HandPort {
            interface: 0,
            name: name.into(),
        }),
    }
}

/// The links between the two devices, in either order.
fn between<'t>(topology: &'t Topology, one: &str, other: &str) -> Vec<&'t Link> {
    let (one, other) = (known(one), known(other));
    topology
        .links
        .iter()
        .filter(|l| {
            let ends = [&l.ends[0].device, &l.ends[1].device];
            ends == [&one, &other] || ends == [&other, &one]
        })
        .collect()
}

// Verifies: ARC-hand-set-links-are-corrections G-13 Q-3
#[test]
fn a_link_set_by_hand_is_listed_by_hand_with_its_correction_as_evidence() {
    let mut seen = Observations::default();
    seen.by_hand(at_device("a", 1, ""), at_device("b", 0, "ge2"));
    let topology = seen.derive(&[a(), b()]);
    assert_eq!(
        topology.links,
        [Link {
            ends: [end("a", 1, "ge1"), end("b", 2, "ge2")],
            state: State::ByHand,
            evidence: vec!["o0".into()],
            port_hints: Vec::new(),
        }]
    );
}

// Verifies: ARC-hand-set-links-are-corrections Q-3
#[test]
fn a_derived_link_with_the_same_two_ends_joins_its_reports_to_the_evidence() {
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.1", &sees(named("ge1"), "b", named("ge2")))
        .report("r1", "192.0.2.2", &sees(named("ge2"), "a", named("ge1")))
        .by_hand(at_device("b", 2, "ge2"), at_device("a", 1, "ge1"));
    let topology = seen.derive(&[a(), b()]);
    assert_eq!(topology.links.len(), 1, "{:#?}", topology.links);
    let link = &topology.links[0];
    assert_eq!(link.state, State::ByHand);
    let mut evidence = link.evidence.clone();
    evidence.sort();
    assert_eq!(evidence, ["o0", "o1", "o2"]);
}

// Verifies: ARC-hand-set-links-are-corrections G-13
#[test]
fn a_derived_link_at_either_port_to_another_end_is_not_listed_and_its_placeholder_is() {
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.1", &sees(named("ge1"), "z", named("ge9")))
        .report("r1", "192.0.2.3", &sees(named("ge1"), "b", named("ge1")))
        .by_hand(at_device("a", 1, "ge1"), at_device("b", 1, "ge1"));
    let topology = seen.derive(&[a(), b(), c()]);
    let states: Vec<_> = topology.links.iter().map(summary).collect();
    assert_eq!(states, [(known("a"), known("b"), State::ByHand)]);
    assert_eq!(topology.links[0].evidence, ["o2"]);
    let placeholders: Vec<_> = topology.placeholders.iter().map(|p| &p.id).collect();
    assert_eq!(placeholders, [&format!("chassis-id:{}", chassis("z"))]);
    let ports: Vec<_> = topology
        .ports
        .iter()
        .map(|p| (p.device.0.as_str(), p.port.name.as_str()))
        .collect();
    assert_eq!(ports, [("a", "ge1"), ("c", "ge1")]);
}

// Verifies: ARC-hand-set-links-are-corrections G-13
#[test]
fn of_two_corrections_of_the_same_ends_the_later_counts() {
    let mut seen = Observations::default();
    seen.by_hand(at_device("a", 1, "ge1"), at_device("b", 2, "ge2"))
        .by_hand(at_device("b", 2, "ge2"), at_device("a", 1, "ge1"))
        .by_hand_with(
            LinkAction::Unspecified,
            at_device("a", 1, "ge1"),
            at_device("b", 2, "ge2"),
        );
    let topology = seen.derive(&[a(), b()]);
    assert_eq!(topology.links.len(), 1, "{:#?}", topology.links);
    assert_eq!(topology.links[0].evidence, ["o1"]);
    assert_eq!(topology.links[0].state, State::ByHand);
}

// Verifies: ARC-hand-set-links-are-corrections G-13
#[test]
fn of_two_corrections_that_share_a_port_the_later_counts() {
    let mut seen = Observations::default();
    seen.by_hand(at_device("a", 1, "ge1"), at_device("b", 1, "ge1"))
        .by_hand(at_device("c", 1, "ge1"), at_device("a", 0, "ge1"));
    let topology = seen.derive(&[a(), b(), c()]);
    let states: Vec<_> = topology.links.iter().map(summary).collect();
    assert_eq!(states, [(known("a"), known("c"), State::ByHand)]);
    assert_eq!(topology.links[0].evidence, ["o1"]);
}

// Verifies: ARC-hand-set-links-are-corrections G-13
#[test]
fn a_correction_overruled_at_a_port_stays_overruled_when_its_overruler_is_overruled_in_turn() {
    let d = device("d", "192.0.2.4", &[(1, "ge1")]);
    let mut seen = Observations::default();
    seen.by_hand(at_device("a", 1, "ge1"), at_device("b", 1, "ge1"))
        .by_hand(at_device("a", 1, "ge1"), at_device("c", 1, "ge1"))
        .by_hand(at_device("c", 1, "ge1"), at_device("d", 1, "ge1"));
    let topology = seen.derive(&[a(), b(), c(), d]);
    let states: Vec<_> = topology.links.iter().map(summary).collect();
    assert_eq!(states, [(known("c"), known("d"), State::ByHand)]);
    assert_eq!(topology.links[0].evidence, ["o2"]);
}

// Verifies: ARC-hand-set-links-are-corrections G-13
#[test]
fn of_two_corrections_of_the_same_ends_the_later_by_time_counts_though_stored_first() {
    let mut seen = Observations::default();
    seen.by_hand(at_device("a", 1, "ge1"), at_device("b", 2, "ge2"))
        .by_hand(at_device("b", 2, "ge2"), at_device("a", 1, "ge1"));
    seen.0[1].observed_at_ms = seen.0[0].observed_at_ms - 1;
    let topology = seen.derive(&[a(), b()]);
    assert_eq!(topology.links.len(), 1, "{:#?}", topology.links);
    assert_eq!(topology.links[0].evidence, ["o0"]);
}

// Verifies: ARC-hand-set-links-are-corrections G-13
#[test]
fn of_two_corrections_that_share_a_port_the_later_by_time_counts_though_stored_first() {
    let mut seen = Observations::default();
    seen.by_hand(at_device("a", 1, "ge1"), at_device("b", 1, "ge1"))
        .by_hand(at_device("c", 1, "ge1"), at_device("a", 0, "ge1"));
    seen.0[1].observed_at_ms = seen.0[0].observed_at_ms - 1;
    let topology = seen.derive(&[a(), b(), c()]);
    let states: Vec<_> = topology.links.iter().map(summary).collect();
    assert_eq!(states, [(known("a"), known("b"), State::ByHand)]);
    assert_eq!(topology.links[0].evidence, ["o0"]);
}

// Verifies: ARC-hand-set-links-are-corrections
#[test]
fn a_correction_whose_two_ends_resolve_to_one_port_names_no_link() {
    let mut seen = Observations::default();
    seen.by_hand(at_device("a", 1, ""), at_device("a", 0, "ge1"));
    let topology = seen.derive(&[a()]);
    assert_eq!(topology.links, []);
}

// Verifies: ARC-hand-set-links-are-corrections
#[test]
fn a_correction_whose_two_ends_resolve_to_one_port_overrules_nothing() {
    let mut seen = Observations::default();
    seen.by_hand(at_device("a", 1, "ge1"), at_device("b", 1, "ge1"))
        .by_hand(at_device("a", 1, ""), at_device("a", 0, "ge1"));
    let topology = seen.derive(&[a(), b()]);
    assert_eq!(topology.links.len(), 1, "{:#?}", topology.links);
    assert_eq!(topology.links[0].evidence, ["o0"]);
}

// Verifies: ARC-hand-set-links-are-corrections
#[test]
fn a_correction_that_does_not_decode_counts_for_nothing() {
    let mut seen = Observations::default();
    seen.by_hand(at_device("a", 1, "ge1"), at_device("b", 1, "ge1"))
        .add("", "", kinds::LINK_CORRECTION, false, vec![0xff]);
    let topology = seen.derive(&[a(), b()]);
    assert_eq!(topology.links.len(), 1, "{:#?}", topology.links);
    assert_eq!(topology.links[0].evidence, ["o0"]);
}

// Verifies: ARC-hand-set-links-are-corrections
#[test]
fn a_correction_without_its_second_end_counts_for_nothing() {
    let mut seen = Observations::default();
    seen.by_hand(at_device("a", 1, "ge1"), at_device("b", 1, "ge1"));
    let mut payload = LinkCorrection {
        first: Some(at_device("a", 1, "ge1")),
        ..LinkCorrection::default()
    };
    payload.set_action(LinkAction::Set);
    seen.add(
        "",
        "",
        kinds::LINK_CORRECTION,
        false,
        payload.encode_to_vec(),
    );
    let topology = seen.derive(&[a(), b()]);
    let states: Vec<_> = topology.links.iter().map(summary).collect();
    assert_eq!(states, [(known("a"), known("b"), State::ByHand)]);
    assert_eq!(topology.links[0].evidence, ["o0"]);
}

// Verifies: ARC-hand-set-links-are-corrections
#[test]
fn a_correction_with_an_end_that_names_neither_device_nor_placeholder_names_no_link() {
    let mut seen = Observations::default();
    seen.by_hand(at_device("a", 1, "ge1"), at_device("", 1, "ge1"));
    let topology = seen.derive(&[a()]);
    assert_eq!(topology.links, []);
}

// Verifies: ARC-hand-set-links-are-corrections
#[test]
fn a_port_that_resolves_to_nothing_and_has_no_name_is_shown_by_its_index() {
    let mut seen = Observations::default();
    seen.by_hand(at_device("a", 1, "ge1"), at_device("gone", 7, ""));
    let topology = seen.derive(&[a()]);
    assert_eq!(topology.links.len(), 1, "{:#?}", topology.links);
    assert_eq!(
        topology.links[0].ends[1],
        End {
            device: known("gone"),
            port: PortRef {
                interface: None,
                name: "7".into(),
            },
        }
    );
}

// Verifies: ARC-hand-set-links-are-corrections G-8
#[test]
fn a_placeholder_end_goes_to_the_device_that_later_holds_its_identifier() {
    let placeholder = format!("chassis-id:{}", chassis("b"));
    let mut seen = Observations::default();
    seen.by_hand(
        at_device("a", 1, "ge1"),
        at_placeholder(&placeholder, "ge2"),
    );
    let before = seen.derive(&[a()]);
    assert_eq!(before.links.len(), 1);
    assert_eq!(
        before.links[0].ends[1],
        End {
            device: EndDevice::Placeholder(placeholder.clone()),
            port: PortRef {
                interface: None,
                name: "ge2".into(),
            },
        }
    );
    assert_eq!(before.links[0].state, State::ByHand);

    let after = seen.derive(&[a(), b()]);
    assert_eq!(
        after.links[0].ends,
        [end("a", 1, "ge1"), end("b", 2, "ge2")]
    );
}

// Verifies: ARC-hand-set-links-are-corrections G-8
#[test]
fn a_placeholder_end_at_an_ipv4_mapped_address_goes_to_the_device_at_the_ipv4_address() {
    let mut seen = Observations::default();
    seen.by_hand(
        at_device("a", 1, "ge1"),
        at_placeholder("address:::ffff:192.0.2.10", "ge2"),
    );
    let d = device("d", "192.0.2.10", &[(2, "ge2")]);
    let topology = seen.derive(&[a(), d]);
    assert_eq!(
        topology.links[0].ends,
        [end("a", 1, "ge1"), end("d", 2, "ge2")],
        "{topology:#?}"
    );
}

// Verifies: ARC-hand-set-links-are-corrections G-8
#[test]
fn a_placeholder_end_at_a_zoned_address_goes_to_the_device_at_the_address_without_the_zone() {
    let mut seen = Observations::default();
    seen.by_hand(
        at_device("a", 1, "ge1"),
        at_placeholder("address:2001:db8::10%eth0", "ge2"),
    );
    let d = device("d", "2001:db8::10", &[(2, "ge2")]);
    let topology = seen.derive(&[a(), d]);
    assert_eq!(
        topology.links[0].ends,
        [end("a", 1, "ge1"), end("d", 2, "ge2")],
        "{topology:#?}"
    );
}

// Verifies: ARC-hand-set-links-are-corrections G-8
#[test]
fn a_placeholder_end_at_an_ipv4_mapped_address_goes_first_to_the_device_that_holds_it_as_written() {
    let mut seen = Observations::default();
    seen.by_hand(
        at_device("a", 1, "ge1"),
        at_placeholder("address:::ffff:192.0.2.10", "ge2"),
    );
    let mapped = device("m", "::ffff:192.0.2.10", &[(2, "ge2")]);
    let topology = seen.derive(&[a(), mapped.clone()]);
    assert_eq!(
        topology.links[0].ends,
        [end("a", 1, "ge1"), end("m", 2, "ge2")],
        "{topology:#?}"
    );

    // A device at the IPv4 address does not take the end from the one that holds it as written.
    let d = device("d", "192.0.2.10", &[(2, "ge2")]);
    let topology = seen.derive(&[a(), d, mapped]);
    assert_eq!(
        topology.links[0].ends,
        [end("a", 1, "ge1"), end("m", 2, "ge2")],
        "{topology:#?}"
    );
}

// Verifies: ARC-hand-set-links-are-corrections G-8
#[test]
fn a_placeholder_end_at_an_ipv4_mapped_address_no_device_holds_joins_the_reports_at_its_ipv4_address()
 {
    let neighbour = Neighbor {
        chassis_id: String::new(),
        management_addresses: vec!["::ffff:192.0.2.10".into()],
        ..sees(named("ge1"), "", named("ge1"))
    };
    let mut seen = Observations::default();
    seen.report("r1", "192.0.2.1", &neighbour).by_hand(
        at_device("a", 1, "ge1"),
        at_placeholder("address:::ffff:192.0.2.10", "ge1"),
    );
    let topology = seen.derive(&[a()]);
    assert_eq!(topology.links.len(), 1, "{topology:#?}");
    let link = &topology.links[0];
    assert_eq!(link.state, State::ByHand);
    assert_eq!(
        link.ends,
        [
            end("a", 1, "ge1"),
            End {
                device: EndDevice::Placeholder("address:192.0.2.10".into()),
                port: PortRef {
                    interface: None,
                    name: "ge1".into(),
                },
            }
        ]
    );
    let mut evidence = link.evidence.clone();
    evidence.sort();
    assert_eq!(evidence, ["o0", "o1"]);

    assert_eq!(placeholder_ids(&topology), ["address:192.0.2.10"]);
    for end in topology.links.iter().flat_map(|l| &l.ends) {
        if let EndDevice::Placeholder(id) = &end.device {
            assert!(
                placeholder_ids(&topology).contains(&id.as_str()),
                "{topology:#?}"
            );
        }
    }
}

// Verifies: ARC-hand-set-links-are-corrections G-8
#[test]
fn a_placeholder_end_at_a_zoned_address_no_device_holds_is_the_placeholder_of_the_address_without_the_zone()
 {
    let mut seen = Observations::default();
    seen.by_hand(
        at_device("a", 1, "ge1"),
        at_placeholder("address:2001:db8::10%eth0", "ge2"),
    );
    let topology = seen.derive(&[a()]);
    assert_eq!(topology.links.len(), 1, "{topology:#?}");
    assert_eq!(
        topology.links[0].ends[1].device,
        EndDevice::Placeholder("address:2001:db8::10".into())
    );
}

// Verifies: ARC-hand-set-links-are-corrections G-8
#[test]
fn a_placeholder_end_at_a_chassis_id_no_device_holds_stays_as_written() {
    let mut seen = Observations::default();
    seen.by_hand(
        at_device("a", 1, "ge1"),
        at_placeholder("chassis-id:::ffff:192.0.2.10", "ge2"),
    );
    let topology = seen.derive(&[a()]);
    assert_eq!(topology.links.len(), 1, "{topology:#?}");
    assert_eq!(
        topology.links[0].ends[1].device,
        EndDevice::Placeholder("chassis-id:::ffff:192.0.2.10".into())
    );
}

// Verifies: ARC-hand-set-links-are-corrections G-8
#[test]
fn two_placeholder_ends_that_differ_only_in_the_form_of_the_address_share_its_port() {
    let mut seen = Observations::default();
    seen.by_hand(
        at_device("a", 1, "ge1"),
        at_placeholder("address:::ffff:192.0.2.10", "ge1"),
    )
    .by_hand(
        at_device("a", 2, "ge2"),
        at_placeholder("address:192.0.2.10", "ge1"),
    );
    let topology = seen.derive(&[a()]);
    assert_eq!(
        topology.links,
        [Link {
            ends: [
                end("a", 2, "ge2"),
                End {
                    device: EndDevice::Placeholder("address:192.0.2.10".into()),
                    port: PortRef {
                        interface: None,
                        name: "ge1".into(),
                    },
                }
            ],
            state: State::ByHand,
            evidence: vec!["o1".into()],
            port_hints: Vec::new(),
        }]
    );
}

// Verifies: ARC-hand-set-links-are-corrections G-8
#[test]
fn a_placeholder_end_at_an_address_that_is_no_ip_address_no_device_holds_stays_as_written() {
    let mut seen = Observations::default();
    seen.by_hand(
        at_device("a", 1, "ge1"),
        at_placeholder("address:not-an-ip", "ge2"),
    );
    let topology = seen.derive(&[a()]);
    assert_eq!(topology.links.len(), 1, "{topology:#?}");
    assert_eq!(
        topology.links[0].ends[1].device,
        EndDevice::Placeholder("address:not-an-ip".into())
    );
}

// Verifies: ARC-hand-set-links-are-corrections G-8
#[test]
fn a_placeholder_end_without_a_kind_no_device_holds_stays_as_written_and_is_listed() {
    let mut seen = Observations::default();
    seen.by_hand(at_device("a", 1, "ge1"), at_placeholder("unnamed", "ge2"));
    let topology = seen.derive(&[a()]);
    assert_eq!(topology.links.len(), 1, "{topology:#?}");
    let link = &topology.links[0];
    assert_eq!(link.state, State::ByHand);
    assert_eq!(
        link.ends[1].device,
        EndDevice::Placeholder("unnamed".into())
    );
}

// Verifies: ARC-hand-set-links-are-corrections G-8
#[test]
fn a_device_end_goes_to_the_device_that_holds_it_as_an_alias_and_one_no_device_holds_stays() {
    let mut merged = b();
    merged.aliases.push(Alias {
        id: DeviceId("b-old".into()),
        ..Alias::default()
    });
    let mut seen = Observations::default();
    seen.by_hand(at_device("b-old", 2, ""), at_device("a", 0, "ge3"))
        .by_hand(at_device("a", 2, "ge2"), at_device("gone", 7, "port 7"));
    let topology = seen.derive(&[a(), merged]);
    assert_eq!(between(&topology, "a", "b").len(), 1, "{topology:#?}");
    assert_eq!(
        between(&topology, "a", "b")[0].ends,
        [end("a", 3, "ge3"), end("b", 2, "ge2")]
    );
    let gone = between(&topology, "a", "gone");
    assert_eq!(gone.len(), 1, "{topology:#?}");
    assert_eq!(
        gone[0].ends,
        [
            end("a", 2, "ge2"),
            End {
                device: known("gone"),
                port: PortRef {
                    interface: None,
                    name: "port 7".into(),
                },
            }
        ]
    );
}

// Verifies: ARC-hand-set-links-are-corrections G-17
#[test]
fn a_silent_device_leaves_a_link_set_by_hand_in_its_state() {
    let mut seen = Observations::default();
    seen.by_hand(at_device("a", 1, "ge1"), at_device("b", 1, "ge1"))
        .failure("r1", "192.0.2.2")
        .failure("r2", "192.0.2.2");
    let topology = seen.derive(&[a(), b()]);
    assert_eq!(topology.links.len(), 1);
    assert_eq!(topology.links[0].state, State::ByHand);
}

/// The recordings of the Zyxel GS1915-26HPv2, by SNMPv2c and by SNMPv3, each by its file name.
const RECORDINGS: [(&str, &str); 2] = [
    (
        "zyxel-gs1915-26hpv2.v2c.hex",
        include_str!("../../simulator/recorded/zyxel-gs1915-26hpv2.v2c.hex"),
    ),
    (
        "zyxel-gs1915-26hpv2.v3.hex",
        include_str!("../../simulator/recorded/zyxel-gs1915-26hpv2.v3.hex"),
    ),
];

/// The observations of a recording, as `simulator record` wrote them, anonymized, in the order
/// stored, and the switch as the inventory lists it from them: known by the identifiers its
/// observations name, with the interfaces it recorded. A domain module derives no other's devices,
/// so the test builds it.
fn recorded_zyxel(recording: &str) -> (Vec<Observation>, Device) {
    let observations: Vec<Observation> = recording
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| {
            let bytes: Vec<u8> = (0..line.len())
                .step_by(2)
                .map(|i| u8::from_str_radix(&line[i..i + 2], 16).unwrap())
                .collect();
            Observation::decode(bytes.as_slice()).unwrap()
        })
        .collect();
    let interface = Some(Kind::of(kinds::INTERFACE.0, kinds::INTERFACE.1));
    let device = Device {
        id: DeviceId(RECORDED.into()),
        scope: "lab".into(),
        identifiers: observations[0].subject.clone(),
        interfaces: observations
            .iter()
            .filter(|o| o.kind == interface)
            .map(|o| Interface::decode(o.payload.as_slice()).unwrap())
            .collect(),
        ..Device::default()
    };
    (observations, device)
}

/// The identifier the inventory gives the recorded switch, by its engine ID.
const RECORDED: &str = "lab/engine-id=8000037a03020000000001";

/// The topology of a recording.
fn recorded_topology(recording: &str) -> Topology {
    recorded_topology_with(recording, &[])
}

/// The topology of a recording, of the switch and the devices given.
fn recorded_topology_with(recording: &str, devices: &[Device]) -> Topology {
    let (observations, zyxel) = recorded_zyxel(recording);
    let derived = Links.derive(&DeriveInput {
        scope: "lab".into(),
        observations,
        devices: std::iter::once(zyxel)
            .chain(devices.iter().cloned())
            .collect(),
        ..DeriveInput::default()
    });
    assert!(derived.devices.is_empty(), "the topology derives no device");
    derived.topology
}

// Verifies: G-8 Q-6
/// R2 from each recording: the neighbour is seen at the local port 23, which is ifIndex 23, named
/// by the number one below.
#[test]
fn r2_the_recorded_local_port_resolves_to_its_interface_and_takes_no_name_from_its_number() {
    for (file, recording) in RECORDINGS {
        let topology = recorded_topology(recording);
        assert_eq!(
            topology.links[0].ends[0],
            end(RECORDED, 23, "eth22"),
            "{file}"
        );
    }
}

// Verifies: G-8 Q-6
#[test]
fn r3_the_recorded_neighbour_port_named_by_a_mac_is_shown_by_its_description() {
    for (file, recording) in RECORDINGS {
        let topology = recorded_topology(recording);
        assert_eq!(
            topology.links[0].ends[1].port,
            PortRef {
                interface: None,
                name: "LAN:3".into(),
            },
            "{file}"
        );
    }
}

// Verifies: API-neighbours-end-at-their-endpoint G-8 Q-3 Q-6
/// R4 from each recording: the neighbour at port 23 is not queried, and the switch learned its
/// chassis MAC address there. The inventory lists it as the endpoint of that MAC address, and the
/// report's one-sided link ends at that endpoint; no placeholder holds it.
#[test]
fn r4_the_recorded_neighbour_that_is_not_queried_ends_at_its_endpoint_at_a_one_sided_link() {
    let neighbour = "lab/learned-mac=02:00:00:00:00:02";
    let endpoint = Device {
        id: DeviceId(neighbour.into()),
        scope: "lab".into(),
        identifiers: vec![Identifier::of(identifier::LEARNED_MAC, "02:00:00:00:00:02")],
        ..Device::default()
    };
    for (file, recording) in RECORDINGS {
        let topology = recorded_topology_with(recording, std::slice::from_ref(&endpoint));
        assert_eq!(topology.links.len(), 1, "{file}");
        assert_eq!(topology.links[0].state, State::OneSided, "{file}");
        assert_eq!(
            topology.links[0].ends[0],
            end(RECORDED, 23, "eth22"),
            "{file}"
        );
        assert_eq!(topology.links[0].ends[1].device, known(neighbour), "{file}");
        assert!(topology.placeholders.is_empty(), "{file}: {topology:#?}");
    }
}

// Verifies: G-8 Q-6
/// R5 from each recording: the three ports described other than the uplink have no neighbour, and
/// derive no link and no port of the topology.
#[test]
fn r5_the_recorded_port_descriptions_alone_derive_no_link() {
    for (file, recording) in RECORDINGS {
        let (_, zyxel) = recorded_zyxel(recording);
        let described = zyxel
            .interfaces
            .iter()
            .filter(|i| !i.description.is_empty() && i.description != "Uplink")
            .count();
        assert_eq!(described, 3, "{file}");
        let topology = recorded_topology(recording);
        assert_eq!(topology.links.len(), 1, "{file}");
        let ports: Vec<_> = topology
            .ports
            .iter()
            .map(|p| (p.port.name.as_str(), p.description.as_str()))
            .collect();
        assert_eq!(ports, [("eth22", "Uplink")], "{file}");
    }
}
