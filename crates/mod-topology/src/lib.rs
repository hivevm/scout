//! The topology: derives links from the neighbours devices report and the devices of the inventory.
//!
//! Each report of a neighbour gives a link between two ends, each a device or a placeholder and a
//! port. The reports of one device in one run by one protocol form a list of its neighbours. The
//! lists in force of each device and protocol count, by the order stored
//! (API-subject-data-ends-after-absence §29, §30): a complete list replaces the lists stored before
//! it, and
//! an incomplete list only adds to them. Reports that name the same two ends are one link, which
//! rests on all of them.
//!
//! A link's state:
//! - confirmed, where both ends report it;
//! - one-sided, where one end reports it and the other does not contradict it;
//! - conflict, where the other end is a device that reports something else at that port, or
//!   reports the reporting device at another port;
//! - stale, where a device at one end is silent: the failure list in force of each of its subjects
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
//! gives. A description alone derives no link. An empty chassis ID, management address, or name is
//! none announced. A report that names no neighbour is dropped with its port. A chassis ID that is
//! a virtual MAC address of VRRP or HSRP is no identifier of a neighbour, beside what names no
//! device. A report left with no identifier gives no link and no placeholder, but it still names
//! its reporter's port, as no neighbour of that port, so it alone makes no port shared
//! (API-neighbours-end-at-their-endpoint §2 and §21).
//!
//! A report of a neighbour that no device holds ends at the endpoint that holds its chassis ID as
//! its `learned-mac`, where exactly one device holds it so, known by weak identifiers alone and
//! joined by no sighting of a query, and founds no placeholder
//! (API-neighbours-end-at-their-endpoint §23).
//!
//! Any other report of a neighbour that no device holds finds its placeholder by its strongest
//! identifier that names exactly one placeholder, unless the two contradict; else it joins the one
//! founded first of those its identifiers name and it does not contradict; else it founds one. A
//! chassis ID both hold decides whether they contradict; where none does, names that one protocol
//! reported do, and names of two protocols never contradict. Once all reports are read, each
//! placeholder, in the order founded, takes as its identifier the first of its identifiers that no
//! earlier one took: a chassis ID, then an address, then a name, and within one kind the value
//! that sorts first as text. One whose every identifier is taken joins the one founded first that
//! holds its first identifier. The links and the ports name each placeholder by that identifier
//! (API-neighbours-end-at-their-endpoint §22).
//!
//! A link of forwarding entries joins an endpoint to the port of a switch that learned it there,
//! where that port is no uplink and nothing is in doubt, with the forwarding entries as its
//! evidence (ARC-forwarding-links-only-beyond-doubt §1 to §6, §9 to §11). A port is an uplink
//! where a neighbour protocol reports at it, from either side, or where its switch learned another
//! switch. The endpoint counts as a neighbour of that port. A link of forwarding entries joins two
//! switches too, at facing ports at which no neighbour protocol reports, where each learned the
//! other there and the switches each learned there are disjoint and together every other switch of
//! the scope, unless either port would so join a third, or either switch learned another at an
//! interface it does not have (§7, §8). Its evidence is the entries of both ports that name the
//! other switch, and each switch counts as a neighbour of the other's port. No link of forwarding
//! entries stands beside a link that reports give between the same two devices. Its state is
//! derived, and stale at a silent device.
//!
//! Each endpoint that a listed link of forwarding entries places gets a location there. Each device
//! keeps its latest location from the earlier results, marked placed or left, and a location that
//! differs from it records a move, as its module `moves` says (ARC-moves-kept-by-the-topology).
//!
//! It is the `Deriver` named `topology` of `core-app`. It derives from the observations of a scope
//! and the devices the inventory derived for it in the same unit of work, which the core hands it
//! in its input (ARC-topology-derives-after-the-inventory §2, §3). Its types stand in
//! `core_model::topology`.

mod by_hand;
mod forwarding;
mod moves;
mod placeholder;
mod port;

use std::collections::{BTreeSet, HashMap, HashSet};

