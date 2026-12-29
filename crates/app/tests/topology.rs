//! The links of the topology through the observation intake, on the core wired as `app` wires it,
//! against a repository in memory and one on a SQLite file: the core derives the topology of a
//! scope after its inventory, from the devices of the same batch, and the repository lists the
//! links it stored (ARC-topology-derives-after-the-inventory).

use std::sync::Arc;

use adapter_memory::MemoryRepository;
use adapter_sqlite::{SqliteRepository, SystemClock};
use core_app::{
    Core, DeriveScope, DeviceFilter, LinkFilter, ObservationIntake, ObservationQuery, Page,
    Repository,
};
use core_model::kinds::{self, identifier, port_id};
use core_model::schema::collect::failure::v1::Failure;
use core_model::schema::inventory::interface::v1::Interface;
use core_model::schema::inventory::system::v1::System;
use core_model::schema::topology::correction::v1::{
    Correction as LinkCorrection, End as HandEnd, Port as HandPort, correction::Action,
};
use core_model::schema::topology::forwarding::v1::Forwarding;
use core_model::schema::topology::neighbor::v1::{Neighbor, Port};
use core_model::topology::PortRef;
use core_model::topology::{EndDevice, Link, State, Topology};
use core_model::{Batch, DeviceId, Identifier, Kind, Name, Observation, Scope, Source};
use prost::Message;
use tempfile::TempDir;

/// A core wired by `app` on a repository the test reads as well.
struct Wired {
    core: Core,
    repository: Arc<dyn Repository>,
    _dir: Option<TempDir>,
}

/// Defines the scope `lab`, which the intake requires of every observation.
fn define_lab(repository: &Arc<dyn Repository>) {
    repository
        .define_scope(&Scope::named(Name::new("lab").unwrap()))
        .unwrap();
}

fn in_memory() -> Wired {
    let repository: Arc<dyn Repository> = Arc::new(MemoryRepository::new());
    define_lab(&repository);
    Wired {
        core: Core::new(repository.clone(), app::derivers()),
        repository,
        _dir: None,
    }
}

fn on_sqlite() -> Wired {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("scout.db");
    let repository: Arc<dyn Repository> =
        Arc::new(SqliteRepository::open(&path, Arc::new(SystemClock)).unwrap());
    define_lab(&repository);
    Wired {
        core: Core::new(repository.clone(), app::derivers()),
        repository,
        _dir: Some(dir),
    }
}

/// The batches of the runs, one per device and run, as a source sends them: the neighbour tables
/// of one device and run in one batch (ARC-topology-derives-after-the-inventory §6).
struct Run {
    run: String,
    address: String,
    observations: Vec<Observation>,
}

impl Run {
    /// A device at `address` answering in `run`: its system and its interfaces `ge1` to `ge3`.
    fn of(run: &str, address: &str) -> Self {
        let mut this = Self {
            run: run.into(),
            address: address.into(),
            observations: Vec::new(),
        };
        let system = System {
            name: format!("sw-{address}"),
            ..System::default()
        };
        this.add(kinds::SYSTEM, false, system.encode_to_vec());
        for index in 1..=3 {
            let interface = Interface {
                index,
                name: format!("ge{index}"),
                ..Interface::default()
            };
            this.add(kinds::INTERFACE, true, interface.encode_to_vec());
        }
        this
    }

    fn add(&mut self, kind: (&str, u32), complete: bool, payload: Vec<u8>) {
        let n = self.observations.len();
        self.observations.push(Observation {
            id: format!("{}/{}/{n}", self.run, self.address),
            source: Some(Source {
                collector: "c1".into(),
                adapter: "test".into(),
                run: self.run.clone(),
            }),
            observed_at_ms: 1_766_400_000_000,
            scope: "lab".into(),
            subject: vec![Identifier::of(identifier::ADDRESS, &self.address)],
            kind: Some(Kind::of(kind.0, kind.1)),
            complete,
            payload,
        });
    }

