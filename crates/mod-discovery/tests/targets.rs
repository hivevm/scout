//! The targets of a run, through the deriver of discovery, fed with a scope and generated
//! observations: the cases D1–D4, which decide that an excluded address and a neighbour outside
//! every range get no job, that a failure for wrong credentials repeats no job in the run, and
//! that a neighbour reported twice gets one job; the hop limit; and exclusions that overlap a
//! range.

use std::collections::HashSet;

use core_model::kinds;
use core_model::schema::collect::failure::v1::Failure;
use core_model::schema::topology::neighbor::v1::Neighbor;
use core_model::{AddressRange, Identifier, Job, Kind, Observation, Scope, Source};
use mod_discovery::{NotQueried, Reason, RunInput, targets};
use prost::Message;

const RUN: &str = "r1";

/// A range from its text: one address, or a first and a last joined by `-`.
fn range(text: &str) -> AddressRange {
    let (first, last) = text.split_once('-').unwrap_or((text, text));
    AddressRange::new(first.parse().unwrap(), last.parse().unwrap()).unwrap()
}

fn scope(ranges: &[&str], exclusions: &[&str], hop_limit: u32) -> Scope {
    Scope {
        name: core_model::Name::new("lab").unwrap(),
        ranges: ranges.iter().map(|r| range(r)).collect(),
        exclusions: exclusions.iter().map(|r| range(r)).collect(),
        hop_limit,
    }
}

fn observation(run: &str, subject: &str, kind: (&str, u32), payload: Vec<u8>) -> Observation {
    Observation {
        id: format!("{run}/{subject}/{}/{}", kind.0, payload.len()),
        source: Some(Source {
            collector: "c1".into(),
            adapter: "test".into(),
            run: run.into(),
        }),
        observed_at_ms: 1_000,
        scope: "lab".into(),
        subject: vec![Identifier::of("address", subject)],
        kind: Some(Kind::of(kind.0, kind.1)),
        complete: true,
        payload,
    }
}

/// A run in progress: what it has dispatched and what its targets reported.
struct Run {
    scope: Scope,
    start: Vec<AddressRange>,
    observations: Vec<Observation>,
    dispatched: Vec<Job>,
    not_queried: Vec<NotQueried>,
}

impl Run {
    fn new(scope: Scope, start: &[&str]) -> Self {
        Self {
            scope,
            start: start.iter().map(|r| range(r)).collect(),
            observations: Vec::new(),
            dispatched: Vec::new(),
            not_queried: Vec::new(),
        }
    }

    /// Asks for the targets, dispatches every job yielded, and names their targets.
    fn step(&mut self) -> Vec<String> {
        self.step_dispatching(usize::MAX)
    }

    /// Asks for the targets, dispatches the first `count` jobs yielded, and names the targets of
    /// all of them.
    fn step_dispatching(&mut self, count: usize) -> Vec<String> {
        let found = targets(&RunInput {
            run: RUN,
            scope: &self.scope,
            start: &self.start,
            observations: &self.observations,
            dispatched: &self.dispatched,
        });
        self.not_queried = found.not_queried;
        let named = found.jobs.iter().map(|j| j.target.clone()).collect();
        self.dispatched.extend(found.jobs.into_iter().take(count));
        named
    }

    fn reports(&mut self, reporter: &str, addresses: &[&str]) -> &mut Self {
        self.reports_in(RUN, reporter, addresses)
    }

    fn reports_in(&mut self, run: &str, reporter: &str, addresses: &[&str]) -> &mut Self {
        let payload = Neighbor {
            management_addresses: addresses.iter().map(|&a| a.into()).collect(),
            ..Neighbor::default()
        };
        self.observations.push(observation(
            run,
            reporter,
            kinds::NEIGHBOR,
            payload.encode_to_vec(),
        ));
        self
    }

