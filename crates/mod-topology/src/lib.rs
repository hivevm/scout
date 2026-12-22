//! The topology: derives links from the neighbours devices report and the devices of the inventory.
//!
//! Each report of a neighbour gives a link between two ends, each a device or a placeholder and a
//! port. The reports of one device in one run by one protocol form a list of its neighbours. A
//! complete list replaces the earlier ones of its device and protocol; an incomplete list only
//! adds to them. Reports that name the same two ends are one link, which rests on all of them.
//!
//! A link's state:
//! - confirmed, where both ends report it;
//! - one-sided, where one end reports it and the other does not contradict it;
//! - conflict, where the other end is a device that reports something else at that port, or
//!   reports the reporting device at another port;
//! - stale, where a device at one end is silent in its latest run: it has a failure there and no
//!   observation a query of it delivers (`discovery.reachable/1` and a correction by hand are
//!   none). The link is kept.
//!
//! Only a port that resolves to an interface contradicts. A link at a port that resolves to no
//! interface is folded into the one link compatible with it that names the interface at the same
//! port of its reporter, whoever reports that link; where none is at that port, into the one
//! compatible link that names the interface. Two links that name each other's far port only by
//! names that resolve to no interface fold into none, and neither is confirmed. A folded link
//! keeps a port hint naming the port that did not resolve. A link whose reporter's own port
//! resolves to no interface is folded with none.
//!
//! A port's description is the one the inventory lists for its interface, else the one its report
//! gives. A description alone derives no link; a report that names no neighbour is dropped.
//!
//! It is not a `Deriver` of `core-app`, nor does it depend on that crate: a deriver reads
//! observations alone and yields devices alone, while the topology reads the devices of the
//! inventory as well and yields links.

mod port;

use std::collections::{BTreeSet, HashMap, HashSet};

use core_model::kinds::{self, identifier};
use core_model::schema::topology::neighbor::v1::Neighbor;
use core_model::{Device, DeviceId, Identifier, Observation};
use prost::Message;

pub use port::PortRef;
use port::{PortKey, resolve};

/// What the links are derived from.
#[derive(Clone, Copy, Debug)]
pub struct TopologyInput<'a> {
    /// The stored observations of one scope, in the order stored.
    pub observations: &'a [Observation],
    /// The devices the inventory derived for that scope.
    pub devices: &'a [Device],
}

/// What the topology derived.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Topology {
    /// The links, in the order they were first reported.
    pub links: Vec<Link>,
    /// The neighbours no device matches, which a link ends at.
    pub placeholders: Vec<Placeholder>,
    /// The ports of the devices that report, as their reports name them.
    pub ports: Vec<Port>,
    /// The links a device reports to itself.
    pub loops: Vec<Loop>,
}

/// The device at one end of a link: a device of the inventory, or a placeholder.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EndDevice {
    /// A device of the inventory.
    Known(DeviceId),
    /// A placeholder, by its identifier.
    Placeholder(String),
}

/// One end of a link: a device or a placeholder, and its port.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct End {
    /// The device or placeholder.
    pub device: EndDevice,
    /// Its port.
    pub port: PortRef,
}

/// How far a link is to be trusted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// Both ends report it.
    Confirmed,
    /// One end reports it, and the other does not contradict it.
    OneSided,
    /// The other end reports something else at its port, or the reporting device at another.
    Conflict,
    /// A device at one end is silent in its latest run; the link is kept.
    Stale,
}

/// A connection between two ends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    /// Its two ends, the one reported first first.
    pub ends: [End; 2],
    /// Its state.
    pub state: State,
    /// The observations it rests on.
    pub evidence: Vec<String>,
    /// The port names its reports gave that resolve to no interface, where another of its reports
    /// names the interface.
    pub port_hints: Vec<PortHint>,
}

/// A port hint: a port name that one device's report gives the other device's end of a link, which
/// resolves to no interface of that device, while another report of the link names the interface.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PortHint {
    /// The device.
    pub device: DeviceId,
    /// The port name the report gave.
    pub name: String,
}

/// A device known only from the reports of its neighbours.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placeholder {
    /// Its identifier: the kind and the value of its best identifier, joined by `:`.
    pub id: String,
    /// What the reports name it by.
    pub identifiers: Vec<Identifier>,
}