    /// A neighbour at `address`, seen by `protocol` at local port `local`, at its port `remote`,
    /// in a table read to its end when `complete`.
    fn sees(
        mut self,
        protocol: &str,
        local: &str,
        address: &str,
        remote: &str,
        complete: bool,
    ) -> Self {
        let named = |id: &str| Port {
            id: id.into(),
            id_type: port_id::INTERFACE_NAME.into(),
            ..Port::default()
        };
        let neighbor = Neighbor {
            protocol: protocol.into(),
            local_port: Some(named(local)),
            management_addresses: vec![address.into()],
            port: Some(named(remote)),
            ..Neighbor::default()
        };
        self.add(kinds::NEIGHBOR, complete, neighbor.encode_to_vec());
        self
    }

    /// Its forwarding table, read to its end, holds the MAC address learned at the interface
    /// `ge<interface>`.
    fn learns(mut self, mac: &str, interface: u32) -> Self {
        let entry = Forwarding {
            mac: mac.into(),
            interface_index: interface,
            bridge_port: interface,
            vlan: 0,
            status: kinds::forwarding_status::LEARNED.into(),
        };
        self.add(kinds::FORWARDING, true, entry.encode_to_vec());
        self
    }

    /// The table of `protocol` read to its end with no rows: a complete, empty list.
    fn sees_none(mut self, protocol: &str) -> Self {
        let neighbor = Neighbor {
            protocol: protocol.into(),
            ..Neighbor::default()
        };
        self.add(kinds::NEIGHBOR, true, neighbor.encode_to_vec());
        self
    }

    /// The query answered without a failure: the complete, empty failure list the collector adds.
    fn answers(mut self) -> Self {
        let empty = Failure {
            target: self.address.clone(),
            answered: true,
            ..Failure::default()
        };
        self.add(kinds::FAILURE, true, empty.encode_to_vec());
        self
    }

    /// A device at `address` that did not answer in `run`: its failure list alone.
    fn fails(run: &str, address: &str) -> Self {
        let mut this = Self {
            run: run.into(),
            address: address.into(),
            observations: Vec::new(),
        };
        let failure = Failure {
            target: address.into(),
            step: "system".into(),
            reason: "timeout".into(),
            answered: false,
        };
        this.add(kinds::FAILURE, true, failure.encode_to_vec());
        this
    }

    /// The identifier of its last observation, a neighbour it reports.
    fn last(&self) -> String {
        self.observations
            .last()
            .expect("one observation")
            .id
            .clone()
    }

    fn batch(&self) -> Batch {
        Batch {
            observations: self.observations.clone(),
        }
    }
}

const A: &str = "192.0.2.1";
const B: &str = "192.0.2.2";
const C: &str = "192.0.2.3";
const D: &str = "192.0.2.4";

impl Wired {
    /// Each run in a batch of its own.
    fn submit(&self, runs: &[&Run]) {
        for run in runs {
            self.core.submit(run.batch()).unwrap();
        }
    }

    /// All runs in one batch.
    fn submit_together(&self, runs: &[&Run]) {
        let observations = runs
            .iter()
            .flat_map(|run| run.batch().observations)
            .collect();
        self.core.submit(Batch { observations }).unwrap();
    }

    /// The identifier of the device asked at `address`.
    fn id(&self, address: &str) -> DeviceId {
        let devices = self
            .repository
            .devices(&DeviceFilter::default(), Page::default())
            .unwrap()
            .items;
        let held = Identifier::of(identifier::ADDRESS, address);
        let found: Vec<_> = devices
            .into_iter()
            .filter(|d| d.identifiers.contains(&held))
            .collect();
        assert_eq!(found.len(), 1, "one device at {address}: {found:#?}");
        found[0].id.clone()
    }

    fn known(&self, address: &str) -> EndDevice {
        EndDevice::Known(self.id(address))
    }