    fn fails(&mut self, target: &str, reason: &str) -> &mut Self {
        let payload = Failure {
            target: target.into(),
            step: "system".into(),
            reason: reason.into(),
            answered: false,
        };
        self.observations.push(observation(
            RUN,
            target,
            kinds::FAILURE,
            payload.encode_to_vec(),
        ));
        self
    }

    /// How many jobs of the run named the address.
    fn jobs_naming(&self, address: &str) -> usize {
        self.dispatched
            .iter()
            .filter(|j| j.target == address)
            .count()
    }

    fn hop_of(&self, address: &str) -> u32 {
        let job = self.dispatched.iter().find(|j| j.target == address);
        job.unwrap_or_else(|| panic!("no job names {address}")).hop
    }

    fn reason_for(&self, address: &str) -> Option<Reason> {
        self.not_queried
            .iter()
            .find(|n| n.addresses.iter().any(|a| a == address))
            .map(|n| n.reason)
    }
}

// Verifies: G-1 Q-2
#[test]
fn d1_an_excluded_address_is_named_by_no_job() {
    let mut run = Run::new(
        scope(&["192.0.2.1-192.0.2.5"], &["192.0.2.3"], 2),
        &["192.0.2.1-192.0.2.5"],
    );
    assert_eq!(
        run.step(),
        ["192.0.2.1", "192.0.2.2", "192.0.2.4", "192.0.2.5"]
    );
    run.reports("192.0.2.1", &["192.0.2.3"]);
    assert!(run.step().is_empty());
    assert_eq!(run.jobs_naming("192.0.2.3"), 0);
    assert_eq!(run.reason_for("192.0.2.3"), Some(Reason::Excluded));
}

// Verifies: G-2
#[test]
fn d2_a_neighbour_outside_every_range_is_recorded_and_named_by_no_job() {
    let mut run = Run::new(scope(&["192.0.2.1-192.0.2.9"], &[], 2), &["192.0.2.1"]);
    run.step();
    run.reports("192.0.2.1", &["198.51.100.1"]);
    assert!(run.step().is_empty());
    assert_eq!(run.jobs_naming("198.51.100.1"), 0);
    assert_eq!(
        run.not_queried,
        [NotQueried {
            reported_by: "192.0.2.1".into(),
            addresses: vec!["198.51.100.1".into()],
            reason: Reason::OutsideRanges,
        }]
    );
}

// Verifies: G-2
#[test]
fn d3_a_failure_for_wrong_credentials_repeats_no_job_in_the_run() {
    let mut run = Run::new(
        scope(&["192.0.2.1-192.0.2.9"], &[], 2),
        &["192.0.2.1-192.0.2.2"],
    );
    run.step();
    run.reports("192.0.2.1", &["192.0.2.7"]);
    assert_eq!(run.step(), ["192.0.2.7"]);
    run.fails("192.0.2.2", "credentials refused")
        .fails("192.0.2.7", "credentials refused");
    assert!(run.step().is_empty());
    for address in ["192.0.2.1", "192.0.2.2", "192.0.2.7"] {
        assert_eq!(run.jobs_naming(address), 1, "{address}");
    }
}

// Verifies: G-2
#[test]
fn d4_two_devices_reporting_the_same_new_neighbour_make_one_job() {
    let mut run = Run::new(
        scope(&["192.0.2.1-192.0.2.9"], &[], 2),
        &["192.0.2.1-192.0.2.2"],
    );
    run.step();
    run.reports("192.0.2.1", &["192.0.2.7"])
        .reports("192.0.2.2", &["192.0.2.7"]);
    assert_eq!(run.step(), ["192.0.2.7"]);
    assert_eq!(run.hop_of("192.0.2.7"), 1);
}

// Verifies: G-2
#[test]
fn d4_a_neighbour_reported_again_in_a_later_step_makes_no_second_job() {
    let mut run = Run::new(
        scope(&["192.0.2.1-192.0.2.9"], &[], 2),
        &["192.0.2.1-192.0.2.2"],
    );
    run.step();
    run.reports("192.0.2.1", &["192.0.2.7"]);
    assert_eq!(run.step(), ["192.0.2.7"]);
    run.reports("192.0.2.2", &["192.0.2.7"])
        .reports("192.0.2.7", &["192.0.2.1"]);
    assert!(run.step().is_empty());
    assert_eq!(run.jobs_naming("192.0.2.7"), 1);
    assert_eq!(run.jobs_naming("192.0.2.1"), 1);
}