/// A port of a device, as its reports name it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Port {
    /// The device.
    pub device: DeviceId,
    /// The port.
    pub port: PortRef,
    /// Its description: the one the inventory lists for its interface, else the one its report
    /// gives.
    pub description: String,
    /// Whether it is a shared port: more than one neighbour was reported at it.
    pub shared: bool,
}

/// A loop hint: a device that reports itself as its neighbour.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Loop {
    /// The device.
    pub device: DeviceId,
    /// The two ports of the link.
    pub ports: [PortRef; 2],
    /// The observations it rests on.
    pub evidence: Vec<String>,
}

/// Derives the links of one scope.
#[must_use]
pub fn links(input: &TopologyInput<'_>) -> Topology {
    let devices = Devices::new(input.devices);
    let reports = current(read(input.observations, &devices));
    let silent: HashSet<DeviceId> = silent(input.observations, &devices)
        .into_iter()
        .map(|d| input.devices[d].id.clone())
        .collect();
    let mut built = Built::default();
    for report in &reports {
        built.add(report, &devices);
    }
    built.finish(&silent)
}

/// The devices of the inventory, found by their identifiers.
struct Devices<'a> {
    devices: &'a [Device],
    by_identifier: HashMap<(&'a str, &'a str), Vec<usize>>,
}

impl<'a> Devices<'a> {
    fn new(devices: &'a [Device]) -> Self {
        let mut by_identifier: HashMap<_, Vec<usize>> = HashMap::new();
        for (index, device) in devices.iter().enumerate() {
            for id in &device.identifiers {
                let found = by_identifier
                    .entry((id.kind.as_str(), id.value.as_str()))
                    .or_default();
                if !found.contains(&index) {
                    found.push(index);
                }
            }
        }
        Self {
            devices,
            by_identifier,
        }
    }

    /// The one device the strongest of the identifiers names; an identifier several devices hold
    /// names none. A weaker identifier names a device only where the device holds no identifier of
    /// a stronger kind the identifiers name, other than the one they name.
    fn find(&self, ids: &[Identifier]) -> Option<usize> {
        let mut sorted: Vec<&Identifier> = ids.iter().collect();
        sorted.sort_by_key(|id| std::cmp::Reverse(identifier::strength(&id.kind)));
        sorted.iter().find_map(|id| {
            let found = match self
                .by_identifier
                .get(&(id.kind.as_str(), id.value.as_str()))
            {
                Some(found) if found.len() == 1 => found[0],
                _ => return None,
            };
            let strength = identifier::strength(&id.kind);
            let contradicts = |kind: &str| {
                let held: Vec<&Identifier> = self.devices[found]
                    .identifiers
                    .iter()
                    .filter(|h| h.kind == kind)
                    .collect();
                !held.is_empty()
                    && !held
                        .iter()
                        .any(|h| ids.iter().any(|i| i.kind == kind && i.value == h.value))
            };
            let contradicted = ids
                .iter()
                .filter(|stronger| identifier::strength(&stronger.kind) > strength)
                .any(|stronger| contradicts(&stronger.kind));
            (!contradicted).then_some(found)
        })
    }
}

/// One neighbour a device reported.
struct Report<'a> {
    /// Its place in the order stored.
    order: usize,
    observation: &'a Observation,
    reporter: usize,
    neighbor: Neighbor,
}

fn is_kind(observation: &Observation, kind: (&str, u32)) -> bool {
    observation
        .kind
        .as_ref()
        .is_some_and(|k| (k.name.as_str(), k.version) == kind)
}

fn run(observation: &Observation) -> &str {
    observation.source.as_ref().map_or("", |s| s.run.as_str())
}

/// The reports of a device the inventory knows, in the order stored.
fn read<'a>(observations: &'a [Observation], devices: &Devices<'_>) -> Vec<Report<'a>> {
    observations
        .iter()
        .enumerate()
        .filter(|(_, o)| is_kind(o, kinds::NEIGHBOR))
        .filter_map(|(order, observation)| {
            Some(Report {
                order,
                reporter: devices.find(&observation.subject)?,
                neighbor: Neighbor::decode(observation.payload.as_slice()).ok()?,
                observation,
            })
        })
        .collect()
}