use core_app::{DeriveInput, Derived, Deriver};
use core_model::kinds::{self, identifier};
use core_model::schema::collect::failure::v1::Failure;
use core_model::schema::inventory::interface::v1::Interface;
use core_model::schema::topology::neighbor::v1::Neighbor;
use core_model::topology::{
    End, EndDevice, Link, Loop, Placeholder, Port, PortHint, PortRef, State, Topology,
};
use core_model::{Device, DeviceId, Identifier, Lookup, Observation, lists};
use prost::Message;

use by_hand::ByHand;
use placeholder::Placeholders;
use port::{PortKey, key, resolve};

/// The links each step examined, or one per lookup of an index in their place, counted in the
/// tests alone (Q-5). The tests see by them the scans that count each link; a scan that counts
/// nothing passes them.
#[cfg(test)]
pub(crate) mod probes {
    use std::cell::Cell;
    use std::thread::LocalKey;

    thread_local! {
        /// The links `Built::add_placed` examined for a link of the reports between the same two
        /// devices.
        pub(crate) static ADD_PLACED: Cell<usize> = const { Cell::new(0) };
        /// The links `moves::listed` examined for the one whose evidence places an endpoint.
        pub(crate) static LISTED: Cell<usize> = const { Cell::new(0) };
        /// The links `Built::target` examined for the one a link with a port that resolves to no
        /// interface folds into.
        pub(crate) static TARGET: Cell<usize> = const { Cell::new(0) };
    }

    /// Counts one link examined, or one lookup of an index.
    pub(crate) fn count(counter: &'static LocalKey<Cell<usize>>) {
        counter.with(|c| c.set(c.get() + 1));
    }
}

/// The devices at the two ends of a link, sorted, so that either order names the same pair.
fn pair(a: &EndDevice, b: &EndDevice) -> [EndDevice; 2] {
    let mut ends = [a.clone(), b.clone()];
    ends.sort();
    ends
}

/// The topology module.
#[derive(Debug, Default, Clone, Copy)]
pub struct Links;

impl Deriver for Links {
    fn name(&self) -> &'static str {
        "topology"
    }

    /// Derives the links of one scope from its observations and the devices in the input, and
    /// the latest locations and the moves from them and its earlier results. It derives no
    /// device.
    fn derive(&self, input: &DeriveInput) -> Derived {
        Derived {
            topology: links(&input.observations, &input.devices, &input.earlier.topology),
            ..Derived::default()
        }
    }
}

/// Derives the links of one scope, and the latest locations and the moves from the earlier
/// topology `earlier`.
fn links(observations: &[Observation], known: &[Device], earlier: &Topology) -> Topology {
    let devices = Lookup::new(known);
    let reports = current(read(observations, &devices));
    let silent: HashSet<DeviceId> = silent(observations, &devices)
        .into_iter()
        .map(|d| known[d].id.clone())
        .collect();
    let mut placeholders = Placeholders::default();
    let fars: Vec<Far<'_>> = reports
        .iter()
        .map(|report| far(report, &devices, &mut placeholders))
        .collect();
    let (placeholders, ids) = placeholders.written();
    let reported = reported_ports(&reports, &devices);
    let mut built = Built::default();
    for (report, far) in reports.iter().zip(&fars) {
        built.add(report, &devices, far, &ids);
    }
    let placed = forwarding::placed(observations, &devices, &reported);
    for placed in &placed {
        built.add_placed(placed, &devices);
    }
    let mut topology = built.finish(&silent, by_hand::read(observations, &devices), placeholders);
    moves::record(&mut topology, &placed, observations, &devices, earlier);
    topology
}

/// What a report's neighbour is.
enum Far<'a> {
    /// Nothing: the neighbour is left with no identifier.
    Nothing,
    /// The device the inventory holds it as.
    Device(&'a Device),
    /// A placeholder, by the order it was founded in.
    Placeholder(usize),
}

/// What a report's neighbour is: the device its identifiers name, else the endpoint its chassis ID
/// names (API-neighbours-end-at-their-endpoint §23), else the placeholder it finds or founds
/// (§22).
fn far<'a>(report: &Report<'_>, devices: &Lookup<'a>, placeholders: &mut Placeholders) -> Far<'a> {
    let ids = neighbour_ids(&report.neighbor);
    if ids.is_empty() {
        Far::Nothing
    } else if let Some(device) = devices.device(&ids).or_else(|| endpoint(&ids, devices)) {
        Far::Device(device)
    } else {
        Far::Placeholder(placeholders.add(ids, &report.neighbor.protocol))
    }
}