// Verifies: G-2
#[test]
fn with_a_hop_limit_of_1_a_neighbour_of_a_neighbour_is_named_by_no_job() {
    let mut run = Run::new(scope(&["192.0.2.1-192.0.2.9"], &[], 1), &["192.0.2.1"]);
    assert_eq!(run.step(), ["192.0.2.1"]);
    run.reports("192.0.2.1", &["192.0.2.2"]);
    assert_eq!(run.step(), ["192.0.2.2"]);
    run.reports("192.0.2.2", &["192.0.2.3"]);
    assert!(run.step().is_empty());
    assert_eq!(run.jobs_naming("192.0.2.3"), 0);
    assert_eq!(run.reason_for("192.0.2.3"), Some(Reason::BeyondHopLimit));
}

// Verifies: G-2
#[test]
fn with_a_hop_limit_of_0_no_neighbour_is_followed() {
    let mut run = Run::new(scope(&["192.0.2.1-192.0.2.9"], &[], 0), &["192.0.2.1"]);
    run.step();
    run.reports("192.0.2.1", &["192.0.2.2"]);
    assert!(run.step().is_empty());
    assert_eq!(run.reason_for("192.0.2.2"), Some(Reason::BeyondHopLimit));
}

// Verifies: G-2
#[test]
fn a_neighbour_counts_its_steps_by_the_shortest_path_whatever_reported_first() {
    // 192.0.2.4 is two steps away through .2, but one from .1, whose report arrives later; so its
    // neighbour .5 lies two steps away, within the limit.
    let mut run = Run::new(scope(&["192.0.2.1-192.0.2.9"], &[], 2), &["192.0.2.1"]);
    run.step();
    run.reports("192.0.2.1", &["192.0.2.2"]);
    run.step();
    run.reports("192.0.2.2", &["192.0.2.4"]);
    run.step();
    assert_eq!(run.hop_of("192.0.2.4"), 2);
    run.reports("192.0.2.1", &["192.0.2.2", "192.0.2.4"])
        .reports("192.0.2.4", &["192.0.2.5"]);
    assert_eq!(run.step(), ["192.0.2.5"]);
    assert_eq!(run.hop_of("192.0.2.5"), 2);
}

// Verifies: G-1 Q-2
#[test]
fn an_exclusion_overlapping_a_range_in_part_leaves_the_addresses_outside_it() {
    let mut run = Run::new(
        scope(&["192.0.2.1-192.0.2.10"], &["192.0.2.8-192.0.2.20"], 2),
        &["192.0.2.1-192.0.2.10"],
    );
    let swept = run.step();
    let expected: Vec<String> = (1..=7).map(|n| format!("192.0.2.{n}")).collect();
    assert_eq!(swept, expected);
    run.reports("192.0.2.1", &["192.0.2.9"])
        .reports("192.0.2.2", &["192.0.2.15"]);
    assert!(run.step().is_empty());
    assert_eq!(run.reason_for("192.0.2.9"), Some(Reason::Excluded));
    assert_eq!(run.reason_for("192.0.2.15"), Some(Reason::Excluded));
}

// Verifies: G-1
#[test]
fn a_starting_address_outside_the_ranges_is_no_target() {
    let mut run = Run::new(
        scope(&["192.0.2.1-192.0.2.2"], &[], 2),
        &["192.0.2.1-192.0.2.4", "198.51.100.1"],
    );
    assert_eq!(run.step(), ["192.0.2.1", "192.0.2.2"]);
}