    fn links(&self, filter: &LinkFilter) -> Vec<Link> {
        let page = self.repository.links(filter, Page::default()).unwrap();
        assert_eq!(page.total, page.items.len());
        page.items.into_iter().map(|scoped| scoped.link).collect()
    }

    fn all_links(&self) -> Vec<Link> {
        self.links(&LinkFilter::default())
    }

    /// The listed links between the devices at the two addresses, in either direction.
    fn between(&self, one: &str, other: &str) -> Vec<Link> {
        let (one, other) = (self.known(one), self.known(other));
        self.all_links()
            .into_iter()
            .filter(|l| {
                let ends = [&l.ends[0].device, &l.ends[1].device];
                ends == [&one, &other] || ends == [&other, &one]
            })
            .collect()
    }

    fn topology(&self) -> Topology {
        let target = DeriveScope {
            module: "topology".into(),
            scope: "lab".into(),
        };
        self.repository.derived(&target).unwrap().topology
    }
}

/// Both ends report each other in one batch: one confirmed link, with both reports as its evidence.
fn two_devices_reporting_each_other(wired: &Wired) {
    let a = Run::of("r1", A).sees("lldp", "ge1", B, "ge1", true);
    let b = Run::of("r1", B).sees("lldp", "ge1", A, "ge1", true);
    wired.submit_together(&[&a, &b]);

    let links = wired.all_links();
    assert_eq!(links.len(), 1, "{links:#?}");
    assert_eq!(links[0].state, State::Confirmed);
    let mut evidence = links[0].evidence.clone();
    evidence.sort();
    assert_eq!(evidence, [a.last(), b.last()]);
    assert_eq!(wired.between(A, B), links);
}

// Verifies: ARC-topology-derives-after-the-inventory G-8 Q-3
#[test]
fn in_memory_two_devices_reporting_each_other_have_one_confirmed_link() {
    two_devices_reporting_each_other(&in_memory());
}

// Verifies: ARC-topology-derives-after-the-inventory G-8 Q-3
#[test]
fn on_sqlite_two_devices_reporting_each_other_have_one_confirmed_link() {
    two_devices_reporting_each_other(&on_sqlite());
}

/// A complete list that names another neighbour removes a one-sided link of its reporter; an
/// incomplete one does not; and a confirmed link that one end no longer reports turns one-sided.
fn a_complete_list_removes_what_it_no_longer_names(wired: &Wired) {
    let c = Run::of("r1", C);
    let a = Run::of("r1", A).sees("lldp", "ge1", B, "ge1", true);
    let b = Run::of("r1", B);
    wired.submit(&[&a, &b, &c]);
    assert_eq!(wired.between(A, B).len(), 1);
    assert_eq!(wired.between(A, B)[0].state, State::OneSided);

    let incomplete = Run::of("r2", A).sees("lldp", "ge2", C, "ge1", false);
    wired.submit(&[&incomplete]);
    assert_eq!(wired.between(A, B).len(), 1, "an incomplete list adds");
    assert_eq!(wired.between(A, C).len(), 1);

    let complete = Run::of("r3", A).sees("lldp", "ge2", C, "ge1", true);
    wired.submit(&[&complete]);
    assert!(wired.between(A, B).is_empty(), "{:#?}", wired.all_links());
    assert_eq!(wired.between(A, C).len(), 1);

    // B and A report each other, then A's complete list names C alone.
    let a = Run::of("r4", A)
        .sees("lldp", "ge1", B, "ge1", true)
        .sees("lldp", "ge2", C, "ge1", true);
    let b = Run::of("r4", B).sees("lldp", "ge1", A, "ge1", true);
    wired.submit(&[&a, &b]);
    assert_eq!(wired.between(A, B)[0].state, State::Confirmed);
    let a = Run::of("r5", A).sees("lldp", "ge2", C, "ge1", true);
    wired.submit(&[&a]);
    let ab = wired.between(A, B);
    assert_eq!(ab.len(), 1, "{:#?}", wired.all_links());
    assert_eq!(ab[0].state, State::OneSided);
}