/// The reports in force. A list is the reports of one device in one run by one protocol. Per
/// device and protocol, the lists go in the order of time, a complete one replacing those before
/// it and an incomplete one adding to them. A list of one protocol replaces none of another.
fn current<'a>(reports: Vec<Report<'a>>) -> Vec<Report<'a>> {
    let mut lists: Vec<(i64, Vec<Report<'a>>)> = Vec::new();
    let mut by_list: HashMap<(usize, &'a str, String), usize> = HashMap::new();
    for report in reports {
        let at = report.observation.observed_at_ms;
        let key = (
            report.reporter,
            run(report.observation),
            report.neighbor.protocol.clone(),
        );
        let index = *by_list.entry(key).or_insert_with(|| {
            lists.push((at, Vec::new()));
            lists.len() - 1
        });
        lists[index].0 = lists[index].0.min(at);
        lists[index].1.push(report);
    }
    lists.sort_by_key(|l| l.0);
    let mut by_table: HashMap<(usize, String), Vec<Report<'a>>> = HashMap::new();
    for (_, list) in lists {
        let table = (list[0].reporter, list[0].neighbor.protocol.clone());
        let in_force = by_table.entry(table).or_default();
        if list.iter().all(|r| r.observation.complete) {
            in_force.clear();
        }
        in_force.extend(list);
    }
    let mut in_force: Vec<Report<'a>> = by_table.into_values().flatten().collect();
    in_force.sort_by_key(|r| r.order);
    in_force
}

/// The kinds a query of a device delivers: its answers.
const ANSWERS: [(&str, u32); 5] = [
    kinds::SYSTEM,
    kinds::COMPONENT,
    kinds::INTERFACE,
    kinds::NET_ADDRESS,
    kinds::NEIGHBOR,
];

/// The devices silent in their latest run. A device is silent in a run where it has a failure and
/// no observation a query of it delivers; a failure of one step in a run in which it answered does
/// not count. `discovery.reachable/1` is no answer to a query (N7). A device's latest run is the
/// run of its observation last in the order stored, of those its runs give: its answers, its
/// failures, and its reachability. An observation not produced by querying the device, such as a
/// correction by hand whose subject names it, neither answers nor makes a run latest (N8).
fn silent(observations: &[Observation], devices: &Devices<'_>) -> HashSet<usize> {
    let mut answered: HashMap<(usize, &str), bool> = HashMap::new();
    let mut latest: HashMap<usize, &str> = HashMap::new();
    for observation in observations {
        let answer = ANSWERS.iter().any(|&kind| is_kind(observation, kind));
        if !answer
            && !is_kind(observation, kinds::FAILURE)
            && !is_kind(observation, kinds::REACHABLE)
        {
            continue;
        }
        let Some(device) = devices.find(&observation.subject) else {
            continue;
        };
        *answered.entry((device, run(observation))).or_default() |= answer;
        latest.insert(device, run(observation));
    }
    latest
        .into_iter()
        .filter(|&(device, run)| answered.get(&(device, run)) != Some(&true))
        .map(|(device, _)| device)
        .collect()
}

/// What a report names its neighbour by.
fn neighbour_ids(neighbor: &Neighbor) -> Vec<Identifier> {
    let mut ids = Vec::new();
    if !neighbor.chassis_id.is_empty() {
        ids.push(Identifier::of(identifier::CHASSIS_ID, &neighbor.chassis_id));
    }
    for address in &neighbor.management_addresses {
        ids.push(Identifier::of(identifier::ADDRESS, address));
    }
    if !neighbor.name.is_empty() {
        ids.push(Identifier::of(identifier::NAME, &neighbor.name));
    }
    ids
}

type EndKey = (EndDevice, PortKey);

/// A link as its reports build it.
struct Building {
    ends: [End; 2],
    keys: [EndKey; 2],
    /// The observations, with the place of each in the order stored.
    evidence: Vec<(usize, String)>,
    /// The ends whose devices report the link.
    reported_from: BTreeSet<EndKey>,
    port_hints: Vec<PortHint>,
}

impl Building {
    /// The port of the end at a device.
    fn port_at(&self, device: &EndDevice) -> Option<&PortRef> {
        self.ends
            .iter()
            .find(|e| &e.device == device)
            .map(|e| &e.port)
    }

    /// Whether it joins two distinct devices.
    fn between_two(&self) -> bool {
        self.ends[0].device != self.ends[1].device
    }

    /// Whether the two links join the same two devices at ports that differ only where one of
    /// them resolves to no interface.
    fn compatible(&self, other: &Self) -> bool {
        self.between_two()
            && self.ends.iter().all(|end| {
                other.port_at(&end.device).is_some_and(|theirs| {
                    theirs.key() == end.port.key()
                        || theirs.interface.is_none()
                        || end.port.interface.is_none()
                })
            })
    }

    /// Whether each of its ports resolves to an interface.
    fn resolved(&self) -> bool {
        self.ends.iter().all(|e| e.port.interface.is_some())
    }

    /// Whether it may be folded: it joins two devices, and the port of each device that reports
    /// it resolves to an interface.
    fn may_fold(&self) -> bool {
        self.between_two()
            && self.ends.iter().all(|end| {
                end.port.interface.is_some()
                    || !self.reported_from.iter().any(|k| k.0 == end.device)
            })
    }

    /// The links folded into one: the ends of the first, each at the port that resolves where one
    /// of them does, the evidence and the reports of all, and a port hint for each port name that
    /// differs from the port it is folded into.
    fn united(mut members: Vec<Self>) -> Self {
        if members.len() == 1 {
            return members.remove(0);
        }
        let mut ends = members[0].ends.clone();
        for end in &mut ends {
            if let Some(port) = members
                .iter()
                .filter_map(|m| m.port_at(&end.device))
                .find(|p| p.interface.is_some())
            {
                end.port = port.clone();
            }
        }
        let keys = ends.each_ref().map(|e| (e.device.clone(), e.port.key()));
        let mut united = Self {
            ends,
            keys,
            evidence: Vec::new(),
            reported_from: BTreeSet::new(),
            port_hints: Vec::new(),
        };
        for member in members {
            for end in &member.ends {
                let differs = united
                    .port_at(&end.device)
                    .is_some_and(|port| port.key() != end.port.key());
                if let (EndDevice::Known(device), true) = (&end.device, differs) {
                    let hint = PortHint {
                        device: device.clone(),
                        name: end.port.name.clone(),
                    };
                    if !united.port_hints.contains(&hint) {
                        united.port_hints.push(hint);
                    }
                }
            }
            for (device, _) in member.reported_from {
                if let Some(key) = united.keys.iter().find(|k| k.0 == device) {
                    united.reported_from.insert(key.clone());
                }
            }
            for evidence in member.evidence {
                if !united.evidence.contains(&evidence) {
                    united.evidence.push(evidence);
                }
            }
        }
        united.evidence.sort();
        united
    }
}

/// A port as its reports build it.
struct PortBuilding {
    port: Port,
    neighbours: BTreeSet<EndDevice>,
}

#[derive(Default)]
struct Built {
    links: Vec<Building>,
    by_ends: HashMap<[EndKey; 2], usize>,
    placeholders: Vec<Placeholder>,
    by_placeholder: HashMap<String, usize>,
    ports: Vec<PortBuilding>,
    by_port: HashMap<EndKey, usize>,
    /// The devices that report any neighbour.
    reporting: HashSet<EndDevice>,
}

impl Built {
    fn add(&mut self, report: &Report<'_>, devices: &Devices<'_>) {
        let ids = neighbour_ids(&report.neighbor);
        if ids.is_empty() {
            return;
        }
        let reporter = &devices.devices[report.reporter];
        let local_port = report.neighbor.local_port.clone().unwrap_or_default();
        let local = End {
            device: EndDevice::Known(reporter.id.clone()),
            port: resolve(&local_port, &reporter.interfaces),
        };
        let remote_port = report.neighbor.port.clone().unwrap_or_default();
        let remote = match devices.find(&ids) {
            Some(found) => {
                let device = &devices.devices[found];
                End {
                    device: EndDevice::Known(device.id.clone()),
                    port: resolve(&remote_port, &device.interfaces),
                }
            }
            None => End {
                device: EndDevice::Placeholder(self.placeholder(ids)),
                port: resolve(&remote_port, &[]),
            },
        };
        let description = local
            .port
            .interface
            .and_then(|index| reporter.interfaces.iter().find(|i| i.index == index))
            .map(|i| i.description.as_str())
            .filter(|d| !d.is_empty())
            .unwrap_or(&local_port.description);
        self.reporting.insert(local.device.clone());
        self.port(&local, description, &remote.device);
        self.link(local, remote, report.order, &report.observation.id);
    }

    /// The identifier of the placeholder the identifiers name, recorded with them.
    fn placeholder(&mut self, mut ids: Vec<Identifier>) -> String {
        ids.sort_by_key(|id| std::cmp::Reverse(identifier::strength(&id.kind)));
        let best = &ids[0];
        let id = format!("{}:{}", best.kind, best.value);
        match self.by_placeholder.get(&id) {
            Some(&found) => {
                let found = &mut self.placeholders[found];
                for identifier in ids {
                    if !found.identifiers.contains(&identifier) {
                        found.identifiers.push(identifier);
                    }
                }
            }
            None => {
                self.by_placeholder
                    .insert(id.clone(), self.placeholders.len());
                self.placeholders.push(Placeholder {
                    id: id.clone(),
                    identifiers: ids,
                });
            }
        }
        id
    }

    fn port(&mut self, local: &End, description: &str, neighbour: &EndDevice) {
        let EndDevice::Known(device) = &local.device else {
            return;
        };
        let key = (local.device.clone(), local.port.key());
        let index = *self.by_port.entry(key).or_insert_with(|| {
            self.ports.push(PortBuilding {
                port: Port {
                    device: device.clone(),
                    port: local.port.clone(),
                    description: String::new(),
                    shared: false,
                },
                neighbours: BTreeSet::new(),
            });
            self.ports.len() - 1
        });
        let building = &mut self.ports[index];
        if building.port.description.is_empty() {
            description.clone_into(&mut building.port.description);
        }
        building.neighbours.insert(neighbour.clone());
    }

    fn link(&mut self, local: End, remote: End, order: usize, observation: &str) {
        let local_key = (local.device.clone(), local.port.key());
        let remote_key = (remote.device.clone(), remote.port.key());
        let mut ends = [local_key.clone(), remote_key.clone()];
        ends.sort();
        let index = *self.by_ends.entry(ends).or_insert_with(|| {
            self.links.push(Building {
                ends: [local, remote],
                keys: [local_key.clone(), remote_key],
                evidence: Vec::new(),
                reported_from: BTreeSet::new(),
                port_hints: Vec::new(),
            });
            self.links.len() - 1
        });
        let building = &mut self.links[index];
        if !building.evidence.iter().any(|(_, e)| e == observation) {
            building.evidence.push((order, observation.to_owned()));
        }
        building.reported_from.insert(local_key);
    }

    /// The link a link with a port that does not resolve folds into: the one compatible link that
    /// resolves that port, at the same port of its reporter. Where no such link is at that port,
    /// the one compatible link that resolves it. A link with every port resolved folds into none,
    /// nor does one whose own report names a port that resolves to no interface.
    fn target(&self, index: usize) -> Option<usize> {
        let link = &self.links[index];
        if !link.may_fold() || link.resolved() {
            return None;
        }
        let [at, open] = if link.ends[0].port.interface.is_some() {
            [&link.ends[0], &link.ends[1]]
        } else {
            [&link.ends[1], &link.ends[0]]
        };
        let resolving: Vec<usize> = (0..self.links.len())
            .filter(|&j| {
                let other = &self.links[j];
                j != index
                    && other.compatible(link)
                    && other
                        .port_at(&open.device)
                        .is_some_and(|p| p.interface.is_some())
            })
            .collect();
        let at_port: Vec<usize> = resolving
            .iter()
            .copied()
            .filter(|&j| {
                self.links[j]
                    .port_at(&at.device)
                    .is_some_and(|p| p.key() == at.port.key())
            })
            .collect();
        match (at_port.as_slice(), resolving.as_slice()) {
            ([j], _) | ([], [j]) => Some(*j),
            _ => None,
        }
    }

    /// Folds each link into its target where the target has every port resolved. Two links that are
    /// each other's target fold into none: each names the other end's port by a name that resolves
    /// to no interface, so neither confirms the other (N6). The links folded together are one, in
    /// the place of the one reported first, with the ports that resolve, the evidence of all, and a
    /// port hint for each port name that does not resolve.
    fn fold(&mut self) {
        let targets: Vec<Option<usize>> = (0..self.links.len()).map(|i| self.target(i)).collect();
        let resolved: Vec<bool> = self.links.iter().map(Building::resolved).collect();
        let mut groups: Vec<Vec<Building>> = Vec::new();
        let mut by_root: HashMap<usize, usize> = HashMap::new();
        for (index, link) in std::mem::take(&mut self.links).into_iter().enumerate() {
            let root = match targets[index] {
                Some(j) if resolved[j] => j,
                _ => index,
            };
            let group = *by_root.entry(root).or_insert_with(|| {
                groups.push(Vec::new());
                groups.len() - 1
            });
            groups[group].push(link);
        }
        self.links = groups.into_iter().map(Building::united).collect();
    }

    fn confirmed(&self, index: usize) -> bool {
        let link = &self.links[index];
        link.keys.iter().all(|k| link.reported_from.contains(k))
    }

    /// The links in conflict: each that one end reports and the other end, a reporting device,
    /// contradicts, and each link not confirmed that contradicts it. The other end contradicts by
    /// reporting another link at its port, or by reporting the first end's device at another port.
    /// A link compatible with the first does not contradict it: a port that resolves to no interface
    /// contradicts no port.
    fn conflicts(&self) -> HashSet<usize> {
        let mut by_from: HashMap<&EndKey, Vec<usize>> = HashMap::new();
        let mut by_pair: HashMap<(&EndDevice, &EndDevice), Vec<usize>> = HashMap::new();
        for (index, link) in self.links.iter().enumerate() {
            for from in &link.reported_from {
                by_from.entry(from).or_default().push(index);
                for key in &link.keys {
                    by_pair.entry((&from.0, &key.0)).or_default().push(index);
                }
            }
        }
        let mut conflicts = HashSet::new();
        for (index, link) in self.links.iter().enumerate() {
            if self.confirmed(index) {
                continue;
            }
            for (end, other) in [
                (&link.keys[0], &link.keys[1]),
                (&link.keys[1], &link.keys[0]),
            ] {
                if link.reported_from.contains(end)
                    || end.0 == other.0
                    || !self.reporting.contains(&end.0)
                {
                    continue;
                }
                let contradicting: BTreeSet<usize> = by_from
                    .get(end)
                    .into_iter()
                    .chain(by_pair.get(&(&end.0, &other.0)))
                    .flatten()
                    .copied()
                    .filter(|&j| j != index && !self.links[j].compatible(link))
                    .collect();
                if !contradicting.is_empty() {
                    conflicts.insert(index);
                    conflicts.extend(contradicting.into_iter().filter(|&j| !self.confirmed(j)));
                }
            }
        }
        conflicts
    }

    fn finish(mut self, silent: &HashSet<DeviceId>) -> Topology {
        self.fold();
        let conflicts = self.conflicts();
        let states: Vec<State> = (0..self.links.len())
            .map(|index| {
                if self.confirmed(index) {
                    State::Confirmed
                } else if conflicts.contains(&index) {
                    State::Conflict
                } else {
                    State::OneSided
                }
            })
            .collect();
        let stale = |link: &Building| {
            link.ends
                .iter()
                .any(|e| matches!(&e.device, EndDevice::Known(id) if silent.contains(id)))
        };
        let mut loops = Vec::new();
        let mut links = Vec::new();
        for (link, state) in self.links.into_iter().zip(states) {
            let state = if stale(&link) { State::Stale } else { state };
            let evidence: Vec<String> = link.evidence.into_iter().map(|(_, e)| e).collect();
            if let (EndDevice::Known(device), true) =
                (&link.ends[0].device, link.keys[0].0 == link.keys[1].0)
            {
                loops.push(Loop {
                    device: device.clone(),
                    ports: [link.ends[0].port.clone(), link.ends[1].port.clone()],
                    evidence: evidence.clone(),
                });
            }
            links.push(Link {
                ends: link.ends,
                state,
                evidence,
                port_hints: link.port_hints,
            });
        }
        Topology {
            links,
            placeholders: self.placeholders,
            ports: self
                .ports
                .into_iter()
                .map(|mut p| {
                    p.port.shared = p.neighbours.len() > 1;
                    p.port
                })
                .collect(),
            loops,
        }
    }
}
