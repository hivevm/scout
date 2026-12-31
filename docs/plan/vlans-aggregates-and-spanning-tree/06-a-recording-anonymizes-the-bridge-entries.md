# Ticket: A recording makes up every value of the bridge entries that could name the device

<!-- Cut from docs/plan/vlans-aggregates-and-spanning-tree/spec.md on 2026-12-30. The anonymizer of
     the recordings learns the four kinds of G-11 before the real device is recorded again in
     ticket 07. Every value here is a documentation value. -->

## What to build

`simulator record` anonymizes the observations of the four new kinds, so that a recording of a
real device carries documentation values only, as the specification's *Provenance* asks:

- a VLAN's name is made up, by `vlan-1` on, the same name by the same made-up one throughout;
- the MAC address of a designated root and of a partner system is made up as every MAC address
  of the recording is, so a root that is a recorded device's own MAC address keeps naming it;
- the numbers stay as the device answered them: VLAN numbers, bridge ports, interface indexes,
  member lists, native VLANs, states, versions, priorities, costs, and aggregates;
- the anonymizer fails on a kind it does not know, as it does today.

The module documentation of the anonymizer lists what it makes up and what stays, for the new
kinds too.

## Acceptance criteria

- [ ] Given a database of `scout serve` holding observations of the four kinds with a VLAN name,
      a designated root, and a partner system, when `simulator record` writes a recording, then
      the recording holds the made-up name `vlan-1` and made-up MAC addresses, and none of the
      values given. A test of `crates/simulator/tests/recording.rs` cites Q-6 as the tests of the
      anonymizer do, and is seen to fail before the change.
- [ ] Given a designated root whose MAC address is the MAC address of an interface of the same
      recording, when anonymized, then both carry the same made-up MAC address.
- [ ] Given the numbers of each kind, when anonymized, then each stays as given.
- [ ] Given a recording of the four kinds, when `suspicious` reads it, then it reports nothing, and
      it reports a VLAN name that is not made up.
- [ ] Given the existing tests of the anonymizer and of the recordings, when they run, then they
      pass unchanged.
- [ ] Given the change, `git diff --stat <base>...HEAD -- docs/adr/ docs/SPECIFICATION.md
      crates/simulator/recorded/` shows nothing, and `nuc gate` passes.

`<base>` is the commit this ticket's branch was cut from: the head of the branch it starts from,
not `origin/main`.

## Read first

- Touches: `crates/simulator/src/recording.rs`, `crates/simulator/tests/recording.rs`.
- `docs/SPECIFICATION.md`, *Constraints*, *Provenance*.
- The module documentation of `crates/simulator/src/recording.rs`, and its rule for MAC
  addresses.
- `docs/adr/API-bridge-and-resolution-entries.md`, clauses 17 to 20, for the fields.
- The golden path: the anonymizer's handling of the forwarding and resolution entries.
- The seam: the tests of the anonymizer in `crates/simulator/tests/recording.rs`, such as
  `anonymizing_reads_a_mac_by_its_shape`.

## Blocked by

- docs/plan/vlans-aggregates-and-spanning-tree/03-an-aggregate-is-listed-with-its-ports.md
- docs/plan/vlans-aggregates-and-spanning-tree/04-the-spanning-tree-is-listed.md

## Mode

unattended. The conditions of NUC-large-work-is-planned §10, each answered:

- Tests decide criteria 1 to 5, a diff and `nuc gate` the last.
- The scope is the anonymizer of one crate and its tests. A wrong result costs one revert.
- It changes no ADR, not the specification, and no recording, and touches no credential code
  (clauses 1 and 11 of DEV-agent-harness-of-three). One open ticket, worked in sequence on the
  spec's `feat/` branch.
- A wrong result shows as a value given that the recording still holds, in the tests. The review
  reads the diff, and ticket 07 reads every staged recording again before it is committed.
  Criterion 1, seen to fail before the change, proves it right.
- Stop: the session writes what it found into this ticket and hands off where a field of a new
  kind could name a device and the *Provenance* constraint does not say whether it stays, where an
  existing test must change, or where `nuc gate` is still red after three attempts at one cause.

## Where it stands

The stop "where an existing test must change" fired on 2026-12-31, before any change to the
anonymizer. Three tests of `crates/simulator/tests/recording.rs` on `main` use a kind or a step
this ticket makes known as their example of one it does not know. None of them can pass unchanged
once criteria 1 and 4 hold, so criterion 5 contradicts them:

- `anonymizing_refuses_what_it_does_not_know` expects `inventory.vlan/1` to be refused as "a
  kind not anonymized" (lines 266 to 281);
- `anonymizing_refuses_free_text` expects a failure of the step `vlans` to be refused as "a
  failure of a step not known" (lines 332 to 335);
- `a_payload_of_a_kind_not_known_is_shown_as_its_bytes` expects a payload of `inventory.vlan/1`
  to be shown as its bytes (line 661).

Seen run: with `inventory.vlan/1` added to `Known` and the four new steps added to `STEPS`, and
nothing else changed, these three fail and the other 37 tests of the file pass. The change was
taken out again; the branch holds no change to `crates/`.

The question for the maintainer: may this ticket change these three tests, each only by
replacing its example with a kind or a step that no reader sends, such as the kind
`inventory.rack/1` and the step `racks`? Recommended: yes. The tests keep what they assert (a
kind not known is refused and shown as its bytes; a step not known is refused), and their example
does not move again when the anonymizer learns another kind.

What the next session does, once the maintainer answers:

- `Known` and `decoded` learn `inventory.vlan/1`, `inventory.bridge-port/1`,
  `inventory.aggregate-port/1`, and `inventory.spanning-tree/1`.
- `Made` makes a VLAN's name up by `vlan-1` on, in a map of its own; `root_mac` and
  `partner_system` go through `mac_unless_empty`, as a forwarding entry's MAC does; every number
  stays.
- `STEPS` gains `vlans`, `bridge-ports`, `aggregates`, and `spanning-tree`. The backlog entry
  `simulator-record-knows-no-failure-of-the-step-vlans.md` names the first three; the reader also
  sends `spanning-tree` (`crates/adapter-snmp/src/spanning_tree.rs`), which no entry names. The
  entry is deleted in the same branch, as the change takes in everything it names.
- `suspicious` checks a VLAN's name against `vlan-<n>`, and a VLAN's status, a bridge port's
  state, and a spanning tree's version as words of lowercase letters; `root_mac` and
  `partner_system` are read by `real_looking`.
- The module documentation of both lists the new fields.