// Verifies: ARC-topology-derives-after-the-inventory G-8 G-17
#[test]
fn in_memory_a_complete_list_removes_what_it_no_longer_names() {
    a_complete_list_removes_what_it_no_longer_names(&in_memory());
}

// Verifies: ARC-topology-derives-after-the-inventory G-8 G-17
#[test]
fn on_sqlite_a_complete_list_removes_what_it_no_longer_names() {
    a_complete_list_removes_what_it_no_longer_names(&on_sqlite());
}

/// A complete LLDP list that names another neighbour leaves the link CDP reports.
fn a_list_of_one_protocol_leaves_the_other(wired: &Wired) {
    let others = [Run::of("r1", B), Run::of("r1", C), Run::of("r1", D)];
    wired.submit(&others.iter().collect::<Vec<_>>());
    let a = Run::of("r1", A)
        .sees("lldp", "ge1", B, "ge1", true)
        .sees("cdp", "ge2", C, "ge1", true);
    wired.submit(&[&a]);
    assert_eq!(wired.between(A, B).len(), 1);
    assert_eq!(wired.between(A, C).len(), 1);

    let a = Run::of("r2", A)
        .sees("lldp", "ge1", D, "ge1", true)
        .sees("cdp", "ge2", C, "ge1", true);
    wired.submit(&[&a]);
    assert!(wired.between(A, B).is_empty(), "{:#?}", wired.all_links());
    assert_eq!(wired.between(A, C).len(), 1, "the link CDP reports stays");
    assert_eq!(wired.between(A, D).len(), 1);
}

// Verifies: ARC-topology-derives-after-the-inventory Q-3
#[test]
fn in_memory_a_list_of_one_protocol_leaves_the_link_of_the_other() {
    a_list_of_one_protocol_leaves_the_other(&in_memory());
}

// Verifies: ARC-topology-derives-after-the-inventory Q-3
#[test]
fn on_sqlite_a_list_of_one_protocol_leaves_the_link_of_the_other() {
    a_list_of_one_protocol_leaves_the_other(&on_sqlite());
}

/// `[N1, N2]` then `[N2, N3]`, both complete: the links to N2 and N3, not to N1.
fn the_next_complete_list_decides(wired: &Wired) {
    let others = [Run::of("r1", B), Run::of("r1", C), Run::of("r1", D)];
    wired.submit(&others.iter().collect::<Vec<_>>());
    let a = Run::of("r1", A)
        .sees("lldp", "ge1", B, "ge1", true)
        .sees("lldp", "ge2", C, "ge1", true);
    wired.submit(&[&a]);
    let a = Run::of("r2", A)
        .sees("lldp", "ge2", C, "ge1", true)
        .sees("lldp", "ge3", D, "ge1", true);
    wired.submit(&[&a]);
    assert!(wired.between(A, B).is_empty(), "{:#?}", wired.all_links());
    assert_eq!(wired.between(A, C).len(), 1);
    assert_eq!(wired.between(A, D).len(), 1);
    assert_eq!(wired.all_links().len(), 2);
}

// Verifies: ARC-topology-derives-after-the-inventory G-8
#[test]
fn in_memory_the_next_complete_list_decides_the_links() {
    the_next_complete_list_decides(&in_memory());
}

// Verifies: ARC-topology-derives-after-the-inventory G-8
#[test]
fn on_sqlite_the_next_complete_list_decides_the_links() {
    the_next_complete_list_decides(&on_sqlite());
}

