//! The lists in force: which observations of a key count, by the order stored.

use core_model::lists::in_force;
use core_model::{Identifier, Kind, Observation, Source};

/// An entry `id` of a list of the subject at `address`, sent in `run`, observed at `at_ms`.
fn entry(id: &str, address: &str, run: &str, complete: bool, at_ms: i64) -> Observation {
    Observation {
        id: id.into(),
        source: Some(Source {
            run: run.into(),
            ..Source::default()
        }),
        observed_at_ms: at_ms,
        scope: "lab".into(),
        subject: vec![Identifier::of("address", address)],
        kind: Some(Kind::of("inventory.component", 1)),
        complete,
        payload: id.as_bytes().to_vec(),
    }
}

fn complete(id: &str, run: &str) -> Observation {
    entry(id, "192.0.2.10", run, true, 0)
}

fn incomplete(id: &str, run: &str) -> Observation {
    entry(id, "192.0.2.10", run, false, 0)
}

/// The identifiers of the observations in force, each keyed by its subject.
fn in_force_ids(stored: Vec<Observation>) -> Vec<String> {
    in_force(stored, |o| (o.subject.clone(), o))
        .into_iter()
        .map(|o| o.id)
        .collect()
}

// Verifies: API-subject-data-ends-after-absence
#[test]
fn a_complete_list_replaces_the_earlier_lists_of_its_key_and_an_incomplete_one_only_adds() {
    let stored = vec![
        complete("a1", "r1"),
        complete("a2", "r1"),
        incomplete("b1", "r2"),
        complete("c1", "r3"),
        incomplete("d1", "r4"),
        incomplete("e1", "r5"),
    ];
    assert_eq!(in_force_ids(stored), ["c1", "d1", "e1"]);
}

// Verifies: API-subject-data-ends-after-absence
#[test]
fn a_key_without_a_complete_list_keeps_each_of_its_incomplete_lists() {
    let stored = vec![incomplete("a1", "r1"), incomplete("b1", "r2")];
    assert_eq!(in_force_ids(stored), ["a1", "b1"]);
}

// Verifies: API-subject-data-ends-after-absence
#[test]
fn a_list_replaces_only_the_lists_of_its_own_key() {
    let elsewhere = |id: &str, run: &str| entry(id, "192.0.2.11", run, true, 0);
    let stored = vec![
        complete("a1", "r1"),
        elsewhere("x1", "r1"),
        complete("b1", "r2"),
    ];
    assert_eq!(in_force_ids(stored), ["x1", "b1"]);
}

// Verifies: API-subject-data-ends-after-absence
#[test]
fn two_runs_of_one_key_interleaved_take_their_places_by_their_first_observations() {
    let stored = vec![
        complete("a1", "r1"),
        complete("b1", "r2"),
        complete("a2", "r1"),
        complete("b2", "r2"),
    ];
    assert_eq!(in_force_ids(stored), ["b1", "b2"]);
}

// Verifies: API-subject-data-ends-after-absence
#[test]
fn a_list_with_one_incomplete_observation_only_adds() {
    let stored = vec![
        complete("a1", "r1"),
        incomplete("b1", "r2"),
        complete("b2", "r2"),
    ];
    assert_eq!(in_force_ids(stored), ["a1", "b1", "b2"]);
}

// Verifies: API-subject-data-ends-after-absence
#[test]
fn a_list_stored_later_wins_over_one_observed_later() {
    let stored = vec![
        entry("late", "192.0.2.10", "r2", true, 2_000),
        entry("early", "192.0.2.10", "r1", true, 1_000),
    ];
    assert_eq!(in_force_ids(stored), ["early"]);
}

// Verifies: API-subject-data-ends-after-absence
#[test]
fn the_run_and_the_kind_are_read_from_the_observation() {
    let observation = complete("a1", "r1");
    assert_eq!(observation.run(), "r1");
    assert!(observation.is(("inventory.component", 1)));
    assert!(!observation.is(("inventory.component", 2)));
    assert!(!observation.is(("inventory.interface", 1)));
    let bare = Observation::default();
    assert_eq!(bare.run(), "");
    assert!(!bare.is(("", 0)));
}
