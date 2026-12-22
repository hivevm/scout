//! Discovery: decides the targets of a run from its scope, the ranges it starts from, and the
//! neighbours its targets report.
//!
//! It is asked anew as the run goes on, with the observations and the jobs of the run so far, and
//! yields only jobs the run has not dispatched yet.

use std::collections::{HashMap, HashSet};
use std::net::IpAddr;

use core_model::kinds::{self, identifier};
use core_model::schema::topology::neighbor::v1::Neighbor;
use core_model::{AddressRange, Job, Observation, Scope};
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
    /// It announced no address.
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
/// an allowed range, within the hop limit. No job names an address that a job of the run already
/// names, so each target is queried once per run, whatever the run's targets report or fail with.
///
/// A device with any address in an exclusion gets no job, by what all the reports of the run so
/// far say of its addresses together, whatever their order. Two reports that share an address name
/// one device. A job that went out before such a report arrived is not taken back.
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
    let kept_out = kept_out(input.scope, &reports);
    let hops = hops(&dispatched, &reports);
    let mut found = Targets::default();
    for range in input.start {
        for address in range.addresses() {
            if allows(input.scope, address) && !kept_out.contains(&address) && taken.insert(address)
            {
                found.jobs.push(job(input, address, 0));
            }
        }
    }
    for report in &reports {
        if report.addresses.iter().any(|a| taken.contains(a)) {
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
    /// Those of them that are addresses.
    addresses: Vec<IpAddr>,
}

/// The neighbours the targets of the run reported, in the order of the observations. A report
/// whose reporter is no target of the run is left out, whoever else named the reporter.
fn reports(input: &RunInput<'_>, targeted: &HashSet<IpAddr>) -> Vec<Report> {
    let (name, version) = kinds::NEIGHBOR;
    input
        .observations
        .iter()
        .filter(|o| o.source.as_ref().is_some_and(|s| s.run == input.run))
        .filter(|o| {
            o.kind
                .as_ref()
                .is_some_and(|k| k.name == name && k.version == version)
        })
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
                .filter_map(|a| a.parse().ok())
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

/// Every address the reports name of a device with an address in an exclusion: each excluded
/// address they name, and each address reported together with one already kept out, over any
/// number of reports.
fn kept_out(scope: &Scope, reports: &[Report]) -> HashSet<IpAddr> {
    let mut kept_out: HashSet<IpAddr> = reports
        .iter()
        .flat_map(|r| r.addresses.iter().copied())
        .filter(|&a| excluded(scope, a))
        .collect();
    loop {
        let mut changed = false;
        for report in reports {
            if report.addresses.iter().any(|a| kept_out.contains(a)) {
                for &address in &report.addresses {
                    changed |= kept_out.insert(address);
                }
            }
        }
        if !changed {
            return kept_out;
        }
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
        scope: input.scope.name.clone(),
        target: address.to_string(),
        hop,
    }
}