/// An LLDP table read to its end with no rows is recorded as a complete, empty list, removes the
/// link from LLDP, and leaves the link from CDP.
fn an_empty_table_removes_its_protocol_alone(wired: &Wired) {
    let others = [Run::of("r1", B), Run::of("r1", C)];
    wired.submit(&others.iter().collect::<Vec<_>>());
    let a = Run::of("r1", A)
        .sees("lldp", "ge1", B, "ge1", true)
        .sees("cdp", "ge2", C, "ge1", true);
    wired.submit(&[&a]);
    assert_eq!(wired.all_links().len(), 2);

    let a = Run::of("r2", A)
        .sees_none("lldp")
        .sees("cdp", "ge2", C, "ge1", true);
    let empty = a.observations[a.observations.len() - 2].id.clone();
    wired.submit(&[&a]);
    let stored: Vec<String> = wired
        .repository
        .observations(&ObservationQuery::default())
        .unwrap()
        .into_iter()
        .map(|o| o.id)
        .collect();
    assert!(stored.contains(&empty), "the empty list is recorded");
    assert!(wired.between(A, B).is_empty(), "{:#?}", wired.all_links());
    assert_eq!(wired.between(A, C).len(), 1);
}

// Verifies: ARC-topology-derives-after-the-inventory G-17
#[test]
fn in_memory_an_empty_table_removes_the_links_of_its_protocol_alone() {
    an_empty_table_removes_its_protocol_alone(&in_memory());
}

// Verifies: ARC-topology-derives-after-the-inventory G-17
#[test]
fn on_sqlite_an_empty_table_removes_the_links_of_its_protocol_alone() {
    an_empty_table_removes_its_protocol_alone(&on_sqlite());
}

/// A neighbour no device matches ends its link at a placeholder; once a batch makes it a device,
/// the stored link ends at that device and the placeholder is gone.
fn a_placeholder_becomes_the_device(wired: &Wired) {
    let a = Run::of("r1", A).sees("lldp", "ge1", D, "ge1", true);
    wired.submit(&[&a]);
    let placeholder = EndDevice::Placeholder(format!("{}:{D}", identifier::ADDRESS));
    let at_placeholder = LinkFilter {
        end: Some(placeholder.clone()),
        ..LinkFilter::default()
    };
    assert_eq!(wired.links(&at_placeholder).len(), 1);
    let placeholders: Vec<_> = wired
        .topology()
        .placeholders
        .into_iter()
        .map(|p| p.id)
        .collect();
    assert_eq!(placeholders, [format!("{}:{D}", identifier::ADDRESS)]);

    wired.submit(&[&Run::of("r1", D)]);
    assert!(wired.links(&at_placeholder).is_empty());
    assert!(wired.topology().placeholders.is_empty());
    let at_device = LinkFilter {
        end: Some(wired.known(D)),
        ..LinkFilter::default()
    };
    let links = wired.links(&at_device);
    assert_eq!(links.len(), 1, "{:#?}", wired.all_links());
    assert_eq!(links, wired.between(A, D));
}

// Verifies: ARC-topology-derives-after-the-inventory G-8
#[test]
fn in_memory_a_placeholder_becomes_the_device_a_later_batch_derives() {
    a_placeholder_becomes_the_device(&in_memory());
}

// Verifies: ARC-topology-derives-after-the-inventory G-8
#[test]
fn on_sqlite_a_placeholder_becomes_the_device_a_later_batch_derives() {
    a_placeholder_becomes_the_device(&on_sqlite());
}

/// The same batch again stores nothing and leaves the stored link as it was; a batch of another
/// kind in the scope derives anew and gives the same link.
fn a_link_derived_again_is_unchanged(wired: &Wired) {
    let a = Run::of("r1", A).sees("lldp", "ge1", B, "ge1", true);
    let b = Run::of("r1", B).sees("lldp", "ge1", A, "ge1", true);
    wired.submit(&[&a, &b]);
    let before = wired.topology();
    assert_eq!(before.links.len(), 1);

    let again = wired.core.submit(a.batch()).unwrap();
    assert!(again.stored.is_empty(), "{again:?}");
    assert_eq!(wired.topology(), before);

    let mut unknown = Run::of("r2", C);
    unknown.observations.clear();
    unknown.add(("vendor.unknown", 1), false, vec![0x08, 0x01]);
    let stored = wired.core.submit(unknown.batch()).unwrap();
    assert_eq!(stored.stored.len(), 1);
    assert_eq!(wired.topology(), before);
}

