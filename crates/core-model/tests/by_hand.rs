//! The kinds of a correction by hand: one list beside the kinds, and the predicate that reads it.

use std::collections::BTreeSet;

use core_model::kinds::{self, BY_HAND};
use core_model::{Identifier, Kind, Observation};

/// Every kind constant `kinds.rs` defines, as its name and version, read from its source so that a
/// kind added there is read without a change here. It reads each `(&str, u32)` constant, whatever
/// its line breaks.
fn every_kind() -> BTreeSet<(String, u32)> {
    let source: String = include_str!("../src/kinds.rs")
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    source
        .split(":(&str,u32)=(")
        .skip(1)
        .map(|rest| {
            let (value, _) = rest.split_once(')').expect("a kind ends with `)`");
            let (name, version) = value
                .split_once(',')
                .expect("a kind is a name and a version");
            let name = name.trim_matches('"').to_owned();
            (name, version.parse().expect("a version is a number"))
        })
        .collect()
}

fn owned(kinds: &[(&str, u32)]) -> BTreeSet<(String, u32)> {
    kinds.iter().map(|&(n, v)| (n.to_owned(), v)).collect()
}

fn of(kind: Option<(&str, u32)>) -> Observation {
    Observation {
        scope: "lab".into(),
        subject: vec![Identifier::of("address", "192.0.2.10")],
        kind: kind.map(|(name, version)| Kind::of(name, version)),
        ..Observation::default()
    }
}

// Verifies: API-subject-data-ends-after-absence ARC-hand-set-links-are-corrections
#[test]
fn every_kind_named_a_correction_is_a_correction_by_hand_and_no_other_is() {
    let every = every_kind();
    assert!(
        owned(&[kinds::REACHABLE, kinds::FAILURE]).is_subset(&every),
        "the reading of kinds.rs finds its kinds: {every:?}"
    );
    let named_a_correction: BTreeSet<_> = every
        .iter()
        .filter(|(name, _)| name.ends_with(".correction"))
        .cloned()
        .collect();
    assert_eq!(owned(&BY_HAND), named_a_correction);
}

// Verifies: API-subject-data-ends-after-absence ARC-hand-set-links-are-corrections
#[test]
fn an_observation_is_by_hand_by_its_kind_and_version_alone() {
    assert!(of(Some(kinds::CORRECTION)).is_by_hand());
    assert!(of(Some(kinds::LINK_CORRECTION)).is_by_hand());
    for (name, version) in every_kind().difference(&owned(&BY_HAND)) {
        assert!(!of(Some((name, *version))).is_by_hand(), "{name}/{version}");
    }
    assert!(!of(Some((kinds::CORRECTION.0, 2))).is_by_hand());
    assert!(!of(Some((kinds::LINK_CORRECTION.0, 2))).is_by_hand());
    assert!(!of(None).is_by_hand());
}
