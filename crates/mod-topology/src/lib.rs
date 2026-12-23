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
//! - stale, where a device at one end is silent: the latest failure list of each of its addresses
//!   says the target did not answer. The link is kept.
//!
//! Only a port that resolves to an interface contradicts. A link at a port that resolves to no
//! interface is folded into the one link compatible with it that names the interface at the same
//! port of its reporter, whoever reports that link. Two links that name each other's far port by
//! differing names that resolve to no interface fold into none, and neither is confirmed; where the
//! names agree, they are one link. A folded link keeps a port hint naming the port that did not
//! resolve. A link whose reporter's own port resolves to no interface is folded with none.
//!
//! A link set by hand, a `topology.correction/1` observation, wins at its ports: it is listed in
//! the state set by hand, which no silent device changes, with the correction and the reports of
//! a derived link with the same two ends as its evidence; another derived link at either of its
//! ports is not listed (ARC-hand-set-links-are-corrections).
//!
//! A port's description is the one the inventory lists for its interface, else the one its report
//! gives. A description alone derives no link; a report that names no neighbour is dropped.
//!
//! It is the `Deriver` named `topology` of `core-app`. It derives from the observations of a scope
//! and the devices the inventory derived for it in the same unit of work, which the core hands it
//! in its input (ARC-topology-derives-after-the-inventory §2, §3). Its types stand in
//! `core_model::topology`.

mod by_hand;
mod port;

use std::collections::{BTreeSet, HashMap, HashSet};

use core_app::{DeriveInput, Derived, Deriver};
use core_model::kinds::{self, identifier};
use core_model::schema::collect::failure::v1::Failure;
use core_model::schema::topology::neighbor::v1::Neighbor;
use core_model::topology::{
    End, EndDevice, Link, Loop, Placeholder, Port, PortHint, PortRef, State, Topology,
};
use core_model::{Device, DeviceId, Identifier, Lookup, Observation};
use prost::Message;

use by_hand::ByHand;
use port::{PortKey, key, resolve};

/// The topology module.
#[derive(Debug, Default, Clone, Copy)]
pub struct Links;

impl Deriver for Links {
    fn name(&self) -> &'static str {
        "topology"
    }

    /// Derives the links of one scope from its observations and the devices in the input. It
    /// derives no device.
    fn derive(&self, input: &DeriveInput) -> Derived {
        Derived {
            topology: links(&input.observations, &input.devices),
            ..Derived::default()
        }
    }
}

