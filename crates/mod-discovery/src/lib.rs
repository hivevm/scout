//! Discovery: decides the targets of a run from its scope, the ranges it starts from, and the
//! neighbours its targets report.
//!
//! It is asked anew as the run goes on, with the observations and the jobs of the run so far, and
//! yields only jobs the run has not dispatched yet.

use std::collections::{HashMap, HashSet};
use std::net::IpAddr;

use core_app::{Fault, TargetFailure};
use core_model::kinds::{self, identifier};
use core_model::schema::collect::failure::v1::Failure;
use core_model::schema::topology::neighbor::v1::Neighbor;
use core_model::{AddressRange, Batch, Job, Observation, Scope};
use prost::Message;

/// What the targets of a run are decided from.
#[derive(Clone, Copy, Debug)]
pub struct RunInput<'a> {
    /// The run.
    pub run: &'a str,
    /// The scope the run is bound to.
    pub scope: &'a Scope,
    /// The ranges the run starts from.
    pub start: &'a [AddressRange],
    /// The observations of the scope so far.
    pub observations: &'a [Observation],
    /// The jobs dispatched so far; those of another run count for nothing.
    ///
    /// The caller may dispatch fewer jobs than it was yielded, such as a few at a time; those it
    /// held back are yielded again on the next call, unless a report that arrived meanwhile keeps
    /// them out.
    pub dispatched: &'a [Job],
}

/// The jobs to dispatch next, and the neighbours reported that no job queries.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Targets {
    /// The jobs to dispatch.
    pub jobs: Vec<Job>,
    /// The neighbours not queried.
    pub not_queried: Vec<NotQueried>,
}

/// A neighbour reported in the run that no job queries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotQueried {
    /// The target that reported it.
    pub reported_by: String,
    /// The management addresses it announced.
    pub addresses: Vec<String>,
    /// Why no job queries it.
    pub reason: Reason,
}

/// Why no job queries a neighbour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    /// It announced no address that names a device (API-devices-merge-by-identifier-strength §21).
    NoAddress,
    /// An address it announced, or that a report of the run names together with one of them, lies
    /// in an exclusion.
    Excluded,
    /// No address it announced lies in an allowed range.
    OutsideRanges,
    /// It lies more neighbour steps from the starting addresses than the hop limit allows.
    BeyondHopLimit,
}

/// The targets of a run: the jobs to dispatch next, and every neighbour reported so far that no
/// job queries.
///
/// The jobs are each address of the starting ranges that lies in an allowed range and in no
/// exclusion, then each neighbour reported by a target of the run whose management address lies in
/// an allowed range, within the hop limit.
///
/// A device's addresses are what all the reports of the run so far say of it together, whatever
/// their order: two reports that share an address name one device. An address that names no
/// device joins no two reports, and an IPv4-mapped address counts as its IPv4 address
/// (API-devices-merge-by-identifier-strength §21). No job names a device that a
/// job of the run already names at any of its addresses, so each device is queried once per run,
/// whatever the run's targets report or fail with. A device with any address in an exclusion gets
/// no job. A job that went out before a report said so is not taken back.
///
/// A neighbour's hop is the fewest neighbour steps from a starting address over the reports of the
/// run, whichever report came first.
#[must_use]
pub fn targets(input: &RunInput<'_>) -> Targets {
    let dispatched: Vec<&Job> = input
        .dispatched
        .iter()
        .filter(|job| job.run == input.run)
        .collect();
    let mut taken: HashSet<IpAddr> = dispatched
        .iter()
        .filter_map(|job| job.target.parse().ok())
        .collect();
    let reports = reports(input, &taken);
    let devices = Devices::new(&reports);
    let kept_out = devices.kept_out(input.scope);
    let hops = hops(&dispatched, &reports);
    let mut found = Targets::default();
    for range in input.start {
        for address in range.addresses() {
            if allows(input.scope, address)
                && !kept_out.contains(&address)
                && !devices.taken(&address, &taken)
            {
                taken.insert(address);
                found.jobs.push(job(input, address, 0));
            }
        }
    }
    for report in &reports {
        if report.addresses.iter().any(|a| devices.taken(a, &taken)) {
            continue;
        }
        match follow(input.scope, report, &kept_out, &hops) {
            Ok((address, hop)) => {
                taken.insert(address);
                found.jobs.push(job(input, address, hop));
            }
            Err(reason) => {
                let not_queried = NotQueried {
                    reported_by: report.reporter.to_string(),
                    addresses: report.announced.clone(),
                    reason,
                };
                if !found.not_queried.contains(&not_queried) {
                    found.not_queried.push(not_queried);
                }
            }
        }
    }
    found
}