// Verifies: G-1
#[test]
fn overlapping_starting_ranges_name_each_address_once() {
    let mut run = Run::new(
        scope(&["192.0.2.1-192.0.2.9"], &[], 2),
        &["192.0.2.1-192.0.2.3", "192.0.2.2-192.0.2.4"],
    );
    assert_eq!(
        run.step(),
        ["192.0.2.1", "192.0.2.2", "192.0.2.3", "192.0.2.4"]
    );
    assert!(run.step().is_empty());
}

// Verifies: G-2 Q-2
#[test]
fn a_neighbour_with_any_excluded_address_is_named_by_no_job() {
    let mut run = Run::new(
        scope(&["192.0.2.1-192.0.2.9"], &["192.0.2.8"], 2),
        &["192.0.2.1"],
    );
    run.step();
    run.reports("192.0.2.1", &["192.0.2.8", "192.0.2.7"]);
    assert!(run.step().is_empty());
    assert_eq!(run.reason_for("192.0.2.7"), Some(Reason::Excluded));
}

// Verifies: G-2
#[test]
fn a_neighbour_is_queried_at_its_first_address_in_the_ranges() {
    let mut run = Run::new(scope(&["192.0.2.1-192.0.2.9"], &[], 2), &["192.0.2.1"]);
    run.step();
    run.reports(
        "192.0.2.1",
        &["198.51.100.1", "not an address", "192.0.2.6"],
    );
    assert_eq!(run.step(), ["192.0.2.6"]);
}

// Verifies: G-2
#[test]
fn a_neighbour_without_an_address_is_recorded_and_named_by_no_job() {
    let mut run = Run::new(scope(&["192.0.2.1-192.0.2.9"], &[], 2), &["192.0.2.1"]);
    run.step();
    run.reports("192.0.2.1", &[]);
    assert!(run.step().is_empty());
    assert_eq!(run.not_queried[0].reason, Reason::NoAddress);
}

// Verifies: G-2
#[test]
fn a_report_of_another_run_or_of_no_target_of_the_run_makes_no_job() {
    let mut run = Run::new(scope(&["192.0.2.1-192.0.2.9"], &[], 2), &["192.0.2.1"]);
    run.step();
    run.reports_in("r0", "192.0.2.1", &["192.0.2.5"])
        .reports("192.0.2.9", &["192.0.2.6"]);
    assert!(run.step().is_empty());
    assert!(run.not_queried.is_empty());
}

// Verifies: G-1
#[test]
fn a_job_names_its_run_and_scope() {
    let mut run = Run::new(scope(&["192.0.2.1"], &[], 0), &["192.0.2.1"]);
    run.step();
    assert_eq!(
        run.dispatched,
        [Job {
            run: RUN.into(),
            scope: "lab".into(),
            target: "192.0.2.1".into(),
            hop: 0,
        }]
    );
}

// Verifies: G-1
#[test]
fn a_job_of_another_run_does_not_keep_its_target_from_this_run() {
    let mut run = Run::new(
        scope(&["192.0.2.1-192.0.2.2"], &[], 0),
        &["192.0.2.1-192.0.2.2"],
    );
    run.dispatched.push(Job {
        run: "r0".into(),
        scope: "lab".into(),
        target: "192.0.2.1".into(),
        hop: 0,
    });
    assert_eq!(run.step(), ["192.0.2.1", "192.0.2.2"]);
}

// Verifies: G-2
#[test]
fn a_reporter_outside_the_ranges_is_no_target_and_its_report_makes_no_job() {
    let mut run = Run::new(scope(&["192.0.2.1-192.0.2.9"], &[], 2), &["192.0.2.1"]);
    run.step();
    run.reports("192.0.2.1", &["198.51.100.1"])
        .reports("198.51.100.1", &["192.0.2.5"]);
    assert!(run.step().is_empty());
    assert_eq!(run.jobs_naming("192.0.2.5"), 0);
    assert_eq!(run.reason_for("192.0.2.5"), None);
}