// Verifies: ARC-topology-derives-after-the-inventory
#[test]
fn in_memory_a_link_derived_again_is_unchanged() {
    a_link_derived_again_is_unchanged(&in_memory());
}

// Verifies: ARC-topology-derives-after-the-inventory
#[test]
fn on_sqlite_a_link_derived_again_is_unchanged() {
    a_link_derived_again_is_unchanged(&on_sqlite());
}

// Verifies: ARC-topology-derives-after-the-inventory
/// The same batches give the same links, placeholders, ports, and loop hints in both adapters,
/// with a shared port, a placeholder, and a loop among them.
#[test]
fn both_adapters_store_the_same_topology() {
    let runs = [
        Run::of("r1", A)
            .sees("lldp", "ge1", B, "ge1", true)
            .sees("lldp", "ge1", C, "ge1", true)
            .sees("lldp", "ge2", D, "ge1", true)
            .sees("lldp", "ge3", A, "ge2", true),
        Run::of("r1", B).sees("lldp", "ge1", A, "ge1", true),
        Run::of("r1", C).sees("cdp", "ge1", A, "ge1", true),
    ];
    let memory = in_memory();
    let sqlite = on_sqlite();
    for wired in [&memory, &sqlite] {
        wired.submit(&runs.iter().collect::<Vec<_>>());
    }
    let topology = memory.topology();
    assert_eq!(topology.placeholders.len(), 1, "{topology:#?}");
    assert!(topology.ports.iter().any(|p| p.shared), "{topology:#?}");
    assert_eq!(topology.loops.len(), 1, "{topology:#?}");
    assert_eq!(sqlite.topology(), topology);
    assert_eq!(sqlite.all_links(), memory.all_links());
    assert_eq!(memory.all_links(), topology.links);
}

/// A and B report each other and answer in `r1`: one confirmed link.
fn linked_and_answering(wired: &Wired) {
    let a = Run::of("r1", A)
        .sees("lldp", "ge1", B, "ge1", true)
        .answers();
    let b = Run::of("r1", B)
        .sees("lldp", "ge1", A, "ge1", true)
        .answers();
    wired.submit(&[&a, &b]);
    assert_eq!(wired.between(A, B)[0].state, State::Confirmed);
}

/// B answers in `run` with the facts of `r1`, unchanged.
fn b_answers_unchanged(run: &str) -> Run {
    Run::of(run, B)
        .sees("lldp", "ge1", A, "ge1", true)
        .answers()
}

/// B fails, answers unchanged, and fails again with the same step and reason: its links are
/// stale after each failure, the second stored though it equals the first.
fn a_repeated_failure_turns_the_links_stale(wired: &Wired) {
    linked_and_answering(wired);
    wired.submit(&[&Run::fails("r2", B)]);
    assert_eq!(wired.between(A, B)[0].state, State::Stale);
    wired.submit(&[&b_answers_unchanged("r3")]);
    assert_ne!(wired.between(A, B)[0].state, State::Stale);

    let again = wired.core.submit(Run::fails("r4", B).batch()).unwrap();
    assert_eq!(again.stored.len(), 1, "the failure list changed: {again:?}");
    let links = wired.between(A, B);
    assert_eq!(links.len(), 1, "the link is kept: {:#?}", wired.all_links());
    assert_eq!(links[0].state, State::Stale);
}

// Verifies: API-subject-data-ends-after-absence G-17 Q-3
#[test]
fn in_memory_a_device_that_fails_answers_and_fails_again_has_stale_links() {
    a_repeated_failure_turns_the_links_stale(&in_memory());
}