/// One neighbour that a target of the run reported.
struct Report {
    reporter: IpAddr,
    /// The management addresses as announced.
    announced: Vec<String>,
    /// Those of them that are addresses and name a device, in their canonical form
    /// (API-devices-merge-by-identifier-strength §21).
    addresses: Vec<IpAddr>,
}

/// The neighbours the targets of the run reported, in the order of the observations. A report
/// whose reporter is no target of the run is left out, whoever else named the reporter.
fn reports(input: &RunInput<'_>, targeted: &HashSet<IpAddr>) -> Vec<Report> {
    input
        .observations
        .iter()
        .filter(|o| o.run() == input.run)
        .filter(|o| o.is(kinds::NEIGHBOR))
        .filter_map(|o| {
            let reporter = o
                .subject
                .iter()
                .find(|i| i.kind == identifier::ADDRESS)?
                .value
                .parse()
                .ok()
                .filter(|reporter| targeted.contains(reporter))?;
            let neighbor = Neighbor::decode(o.payload.as_slice()).ok()?;
            let addresses = neighbor
                .management_addresses
                .iter()
                .filter(|a| !identifier::names_no_device(a))
                .filter_map(|a| identifier::canonical(a).parse().ok())
                .collect();
            Some(Report {
                reporter,
                announced: neighbor.management_addresses,
                addresses,
            })
        })
        .collect()
}

/// The fewest neighbour steps from a starting address to each address dispatched or reported:
/// the hop of its job, or one more than the hop of a target of the run that reported it, whichever
/// is less. Only a target of the run passes a hop on.
fn hops(dispatched: &[&Job], reports: &[Report]) -> HashMap<IpAddr, u32> {
    let mut hops: HashMap<IpAddr, u32> = HashMap::new();
    for job in dispatched {
        if let Ok(address) = job.target.parse() {
            lower(&mut hops, address, job.hop);
        }
    }
    loop {
        let mut changed = false;
        for report in reports {
            if let Some(&hop) = hops.get(&report.reporter) {
                for &address in &report.addresses {
                    changed |= lower(&mut hops, address, hop.saturating_add(1));
                }
            }
        }
        if !changed {
            return hops;
        }
    }
}

/// The devices the reports of the run name, each by the addresses reported of it: two reports that
/// share an address name one device, over any number of reports.
struct Devices {
    /// The device of each address reported, as an index into `addresses`.
    device: HashMap<IpAddr, usize>,
    /// The addresses of each device; a device merged into a later one is left empty.
    addresses: Vec<Vec<IpAddr>>,
}

impl Devices {
    fn new(reports: &[Report]) -> Self {
        let mut devices = Self {
            device: HashMap::new(),
            addresses: Vec::new(),
        };
        for report in reports {
            let id = devices.addresses.len();
            let mut addresses = Vec::new();
            for &address in &report.addresses {
                match devices.device.get(&address) {
                    Some(&known) => addresses.append(&mut devices.addresses[known]),
                    None => addresses.push(address),
                }
            }
            addresses.sort_unstable();
            addresses.dedup();
            for &address in &addresses {
                devices.device.insert(address, id);
            }
            devices.addresses.push(addresses);
        }
        devices
    }

    /// The addresses of the device at the address: those the reports name of it, or the address
    /// alone where no report names it.
    fn of<'a>(&'a self, address: &'a IpAddr) -> &'a [IpAddr] {
        self.device
            .get(address)
            .map_or(std::slice::from_ref(address), |&d| &self.addresses[d])
    }

    /// Whether a job of the run already names an address of the device at the address.
    fn taken(&self, address: &IpAddr, taken: &HashSet<IpAddr>) -> bool {
        self.of(address).iter().any(|a| taken.contains(a))
    }