/// The endpoint that holds the chassis ID of a neighbour as its `learned-mac`, where exactly one
/// device holds it so, that device is known by weak identifiers alone, and no sighting of a query
/// has joined it (API-neighbours-end-at-their-endpoint §23). It is a lookup, and merges no two
/// devices.
///
/// A device does not keep its sightings, so the endpoint reads both conditions from what the
/// inventory lists: it holds no identifier but a `learned-mac`, and it was asked at no address. A
/// sighting of a query that the collector sends names the address it was asked at, which the
/// device's history of addresses keeps. A sighting of a query whose subject names no address and
/// no identifier that recognizes a device leaves neither, so a report still ends at an endpoint
/// that such a sighting joined.
fn endpoint<'a>(ids: &[Identifier], devices: &Lookup<'a>) -> Option<&'a Device> {
    let chassis_id = ids.iter().find(|id| id.kind == identifier::CHASSIS_ID)?;
    let learned = Identifier::of(identifier::LEARNED_MAC, &chassis_id.value);
    devices.device(&[learned]).filter(|device| {
        device.address_history.is_empty()
            && device
                .identifiers
                .iter()
                .all(|id| id.kind == identifier::LEARNED_MAC)
    })
}

/// One neighbour a device reported.
struct Report<'a> {
    /// Its place in the order stored.
    order: usize,
    observation: &'a Observation,
    reporter: usize,
    neighbor: Neighbor,
}