// Verifies: G-1 Q-2
#[test]
fn an_excluded_reporter_is_no_target_and_its_report_makes_no_job() {
    let mut run = Run::new(
        scope(&["192.0.2.1-192.0.2.9"], &["192.0.2.8"], 2),
        &["192.0.2.1"],
    );
    run.step();
    run.reports("192.0.2.1", &["192.0.2.8"])
        .reports("192.0.2.8", &["192.0.2.5"]);
    assert!(run.step().is_empty());
    assert_eq!(run.jobs_naming("192.0.2.5"), 0);
    assert_eq!(run.reason_for("192.0.2.5"), None);
}

// Verifies: G-2
#[test]
fn a_reporter_beyond_the_hop_limit_is_no_target_and_its_report_is_not_followed() {
    let mut run = Run::new(scope(&["192.0.2.1-192.0.2.9"], &[], 1), &["192.0.2.1"]);
    run.step();
    run.reports("192.0.2.1", &["192.0.2.2"]);
    run.step();
    run.reports("192.0.2.2", &["192.0.2.3"])
        .reports("192.0.2.3", &["192.0.2.4"]);
    assert!(run.step().is_empty());
    assert_eq!(run.reason_for("192.0.2.3"), Some(Reason::BeyondHopLimit));
    assert_eq!(run.reason_for("192.0.2.4"), None);
}

// Verifies: G-1 Q-2
#[test]
fn a_neighbour_excluded_by_one_report_gets_no_job_by_another_whatever_their_order() {
    for excluding_first in [true, false] {
        let mut run = Run::new(
            scope(&["192.0.2.1-192.0.2.9"], &["192.0.2.8"], 2),
            &["192.0.2.1-192.0.2.2"],
        );
        run.step();
        if excluding_first {
            run.reports("192.0.2.1", &["192.0.2.7", "192.0.2.8"])
                .reports("192.0.2.2", &["192.0.2.7"]);
        } else {
            run.reports("192.0.2.2", &["192.0.2.7"])
                .reports("192.0.2.1", &["192.0.2.7", "192.0.2.8"]);
        }
        assert!(run.step().is_empty(), "excluding first: {excluding_first}");
        assert_eq!(run.jobs_naming("192.0.2.7"), 0);
        assert_eq!(
            run.not_queried
                .iter()
                .filter(|n| n.reason == Reason::Excluded)
                .map(|n| n.reported_by.as_str())
                .collect::<HashSet<_>>(),
            HashSet::from(["192.0.2.1", "192.0.2.2"]),
            "excluding first: {excluding_first}"
        );
    }
}

// Verifies: G-1 Q-2
#[test]
fn an_exclusion_carries_over_every_report_that_shares_an_address() {
    // .6 and .7 are one device by the second report, and .7 and .8 by the third.
    let mut run = Run::new(
        scope(&["192.0.2.1-192.0.2.9"], &["192.0.2.8"], 2),
        &["192.0.2.1-192.0.2.3"],
    );
    run.step();
    run.reports("192.0.2.1", &["192.0.2.6"])
        .reports("192.0.2.2", &["192.0.2.6", "192.0.2.7"])
        .reports("192.0.2.3", &["192.0.2.7", "192.0.2.8"]);
    assert!(run.step().is_empty());
    assert_eq!(run.reason_for("192.0.2.6"), Some(Reason::Excluded));
}

// Verifies: G-1 Q-2
#[test]
fn a_starting_address_of_a_device_reported_with_an_excluded_address_gets_no_job() {
    // The caller dispatches one job at a time, so .4 and .5 are still held back when .1 reports.
    let mut run = Run::new(
        scope(&["192.0.2.1-192.0.2.9"], &["192.0.2.8"], 2),
        &["192.0.2.1", "192.0.2.4-192.0.2.5"],
    );
    assert_eq!(
        run.step_dispatching(1),
        ["192.0.2.1", "192.0.2.4", "192.0.2.5"]
    );
    run.reports("192.0.2.1", &["192.0.2.5", "192.0.2.8"]);
    assert_eq!(run.step(), ["192.0.2.4"]);
    assert_eq!(run.jobs_naming("192.0.2.5"), 0);
}