/// Derives the links of one scope.
fn links(observations: &[Observation], known: &[Device]) -> Topology {
    let devices = Lookup::new(known);
    let reports = current(read(observations, &devices));
    let silent: HashSet<DeviceId> = silent(observations, &devices)
        .into_iter()
        .map(|d| known[d].id.clone())
        .collect();
    let mut built = Built::default();
    for report in &reports {
        built.add(report, &devices);
    }
    built.finish(&silent, by_hand::read(observations, &devices))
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
fn read<'a>(observations: &'a [Observation], devices: &Lookup<'_>) -> Vec<Report<'a>> {
    observations
        .iter()
        .enumerate()
        .filter(|(_, o)| is_kind(o, kinds::NEIGHBOR))
        .filter_map(|(order, observation)| {
            Some(Report {
                order,
                reporter: devices.index_of(&observation.subject)?,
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

/// The devices silent by their failure lists (API-failures-are-complete-lists §6). Each query
/// sends one complete list of failures under the asked address, empty where it failed in nothing,
/// and each failure of the list says whether the target answered. For each address that resolves
/// to a device, its latest list in the order stored counts. A device is silent where the latest
/// list of every one of its addresses says the target did not answer. An observation of another
/// kind, `discovery.reachable/1` (N7) and a correction by hand (N8) among them, decides nothing.
///
/// The latest list is keyed by the whole subject, not by the address within it. That is the same
/// while every failure names the asked address alone (§2), as the collector guarantees; a failure
/// taken in by another source under address and engine ID would count as an address of its own.
fn silent(observations: &[Observation], devices: &Lookup<'_>) -> HashSet<usize> {
    let mut seen: HashSet<&[Identifier]> = HashSet::new();
    let mut answered: HashMap<usize, bool> = HashMap::new();
    let failures = observations.iter().filter(|o| is_kind(o, kinds::FAILURE));
    // The last stored list of an address comes first.
    for observation in failures.rev() {
        if !seen.insert(&observation.subject) {
            continue;
        }
        let Some(device) = devices.index_of(&observation.subject) else {
            continue;
        };
        let answer = Failure::decode(observation.payload.as_slice()).is_ok_and(|f| f.answered);
        *answered.entry(device).or_default() |= answer;
    }
    answered
        .into_iter()
        .filter(|&(_, answer)| !answer)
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
                    key(theirs) == key(&end.port)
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
        let keys = ends.each_ref().map(|e| (e.device.clone(), key(&e.port)));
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
                    .is_some_and(|port| key(port) != key(&end.port));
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
    fn add(&mut self, report: &Report<'_>, devices: &Lookup<'_>) {
        let ids = neighbour_ids(&report.neighbor);
        if ids.is_empty() {
            return;
        }
        let reporter = &devices.devices()[report.reporter];
        let local_port = report.neighbor.local_port.clone().unwrap_or_default();
        let local = End {
            device: EndDevice::Known(reporter.id.clone()),
            port: resolve(&local_port, &reporter.interfaces),
        };
        let remote_port = report.neighbor.port.clone().unwrap_or_default();
        let remote = match devices.device(&ids) {
            Some(device) => End {
                device: EndDevice::Known(device.id.clone()),
                port: resolve(&remote_port, &device.interfaces),
            },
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
        let at = (local.device.clone(), key(&local.port));
        let index = *self.by_port.entry(at).or_insert_with(|| {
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
        let local_key = (local.device.clone(), key(&local.port));
        let remote_key = (remote.device.clone(), key(&remote.port));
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
    /// resolves that port, at the same port of its reporter. A link with every port resolved folds
    /// into none, nor does one whose own report names a port that resolves to no interface.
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
        let at_port: Vec<usize> = (0..self.links.len())
            .filter(|&j| {
                let other = &self.links[j];
                j != index
                    && other.compatible(link)
                    && other
                        .port_at(&open.device)
                        .is_some_and(|p| p.interface.is_some())
            })
            .filter(|&j| {
                self.links[j]
                    .port_at(&at.device)
                    .is_some_and(|p| key(p) == key(&at.port))
            })
            .collect();
        match at_port.as_slice() {
            [j] => Some(*j),
            _ => None,
        }
    }

    /// Folds each link into its target. A target has every port resolved, so two links that each
    /// name the other end's port by a name that resolves to no interface have no target and fold
    /// into none (N6). The links folded together are one, in the place of the one reported first,
    /// with the ports that resolve, the evidence of all, and a port hint for each port name that
    /// does not resolve.
    fn fold(&mut self) {
        let targets: Vec<Option<usize>> = (0..self.links.len()).map(|i| self.target(i)).collect();
        let mut groups: Vec<Vec<Building>> = Vec::new();
        let mut by_root: HashMap<usize, usize> = HashMap::new();
        for (index, link) in std::mem::take(&mut self.links).into_iter().enumerate() {
            let root = targets[index].unwrap_or(index);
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

    /// The topology: the links the reports derive, in their states, and the links set by hand over
    /// them (ARC-hand-set-links-are-corrections §4, §5). A derived link with the same two ends as a
    /// link set by hand joins its reports and port hints to that link, in its place. Another
    /// derived link at a port of a link set by hand is not listed. A link set by hand that joins
    /// none comes after the derived links. The ports, placeholders, and loop hints the reports
    /// derive stay.
    fn finish(mut self, silent: &HashSet<DeviceId>, by_hand: Vec<ByHand>) -> Topology {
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
        let at_hand: HashMap<&EndKey, usize> = by_hand
            .iter()
            .enumerate()
            .flat_map(|(index, hand)| hand.keys.iter().map(move |key| (key, index)))
            .collect();
        let mut hand_links: Vec<Option<Link>> = by_hand
            .iter()
            .map(|hand| {
                Some(Link {
                    ends: hand.ends.clone(),
                    state: State::ByHand,
                    evidence: vec![hand.correction.clone()],
                    port_hints: Vec::new(),
                })
            })
            .collect();
        let mut loops = Vec::new();
        // A derived link, or the place of the link set by hand it joins.
        let mut links: Vec<Result<Link, usize>> = Vec::new();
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
            let touched: BTreeSet<usize> = link
                .keys
                .iter()
                .filter_map(|key| at_hand.get(key).copied())
                .collect();
            match touched.first() {
                None => links.push(Ok(Link {
                    ends: link.ends,
                    state,
                    evidence,
                    port_hints: link.port_hints,
                })),
                Some(&hand) if same_ends(&by_hand[hand].keys, &link.keys) => {
                    let joined = hand_links[hand].as_mut().expect("a link set by hand");
                    for observation in evidence {
                        if !joined.evidence.contains(&observation) {
                            joined.evidence.push(observation);
                        }
                    }
                    joined.port_hints.extend(link.port_hints);
                    links.push(Err(hand));
                }
                Some(_) => {}
            }
        }
        let placed: HashSet<usize> = links
            .iter()
            .filter_map(|l| l.as_ref().err())
            .copied()
            .collect();
        links.extend((0..by_hand.len()).filter(|h| !placed.contains(h)).map(Err));
        let links = links
            .into_iter()
            .map(|slot| slot.unwrap_or_else(|hand| hand_links[hand].take().expect("placed once")))
            .collect();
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

/// Whether two links join the same two ends, in either order.
fn same_ends(one: &[EndKey; 2], other: &[EndKey; 2]) -> bool {
    (one[0] == other[0] && one[1] == other[1]) || (one[0] == other[1] && one[1] == other[0])
}