    /// Every address of a device with an address in an exclusion.
    fn kept_out(&self, scope: &Scope) -> HashSet<IpAddr> {
        self.addresses
            .iter()
            .filter(|addresses| addresses.iter().any(|&a| excluded(scope, a)))
            .flatten()
            .copied()
            .collect()
    }
}

/// Sets the hop of the address if it is less than the one known, and says whether it was.
fn lower(hops: &mut HashMap<IpAddr, u32>, address: IpAddr, hop: u32) -> bool {
    let lowered = hops.get(&address).is_none_or(|&known| hop < known);
    if lowered {
        hops.insert(address, hop);
    }
    lowered
}

/// The address and hop a job for the reported neighbour queries, or why none does.
fn follow(
    scope: &Scope,
    report: &Report,
    kept_out: &HashSet<IpAddr>,
    hops: &HashMap<IpAddr, u32>,
) -> Result<(IpAddr, u32), Reason> {
    if report.addresses.is_empty() {
        return Err(Reason::NoAddress);
    }
    if report.addresses.iter().any(|a| kept_out.contains(a)) {
        return Err(Reason::Excluded);
    }
    let address = *report
        .addresses
        .iter()
        .find(|&&a| in_ranges(scope, a))
        .ok_or(Reason::OutsideRanges)?;
    // The reporter is a target of the run, so its job gives it a hop, and each address it reports
    // one more at most.
    let hop = hops[&address];
    if hop > scope.hop_limit {
        return Err(Reason::BeyondHopLimit);
    }
    Ok((address, hop))
}

/// Whether an address may be a target: it lies in an allowed range and in no exclusion.
fn allows(scope: &Scope, address: IpAddr) -> bool {
    in_ranges(scope, address) && !excluded(scope, address)
}

fn in_ranges(scope: &Scope, address: IpAddr) -> bool {
    scope.ranges.iter().any(|r| r.contains(address))
}

fn excluded(scope: &Scope, address: IpAddr) -> bool {
    scope.exclusions.iter().any(|r| r.contains(address))
}

fn job(input: &RunInput<'_>, address: IpAddr, hop: u32) -> Job {
    Job {
        run: input.run.to_owned(),
        scope: input.scope.name.to_string(),
        target: address.to_string(),
        hop,
    }
}

/// The planner of a run, wired by `app`: the jobs of [`targets`], and the failures of
/// [`failures`].
#[derive(Clone, Copy, Debug, Default)]
pub struct Discovery;

impl core_app::Planner for Discovery {
    fn targets(&self, input: &core_app::PlanInput<'_>) -> Vec<Job> {
        targets(&RunInput {
            run: input.run,
            scope: input.scope,
            start: input.start,
            observations: input.observations,
            dispatched: input.dispatched,
        })
        .jobs
    }

    fn failures(&self, batch: &Batch) -> Vec<TargetFailure> {
        failures(batch)
    }
}

/// The failures of a batch that name a step: the target's, except the step
/// [`kinds::step::CLIENT`], where the collector's own client did not open and the fault is the
/// server's. A `collect.failure/1` that does not decode is the collector's fault, so the server's,
/// under the address of its subject.
#[must_use]
pub fn failures(batch: &Batch) -> Vec<TargetFailure> {
    batch
        .observations
        .iter()
        .filter(|o| o.is(kinds::FAILURE))
        .filter_map(|o| match Failure::decode(o.payload.as_slice()) {
            Ok(failure) if failure.step.is_empty() => None,
            Ok(failure) => Some(TargetFailure {
                fault: if failure.step == kinds::step::CLIENT {
                    Fault::Server
                } else {
                    Fault::Target
                },
                target: failure.target,
                step: failure.step,
                reason: failure.reason,
            }),
            Err(error) => Some(TargetFailure {
                target: o
                    .subject
                    .iter()
                    .find(|i| i.kind == identifier::ADDRESS)
                    .map(|i| i.value.clone())
                    .unwrap_or_default(),
                step: String::new(),
                reason: format!("a failure of the collector did not decode: {error}"),
                fault: Fault::Server,
            }),
        })
        .collect()
}