// Verifies: G-2
#[test]
fn a_device_reported_under_two_address_lists_gets_one_job_whatever_their_order() {
    for longer_first in [true, false] {
        let mut run = Run::new(
            scope(&["192.0.2.1-192.0.2.9"], &[], 2),
            &["192.0.2.1-192.0.2.2"],
        );
        run.step();
        if longer_first {
            run.reports("192.0.2.1", &["192.0.2.7", "192.0.2.6"])
                .reports("192.0.2.2", &["192.0.2.6"]);
        } else {
            run.reports("192.0.2.2", &["192.0.2.6"])
                .reports("192.0.2.1", &["192.0.2.7", "192.0.2.6"]);
        }
        assert_eq!(run.step().len(), 1, "longer first: {longer_first}");
        assert!(run.step().is_empty(), "longer first: {longer_first}");
    }
}

// Verifies: G-2
#[test]
fn a_device_reported_under_two_address_lists_in_two_steps_gets_one_job() {
    for longer_first in [true, false] {
        let (first, second): (&[&str], &[&str]) = if longer_first {
            (&["192.0.2.7", "192.0.2.6"], &["192.0.2.6"])
        } else {
            (&["192.0.2.6"], &["192.0.2.7", "192.0.2.6"])
        };
        let mut run = Run::new(
            scope(&["192.0.2.1-192.0.2.9"], &[], 2),
            &["192.0.2.1-192.0.2.2"],
        );
        run.step();
        run.reports("192.0.2.1", first);
        assert_eq!(run.step().len(), 1, "longer first: {longer_first}");
        run.reports("192.0.2.2", second);
        assert!(run.step().is_empty(), "longer first: {longer_first}");
    }
}

// Verifies: G-1
#[test]
fn two_starting_addresses_of_one_reported_device_get_one_job() {
    // The caller dispatches one job at a time, so .4 and .5 are still held back when .1 reports.
    let mut run = Run::new(
        scope(&["192.0.2.1-192.0.2.9"], &[], 2),
        &["192.0.2.1", "192.0.2.4-192.0.2.5"],
    );
    run.step_dispatching(1);
    run.reports("192.0.2.1", &["192.0.2.4", "192.0.2.5"]);
    assert_eq!(run.step(), ["192.0.2.4"]);
    assert!(run.step().is_empty());
}

// Verifies: API-devices-merge-by-identifier-strength G-2 Q-2
#[test]
fn two_neighbours_that_share_only_a_link_local_address_are_two_devices() {
    for excluded_first in [true, false] {
        let mut run = Run::new(
            scope(&["192.0.2.1-192.0.2.9"], &["192.0.2.7"], 2),
            &["192.0.2.1-192.0.2.2"],
        );
        run.step();
        let (first, second) = if excluded_first {
            ("192.0.2.7", "192.0.2.6")
        } else {
            ("192.0.2.6", "192.0.2.7")
        };
        run.reports("192.0.2.1", &[first, "fe80::1"])
            .reports("192.0.2.2", &[second, "fe80::1"]);
        assert_eq!(
            run.step(),
            ["192.0.2.6"],
            "excluded first: {excluded_first}"
        );
        assert_eq!(
            run.reason_for("192.0.2.7"),
            Some(Reason::Excluded),
            "excluded first: {excluded_first}"
        );
    }
}