// Verifies: API-subject-data-ends-after-absence G-17 Q-3
#[test]
fn on_sqlite_a_device_that_fails_answers_and_fails_again_has_stale_links() {
    a_repeated_failure_turns_the_links_stale(&on_sqlite());
}

/// B answers, fails, and answers again with unchanged facts: of its answer only the empty failure
/// list is stored, and its links are no longer stale.
fn an_answer_after_a_failure_ends_the_staleness(wired: &Wired) {
    linked_and_answering(wired);
    wired.submit(&[&Run::fails("r2", B)]);
    assert_eq!(wired.between(A, B)[0].state, State::Stale);

    let again = b_answers_unchanged("r3");
    let empty = again.last();
    let stored = wired.core.submit(again.batch()).unwrap();
    assert_eq!(stored.stored, [empty], "the unchanged facts are dropped");
    assert_eq!(wired.between(A, B)[0].state, State::Confirmed);
}

// Verifies: API-subject-data-ends-after-absence G-17 Q-3
#[test]
fn in_memory_a_device_that_answers_fails_and_answers_again_has_links_no_longer_stale() {
    an_answer_after_a_failure_ends_the_staleness(&in_memory());
}

// Verifies: API-subject-data-ends-after-absence G-17 Q-3
#[test]
fn on_sqlite_a_device_that_answers_fails_and_answers_again_has_links_no_longer_stale() {
    an_answer_after_a_failure_ends_the_staleness(&on_sqlite());
}

/// A link set by hand between the interface `first.1` of the device `first.0` and the interface
/// `second.1` of `second.0`, as the REST API writes it: one `topology.correction/1` whose subject
/// holds both ends, the one that sorts first first (ARC-hand-set-links-are-corrections §2).
fn set_by_hand(id: &str, first: (&DeviceId, u32), second: (&DeviceId, u32)) -> Observation {
    let mut ends = [first, second];
    ends.sort_by_key(|(device, interface)| (device.0.clone(), interface.to_string()));
    let named = |(device, interface): (&DeviceId, u32)| HandEnd {
        device: device.0.clone(),
        placeholder: String::new(),
        port: Some(HandPort {
            interface,
            name: String::new(),
        }),
    };
    let subject = ends
        .iter()
        .flat_map(|(device, interface)| {
            [
                Identifier::of("device", &device.0),
                Identifier::of("interface", &interface.to_string()),
            ]
        })
        .collect();
    let mut payload = LinkCorrection {
        first: Some(named(ends[0])),
        second: Some(named(ends[1])),
        ..LinkCorrection::default()
    };
    payload.set_action(Action::Set);
    Observation {
        id: id.into(),
        source: Some(Source {
            collector: String::new(),
            adapter: "rest".into(),
            run: id.into(),
        }),
        observed_at_ms: 1_766_400_000_001,
        scope: "lab".into(),
        subject,
        kind: Some(Kind::of(kinds::LINK_CORRECTION.0, kinds::LINK_CORRECTION.1)),
        complete: false,
        payload: payload.encode_to_vec(),
    }
}

