# Ticket: The text of a placeholder is written and read in one place

<!-- Filed on 2026-12-26 by the design revision of the spec mapped-addresses, without a spec.
     Survey candidate with evidence: the text of a placeholder, `<kind>:<value>`, is written in
     `crates/mod-topology/src/lib.rs` and read twice in `crates/mod-topology/src/by_hand.rs`.
     The two texts drifted apart once: a hand-set end at `address:::ffff:192.0.2.10` named
     another placeholder than the reports, which review round 1 of the revision of 2026-12-25
     (2) found (must-fix 1) and ticket 03 of mapped-addresses fixed. -->

## What to build

A placeholder keeps one text, `<kind>:<value>`, wherever `mod-topology` names it. Today three
places in the crate handle that text, each by its own code:

- `Built::placeholder` in `crates/mod-topology/src/lib.rs` writes it from the strongest
  identifier of a report, `format!("{}:{}", best.kind, best.value)`.
- `device_of` in `crates/mod-topology/src/by_hand.rs` splits a hand-set placeholder end at its
  first `:`. For the kind `address` it looks the value up as written and then in its canonical
  form.
- `placeholder` in the same file splits the same text again. For the kind `address` it writes
  the value in its canonical form.

The session makes one function of the crate write the text of a placeholder from a kind and
a value, the value of the kind `address` in its canonical form, and both `lib.rs` and
`by_hand.rs` call it. `end` splits a hand-set placeholder end once, and `device_of` and the
placeholder it lists read that one split. Behaviour does not change:

- A placeholder derived from reports keeps its text.
- A hand-set end of the kind `address` keeps its lookup as written, then in canonical form, and
  keeps the placeholder of its canonical form where no device holds it.
- A hand-set end of another kind stays as named.
- A hand-set placeholder end without a `:` names no device and stays as named.

Before the change, the session pins three behaviours. Ticket 03 of mapped-addresses left
the first two unpinned (the *Unsure* of its hand-off, and lesser 2 of its review), and no
test has held the third since the hand-set links were built:

- Two corrections from two ports of a device whose placeholder ends differ only in the form of
  the address, such as `address:::ffff:192.0.2.10` and `address:192.0.2.10`, share the
  placeholder's port. The later one counts, and the earlier one is not listed
  (ARC-hand-set-links-are-corrections §3, with the canonical form of
  ARC-hand-set-links-are-corrections §4 as the maintainer read it on 2026-12-26).
- A hand-set placeholder end `address:not-an-ip` that no device holds stays as written.
- A hand-set placeholder end without a `:`, such as `unnamed`, that no device holds stays as
  written, and its link is listed.

## Acceptance criteria

- [ ] Given two corrections from two ports of one device, one to the placeholder
  `address:::ffff:192.0.2.10` that no device holds and a later one to `address:192.0.2.10`, both
  naming the same port at the placeholder, when the topology derives, then it lists one link set
  by hand, the later one, to the placeholder `address:192.0.2.10`. The test passes before the
  change and after it.
- [ ] Given a correction to the placeholder `address:not-an-ip` that no device holds, when the
  topology derives, then the link ends at the placeholder `address:not-an-ip`. The test passes
  before the change and after it.
- [ ] Given a correction to the placeholder `unnamed`, which holds no `:`, when the topology
  derives, then it lists the link set by hand, and the link ends at the placeholder
  `unnamed`. The test passes before the change and after it.
- [ ] Given the tree after the change, when a search runs for `split_once(':')` and for
  `format!(` in `crates/mod-topology/src/`, then one function writes the text `<kind>:<value>`
  of a placeholder, and `by_hand.rs` splits a hand-set placeholder end in one place.
- [ ] Given the existing tests of `crates/mod-topology/tests/links.rs`, when the change lands,
  then each passes and none of their lines changes
  (`git diff -U0 origin/main...HEAD -- crates/mod-topology/tests` removes no line).
- [ ] `scripts/check-docs.sh` and `scripts/check-all.sh` pass.

## Read first

- Touches: `crates/mod-topology/src/lib.rs`, `crates/mod-topology/src/by_hand.rs`,
  `crates/mod-topology/tests/links.rs`.
- The tests of a placeholder end in `links.rs`, from
  `a_placeholder_end_goes_to_the_device_that_later_holds_its_identifier` to
  `a_placeholder_end_at_a_chassis_id_no_device_holds_stays_as_written`, are the golden path and
  the seam. Each new test cites `ARC-hand-set-links-are-corrections G-8`, as the tests beside it
  do.
- Clause 4 of ARC-hand-set-links-are-corrections and clause 21 of the proposed
  API-devices-merge-by-identifier-strength, which the code cites.
- `docs/CONVENTIONS.md`: "A rule changes everywhere it is stated", for the doc comments of
  `device_of`, `placeholder`, and `end`.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- A test decides criteria 1 to 3, a search criterion 4, the diff criterion 5, and the checks
  criterion 6.
- The scope is two files of `mod-topology` and its test of the links. A wrong result costs one
  revert.
- It touches nothing DEV-agent-harness-of-three keeps with the maintainer. It changes no ADR,
  proposed or accepted, and not the specification (DEV-agent-harness-of-three §1). It touches no
  code that stores, encrypts, decrypts, assigns, or hands out credentials
  (DEV-agent-harness-of-three §11). It counts as one ticket under the cap of three
  (DEV-agent-harness-of-three §9).
- A wrong result shows as a failing test of the links or as a changed line of an existing test,
  which the review reads against this ticket. The revert undoes it. The existing tests of a
  placeholder end and the three pins prove it right.
- Stop: the session writes what it found here and hands off where a pin of criterion 1, 2, or 3
  fails before the change, where an existing assertion would change, where a path of
  `crates/` outside `crates/mod-topology/` would have to change, where an ADR, proposed or
  accepted, its status, or `docs/SPECIFICATION.md` would have to change, or where the checks stay
  red after three attempts.