// Verifies: API-devices-merge-by-identifier-strength G-2 Q-2
#[test]
fn a_neighbour_announcing_an_ipv4_mapped_address_is_queried_at_the_ipv4_address() {
    let mut run = Run::new(scope(&["192.0.2.1-192.0.2.30"], &[], 2), &["192.0.2.1"]);
    run.step();
    run.reports("192.0.2.1", &["::ffff:192.0.2.20"]);
    assert_eq!(run.step(), ["192.0.2.20"]);
    assert_eq!(run.jobs_naming("::ffff:192.0.2.20"), 0);

    // A second neighbour that announces the IPv4 address is the same device.
    let mut run = Run::new(
        scope(&["192.0.2.1-192.0.2.30"], &[], 2),
        &["192.0.2.1-192.0.2.2"],
    );
    run.step();
    run.reports("192.0.2.1", &["::ffff:192.0.2.20"])
        .reports("192.0.2.2", &["192.0.2.20"]);
    assert_eq!(run.step(), ["192.0.2.20"]);
    assert!(run.step().is_empty());
    assert_eq!(run.jobs_naming("192.0.2.20"), 1);

    // An exclusion of the IPv4 address keeps the mapped form out.
    let mut run = Run::new(
        scope(&["192.0.2.1-192.0.2.30"], &["192.0.2.20"], 2),
        &["192.0.2.1"],
    );
    run.step();
    run.reports("192.0.2.1", &["::ffff:192.0.2.20"]);
    assert!(run.step().is_empty());
    assert_eq!(run.reason_for("::ffff:192.0.2.20"), Some(Reason::Excluded));
}

// Verifies: G-2 Q-2
#[test]
fn an_exclusion_in_ipv4_mapped_form_keeps_the_ipv4_address_out() {
    let mut run = Run::new(
        scope(&["192.0.2.1-192.0.2.30"], &["::ffff:192.0.2.20"], 2),
        &["192.0.2.1"],
    );
    run.step();
    run.reports("192.0.2.1", &["::ffff:192.0.2.20"]);
    assert!(run.step().is_empty());
    assert_eq!(run.jobs_naming("192.0.2.20"), 0);
    assert_eq!(run.reason_for("::ffff:192.0.2.20"), Some(Reason::Excluded));
}

// Verifies: G-2 Q-2
#[test]
fn a_starting_range_in_ipv4_mapped_form_is_queried_at_the_ipv4_address() {
    let mut run = Run::new(
        scope(
            &["192.0.2.1-192.0.2.30", "::ffff:192.0.2.1-::ffff:192.0.2.30"],
            &[],
            2,
        ),
        &["::ffff:192.0.2.2"],
    );
    assert_eq!(run.step(), ["192.0.2.2"]);
    run.reports("192.0.2.2", &["::ffff:192.0.2.2"]);
    assert!(run.step().is_empty());
    assert_eq!(run.jobs_naming("192.0.2.2"), 1);
}

// Verifies: API-devices-merge-by-identifier-strength G-2 Q-2
#[test]
fn a_neighbour_announcing_a_zoned_address_is_queried_at_the_address_without_the_zone() {
    let mut run = Run::new(
        scope(&["2001:db8::1-2001:db8::30"], &[], 2),
        &["2001:db8::1"],
    );
    run.step();
    run.reports("2001:db8::1", &["2001:db8::10%eth0"]);
    assert_eq!(run.step(), ["2001:db8::10"]);
}

// Verifies: API-devices-merge-by-identifier-strength G-2
#[test]
fn a_neighbour_announcing_only_a_link_local_address_has_no_address() {
    let mut run = Run::new(scope(&["192.0.2.1-192.0.2.9"], &[], 2), &["192.0.2.1"]);
    run.step();
    run.reports("192.0.2.1", &["fe80::1"]);
    assert!(run.step().is_empty());
    assert_eq!(run.reason_for("fe80::1"), Some(Reason::NoAddress));
}

// Verifies: API-devices-merge-by-identifier-strength G-2
#[test]
fn a_neighbour_announcing_only_a_zoned_link_local_address_has_no_address() {
    let mut run = Run::new(scope(&["192.0.2.1-192.0.2.9"], &[], 2), &["192.0.2.1"]);
    run.step();
    run.reports("192.0.2.1", &["fe80::1%eth0"]);
    assert!(run.step().is_empty());
    assert_eq!(run.reason_for("fe80::1%eth0"), Some(Reason::NoAddress));
}