/// A link set by hand stays listed, and set by hand, after a later run derives its scope anew, at
/// ports the reports of that run name another neighbour at.
fn a_link_set_by_hand_outlasts_a_later_run(wired: &Wired) {
    let a = Run::of("r1", A).sees("lldp", "ge1", B, "ge1", true);
    let b = Run::of("r1", B).sees("lldp", "ge1", A, "ge1", true);
    wired.submit(&[&a, &b, &Run::of("r1", C)]);
    let (at_a, at_c) = (wired.id(A), wired.id(C));
    let correction = set_by_hand("rest/1", (&at_c, 1), (&at_a, 2));
    wired
        .core
        .submit(Batch {
            observations: vec![correction],
        })
        .unwrap();
    let set = |wired: &Wired| {
        let links = wired.between(A, C);
        assert_eq!(links.len(), 1, "{:#?}", wired.all_links());
        assert_eq!(links[0].state, State::ByHand);
        assert_eq!(links[0].evidence, ["rest/1"]);
    };
    set(wired);

    let a = Run::of("r2", A)
        .sees("lldp", "ge1", B, "ge1", true)
        .sees("lldp", "ge2", D, "ge1", true)
        .answers();
    let b = Run::of("r2", B).sees("lldp", "ge1", A, "ge1", true);
    let c = Run::of("r2", C).sees("lldp", "ge1", D, "ge2", true);
    wired.submit(&[&a, &b, &c]);
    set(wired);
    assert_eq!(wired.between(A, B)[0].state, State::Confirmed);
    assert_eq!(wired.all_links().len(), 2, "{:#?}", wired.all_links());
    let placeholders: Vec<_> = wired
        .topology()
        .placeholders
        .into_iter()
        .map(|p| p.id)
        .collect();
    assert_eq!(placeholders, [format!("{}:{D}", identifier::ADDRESS)]);
}

// Verifies: ARC-hand-set-links-are-corrections G-13
#[test]
fn in_memory_a_link_set_by_hand_outlasts_a_later_run() {
    a_link_set_by_hand_outlasts_a_later_run(&in_memory());
}

// Verifies: ARC-hand-set-links-are-corrections G-13
#[test]
fn on_sqlite_a_link_set_by_hand_outlasts_a_later_run() {
    a_link_set_by_hand_outlasts_a_later_run(&on_sqlite());
}

/// A learned an endpoint's MAC address at `ge2`: one derived link from A's `ge2` to the endpoint,
/// with the entry as its evidence. It stays listed and derived after a batch of another device
/// derives the scope anew, and after A's next run reads the same table, whose unchanged entry the
/// intake does not store again.
fn a_link_of_forwarding_entries_stays_in_the_state_derived_after_a_later_batch(wired: &Wired) {
    let mac = "00:00:5e:00:53:01";
    let derived = |wired: &Wired, entry: &str| {
        let links = wired.all_links();
        assert_eq!(links.len(), 1, "{links:#?}");
        let link = &links[0];
        assert_eq!(link.state, State::Derived, "{link:#?}");
        assert_eq!(link.ends[0].device, wired.known(A));
        assert_eq!(link.ends[0].port.name, "ge2");
        let endpoint = wired
            .repository
            .devices(&DeviceFilter::default(), Page::default())
            .unwrap()
            .items
            .into_iter()
            .find(|d| {
                d.identifiers
                    .contains(&Identifier::of(identifier::LEARNED_MAC, mac))
            })
            .expect("the endpoint");
        assert_eq!(link.ends[1].device, EndDevice::Known(endpoint.id));
        assert_eq!(link.ends[1].port, PortRef::default());
        assert_eq!(link.evidence, [entry]);
    };
    let a = Run::of("r1", A).learns(mac, 2);
    let entry = a.last();
    wired.submit(&[&a.answers()]);
    derived(wired, &entry);

    wired.submit(&[&Run::of("r1", B).answers()]);
    derived(wired, &entry);

    wired.submit(&[&Run::of("r2", A).learns(mac, 2).answers()]);
    derived(wired, &entry);
}

// Verifies: ARC-forwarding-links-only-beyond-doubt G-9 Q-3
#[test]
fn in_memory_a_link_of_forwarding_entries_stays_in_the_state_derived_after_a_later_batch() {
    a_link_of_forwarding_entries_stays_in_the_state_derived_after_a_later_batch(&in_memory());
}

// Verifies: ARC-forwarding-links-only-beyond-doubt G-9 Q-3
#[test]
fn on_sqlite_a_link_of_forwarding_entries_stays_in_the_state_derived_after_a_later_batch() {
    a_link_of_forwarding_entries_stays_in_the_state_derived_after_a_later_batch(&on_sqlite());
}