/// The reports of a device the inventory knows, in the order stored.
fn read<'a>(observations: &'a [Observation], devices: &Lookup<'_>) -> Vec<Report<'a>> {
    observations
        .iter()
        .enumerate()
        .filter(|(_, o)| o.is(kinds::NEIGHBOR))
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

/// The reports in force: per device and protocol, its lists in force by the order stored
/// (API-subject-data-ends-after-absence §30). A list of one protocol replaces none of another.
fn current(reports: Vec<Report<'_>>) -> Vec<Report<'_>> {
    lists::in_force(reports, |r| {
        ((r.reporter, r.neighbor.protocol.clone()), r.observation)
    })
}

/// Each port, as a device index and an interface index, at which a neighbour protocol reports: an
/// uplink (ARC-forwarding-links-only-beyond-doubt §4). A report in force names its reporter's
/// port, and the port of its neighbour where that is another device and the port resolves to an
/// interface of it.
fn reported_ports(reports: &[Report<'_>], devices: &Lookup<'_>) -> HashSet<(usize, u32)> {
    let port = |device: usize, reported: &Option<_>| {
        let reported = reported.clone().unwrap_or_default();
        let interfaces = &devices.devices()[device].interfaces;
        Some((device, resolve(&reported, interfaces).interface?))
    };
    reports
        .iter()
        .flat_map(|r| {
            let far = devices
                .index_of(&neighbour_ids(&r.neighbor))
                .filter(|&far| far != r.reporter);
            [
                port(r.reporter, &r.neighbor.local_port),
                far.and_then(|far| port(far, &r.neighbor.port)),
            ]
        })
        .flatten()
        .collect()
}

/// The devices silent by their failure lists (API-subject-data-ends-after-absence §27). Each query
/// sends
/// one complete list of failures under the asked address, empty where it failed in nothing, and
/// each failure of the list says whether the target answered. For each subject that resolves to a
/// device, its failure list in force counts, by the order stored (§29, §30).
/// A device is silent where
/// the list in force of every one of its subjects says the target did not answer. An observation of
/// another kind, `discovery.reachable/1` (N7) and a correction by hand (N8) among them, decides
/// nothing.
///
/// The key of a failure list is its whole subject, the asked address alone while every failure
/// names it so (§23), as the collector guarantees; a failure taken in by another source under
/// address and engine ID would count as a subject of its own. Where several lists of a subject are
/// in force, the subject answered where any of them says so.
fn silent(observations: &[Observation], devices: &Lookup<'_>) -> HashSet<usize> {
    let failures: Vec<&Observation> = observations
        .iter()
        .filter(|o| o.is(kinds::FAILURE))
        .collect();
    let mut answered: HashMap<usize, bool> = HashMap::new();
    for observation in lists::in_force(failures, |o| (o.subject.clone(), *o)) {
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

/// What a report names its neighbour by: its chassis ID, its management addresses in their
/// canonical form, and its name. An empty value is none announced. A chassis ID or a management
/// address that names no device is none of them, and nor is a chassis ID that is a virtual MAC
/// address (API-neighbours-end-at-their-endpoint §2 and §21).
fn neighbour_ids(neighbor: &Neighbor) -> Vec<Identifier> {
    let mut ids = Vec::new();
    if !neighbor.chassis_id.is_empty()
        && !identifier::names_no_device(&neighbor.chassis_id)
        && !identifier::is_virtual_router_mac(&neighbor.chassis_id)
    {
        ids.push(Identifier::of(identifier::CHASSIS_ID, &neighbor.chassis_id));
    }
    for address in &neighbor.management_addresses {
        if !address.is_empty() && !identifier::names_no_device(address) {
            ids.push(Identifier::of(
                identifier::ADDRESS,
                &identifier::canonical(address),
            ));
        }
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
    ports: Vec<PortBuilding>,
    by_port: HashMap<EndKey, usize>,
    /// The devices at the two ends of each link that reports give, sorted by `pair`.
    between: HashSet<[EndDevice; 2]>,
    /// The devices that report any neighbour.
    reporting: HashSet<EndDevice>,
    /// The links of endpoints that forwarding entries derive, in the order of their first entry.
    derived: Vec<Building>,
}

impl Built {
    /// Adds a report whose neighbour is `far`. `ids` holds the identifier written to each
    /// placeholder, by the order founded. A report that names its neighbour by anything names
    /// its reporter's port. A neighbour left with no identifier adds no neighbour to that port,
    /// and no link (API-neighbours-end-at-their-endpoint §21).
    fn add(&mut self, report: &Report<'_>, devices: &Lookup<'_>, far: &Far<'_>, ids: &[String]) {
        let neighbor = &report.neighbor;
        if neighbor.chassis_id.is_empty()
            && neighbor.management_addresses.iter().all(String::is_empty)
            && neighbor.name.is_empty()
        {
            return;
        }
        let reporter = &devices.devices()[report.reporter];
        let local_port = neighbor.local_port.clone().unwrap_or_default();
        let local = End {
            device: EndDevice::Known(reporter.id.clone()),
            port: resolve(&local_port, &reporter.interfaces),
        };
        let description = local
            .port
            .interface
            .and_then(|index| reporter.interfaces.iter().find(|i| i.index == index))
            .map(|i| i.description.as_str())
            .filter(|d| !d.is_empty())
            .unwrap_or(&local_port.description);
        let remote_port = neighbor.port.clone().unwrap_or_default();
        let remote = match far {
            Far::Nothing => {
                self.port(&local, description, None);
                return;
            }
            Far::Device(device) => End {
                device: EndDevice::Known(device.id.clone()),
                port: resolve(&remote_port, &device.interfaces),
            },
            Far::Placeholder(index) => End {
                device: EndDevice::Placeholder(ids[*index].clone()),
                port: resolve(&remote_port, &[]),
            },
        };
        self.reporting.insert(local.device.clone());
        self.port(&local, description, Some(&remote.device));
        self.link(local, remote, report.order, &report.observation.id);
    }

    /// Adds the link that forwarding entries place at a port of a switch, and its far device as a
    /// neighbour of that port: an endpoint, whose end names no port, or another switch, whose port
    /// gains the switch as its neighbour too. A link that reports give between the same two
    /// devices stands instead (ARC-forwarding-links-only-beyond-doubt §6, §7, §11).
    fn add_placed(&mut self, placed: &forwarding::Placed<'_>, devices: &Lookup<'_>) {
        let at = |device: usize, interface: Option<&Interface>| End {
            device: EndDevice::Known(devices.devices()[device].id.clone()),
            port: interface.map_or_else(PortRef::default, |i| PortRef {
                interface: Some(i.index),
                name: i.name.clone(),
            }),
        };
        let interface = &placed.interface;
        let local = at(placed.switch, Some(interface));
        let remote = at(placed.far, placed.far_interface);
        #[cfg(test)]
        probes::count(&probes::ADD_PLACED);
        if self.between.contains(&pair(&local.device, &remote.device)) {
            return;
        }
        self.port(&local, &interface.description, Some(&remote.device));
        if let Some(far) = placed.far_interface {
            self.port(&remote, &far.description, Some(&local.device));
        }
        let keys = [&local, &remote].map(|e| (e.device.clone(), key(&e.port)));
        self.derived.push(Building {
            ends: [local, remote],
            keys,
            evidence: placed.evidence.clone(),
            reported_from: BTreeSet::new(),
            port_hints: Vec::new(),
        });
    }

    /// Records a reporter's port with its description, and the neighbour reported there if any.
    fn port(&mut self, local: &End, description: &str, neighbour: Option<&EndDevice>) {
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
        if let Some(neighbour) = neighbour {
            building.neighbours.insert(neighbour.clone());
        }
    }

    fn link(&mut self, local: End, remote: End, order: usize, observation: &str) {
        let local_key = (local.device.clone(), key(&local.port));
        let remote_key = (remote.device.clone(), key(&remote.port));
        let mut ends = [local_key.clone(), remote_key.clone()];
        ends.sort();
        self.between.insert(pair(&local.device, &remote.device));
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

    /// The links, by the device and the key of the port at each of their ends.
    fn at_ports(&self) -> HashMap<(&EndDevice, PortKey), Vec<usize>> {
        let mut at_ports: HashMap<(&EndDevice, PortKey), Vec<usize>> = HashMap::new();
        for (j, link) in self.links.iter().enumerate() {
            for end in &link.ends {
                at_ports
                    .entry((&end.device, key(&end.port)))
                    .or_default()
                    .push(j);
            }
        }
        at_ports
    }

    /// The link a link with a port that does not resolve folds into: the one compatible link that
    /// resolves that port, at the same port of its reporter, found through `at_ports`, the index
    /// `Built::at_ports` builds once per fold. A link with every port resolved folds into none, nor
    /// does one whose own report names a port that resolves to no interface.
    fn target(
        &self,
        index: usize,
        at_ports: &HashMap<(&EndDevice, PortKey), Vec<usize>>,
    ) -> Option<usize> {
        let link = &self.links[index];
        if !link.may_fold() || link.resolved() {
            return None;
        }
        let [at, open] = if link.ends[0].port.interface.is_some() {
            [&link.ends[0], &link.ends[1]]
        } else {
            [&link.ends[1], &link.ends[0]]
        };
        let at_port: Vec<usize> = at_ports
            .get(&(&at.device, key(&at.port)))
            .into_iter()
            .flatten()
            .copied()
            .filter(|&j| {
                #[cfg(test)]
                probes::count(&probes::TARGET);
                let other = &self.links[j];
                j != index
                    && other.compatible(link)
                    && other
                        .port_at(&open.device)
                        .is_some_and(|p| p.interface.is_some())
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
        let targets: Vec<Option<usize>> = {
            let at_ports = self.at_ports();
            (0..self.links.len())
                .map(|i| self.target(i, &at_ports))
                .collect()
        };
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
    /// A link compatible with the first does not contradict it: a port that resolves to no
    /// interface contradicts no port.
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

    /// The topology: the links the reports derive, in their states, then the links of endpoints
    /// and of two switches that forwarding entries derive, in the state derived, and the links
    /// set by hand over them (ARC-hand-set-links-are-corrections §4, §5). A derived link with the
    /// same two ends as a link set by hand joins its reports and port hints to that link, in its
    /// place. Another derived link at a port of a link set by hand is not listed. A link set by
    /// hand that joins none comes after the derived links. The ports, placeholders, and loop hints
    /// the reports derive stay. A link at a silent device is stale, one in the state derived too.
    fn finish(
        mut self,
        silent: &HashSet<DeviceId>,
        by_hand: Vec<ByHand>,
        placeholders: Vec<Placeholder>,
    ) -> Topology {
        self.fold();
        let conflicts = self.conflicts();
        let mut states: Vec<State> = (0..self.links.len())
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
        states.extend(self.derived.iter().map(|_| State::Derived));
        self.links.append(&mut self.derived);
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
            placeholders,
            ports: self
                .ports
                .into_iter()
                .map(|mut p| {
                    p.port.shared = p.neighbours.len() > 1;
                    p.port
                })
                .collect(),
            loops,
            ..Topology::default()
        }
    }
}

/// Whether two links join the same two ends, in either order.
fn same_ends(one: &[EndKey; 2], other: &[EndKey; 2]) -> bool {
    (one[0] == other[0] && one[1] == other[1]) || (one[0] == other[1] && one[1] == other[0])
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_model::kinds::{forwarding_status, port_id};
    use core_model::schema::topology::forwarding::v1::Forwarding;
    use core_model::schema::topology::neighbor::v1::Port as Reported;
    use core_model::{Kind, Source};

    const ENDPOINTS: usize = 10;

    fn address(i: usize) -> String {
        format!("2001:db8::{:x}", i + 1)
    }

    /// The MAC address `e` of switch `i`: its own at 0, else that of its endpoint `e`, each
    /// locally administered.
    fn mac(i: usize, e: usize) -> String {
        format!("02:00:00:{:02x}:{:02x}:{e:02x}", i >> 8, i & 0xff)
    }

    /// The switches, each with its address, its own MAC address, and the interfaces `ge1` to
    /// `ge3`, and the endpoints the inventory founded from what they learned.
    fn devices(count: usize) -> Vec<Device> {
        let mut devices = Vec::new();
        for i in 0..count {
            devices.push(Device {
                id: DeviceId(format!("s{i}")),
                scope: "load".into(),
                identifiers: vec![
                    Identifier::of(identifier::ADDRESS, &address(i)),
                    Identifier::of(identifier::MAC, &mac(i, 0)),
                ],
                interfaces: (1..=3)
                    .map(|index| Interface {
                        index,
                        name: format!("ge{index}"),
                        ..Interface::default()
                    })
                    .collect(),
                ..Device::default()
            });
            devices.extend((1..=ENDPOINTS).map(|e| Device {
                id: DeviceId(format!("s{i}e{e}")),
                scope: "load".into(),
                identifiers: vec![Identifier::of(identifier::LEARNED_MAC, &mac(i, e))],
                ..Device::default()
            }));
        }
        devices
    }

    /// One run over `count` switches: each but the first reports the one before it as its
    /// neighbour, at its own `ge1` and that one's `ge2`, and each learned its endpoints at `ge3`.
    fn observations(count: usize) -> Vec<Observation> {
        let mut observations = Vec::new();
        let mut add = |i: usize, kind: (&str, u32), payload: Vec<u8>| {
            let n = observations.len();
            observations.push(Observation {
                id: format!("o{n}"),
                source: Some(Source {
                    collector: "c1".into(),
                    adapter: "test".into(),
                    run: "r1".into(),
                }),
                observed_at_ms: 1_000,
                scope: "load".into(),
                subject: vec![Identifier::of(identifier::ADDRESS, &address(i))],
                kind: Some(Kind::of(kind.0, kind.1)),
                complete: true,
                payload,
            });
        };
        let named = |id: &str| Reported {
            id: id.into(),
            id_type: port_id::INTERFACE_NAME.into(),
            ..Reported::default()
        };
        for i in 0..count {
            if i > 0 {
                let neighbor = Neighbor {
                    protocol: "p1".into(),
                    local_port: Some(named("ge1")),
                    management_addresses: vec![address(i - 1)],
                    port: Some(named("ge2")),
                    ..Neighbor::default()
                };
                add(i, kinds::NEIGHBOR, neighbor.encode_to_vec());
            }
            for e in 1..=ENDPOINTS {
                let entry = Forwarding {
                    mac: mac(i, e),
                    interface_index: 3,
                    bridge_port: 3,
                    vlan: 0,
                    status: forwarding_status::LEARNED.into(),
                };
                add(i, kinds::FORWARDING, entry.encode_to_vec());
            }
        }
        observations
    }

    /// The links `Built::add_placed` and `moves::listed` examined in one derivation over `count`
    /// switches, after asserting what it derived: a link of the reports between each two
    /// neighbouring switches, and a link of forwarding entries and a location for each endpoint.
    fn examined(count: usize) -> (usize, usize) {
        probes::ADD_PLACED.set(0);
        probes::LISTED.set(0);
        let topology = links(&observations(count), &devices(count), &Topology::default());
        let derived = topology
            .links
            .iter()
            .filter(|l| l.state == State::Derived)
            .count();
        assert_eq!(
            (topology.links.len() - derived, derived),
            (count - 1, count * ENDPOINTS)
        );
        assert_eq!(topology.locations.len(), count * ENDPOINTS);
        (probes::ADD_PLACED.get(), probes::LISTED.get())
    }

    // Verifies: Q-5
    #[test]
    fn placing_twice_the_endpoints_examines_at_most_two_and_a_half_times_the_links() {
        let (small, _) = examined(50);
        let (large, _) = examined(100);
        assert!(
            small > 0 && large * 2 <= small * 5,
            "{small} links examined for 50 switches, {large} for 100"
        );
    }

    // Verifies: Q-5
    #[test]
    fn locating_twice_the_endpoints_examines_at_most_two_and_a_half_times_the_links() {
        let (_, small) = examined(50);
        let (_, large) = examined(100);
        assert!(
            small > 0 && large * 2 <= small * 5,
            "{small} links examined for 50 switches, {large} for 100"
        );
    }

    /// One run over `count` switches, each of which reports at its `ge1` a neighbour that does not
    /// report, at a port named `eth0` that resolves to no interface.
    fn unreported(count: usize) -> Vec<Observation> {
        (0..count)
            .map(|i| {
                let named = |id: &str| Reported {
                    id: id.into(),
                    id_type: port_id::INTERFACE_NAME.into(),
                    ..Reported::default()
                };
                let neighbor = Neighbor {
                    protocol: "p1".into(),
                    local_port: Some(named("ge1")),
                    management_addresses: vec![format!("2001:db8:1::{:x}", i + 1)],
                    port: Some(named("eth0")),
                    ..Neighbor::default()
                };
                Observation {
                    id: format!("o{i}"),
                    source: Some(Source {
                        collector: "c1".into(),
                        adapter: "test".into(),
                        run: "r1".into(),
                    }),
                    observed_at_ms: 1_000,
                    scope: "load".into(),
                    subject: vec![Identifier::of(identifier::ADDRESS, &address(i))],
                    kind: Some(Kind::of(kinds::NEIGHBOR.0, kinds::NEIGHBOR.1)),
                    complete: true,
                    payload: neighbor.encode_to_vec(),
                }
            })
            .collect()
    }

    /// The links `Built::target` examined in one derivation over `count` switches, after
    /// asserting what it derived: a link from each switch's `ge1` to a placeholder at `eth0`.
    fn targeted(count: usize) -> usize {
        probes::TARGET.set(0);
        let topology = links(&unreported(count), &devices(count), &Topology::default());
        assert_eq!(topology.placeholders.len(), count);
        let mut ends: Vec<(EndDevice, Option<u32>, String, Option<u32>)> = topology
            .links
            .iter()
            .map(|l| {
                let [at, open] = &l.ends;
                assert!(matches!(open.device, EndDevice::Placeholder(_)));
                (
                    at.device.clone(),
                    at.port.interface,
                    open.port.name.clone(),
                    open.port.interface,
                )
            })
            .collect();
        ends.sort();
        let mut expected: Vec<_> = (0..count)
            .map(|i| {
                (
                    EndDevice::Known(DeviceId(format!("s{i}"))),
                    Some(1),
                    "eth0".to_owned(),
                    None,
                )
            })
            .collect();
        expected.sort();
        assert_eq!(ends, expected);
        probes::TARGET.get()
    }

    // Verifies: Q-5
    #[test]
    fn folding_twice_the_open_links_examines_at_most_two_and_a_half_times_the_links() {
        let small = targeted(50);
        let large = targeted(100);
        assert!(
            small > 0 && large * 2 <= small * 5,
            "{small} links examined for 50 switches, {large} for 100"
        );
    }
}
