# Ticket: A recording makes up every value of a routing neighbour that could name a device

<!-- Cut from docs/plan/ospf-and-bgp-neighbours/spec.md on 2027-01-01. The anonymizer of the
     recordings learns the new kind before the lab router is recorded in ticket 08. From ticket 01
     on, `simulator record` refuses every database until this ticket, so it is best worked right
     after ticket 02. Every value here is a documentation value. -->

## What to build

`simulator record` anonymizes the observations of `routing.neighbor/1`, so that a recording of a
real router carries documentation values only, as the specification's *Provenance* asks. This
implements API-routing-neighbours, clause 17:

- each `address` and `local_address` is made up as every address of the recording is, so an
  address that is a recorded interface's address keeps naming that interface;
- each `router_id` and `local_router_id` is made up in the same way, the same value by the same
  made-up one throughout;
- each AS number is made up within 64496 to 64511 of RFC 5398, the same number by the same made-up
  one throughout, and 0 stays 0; more AS numbers than 64496 to 64511 hold are refused;
- the protocol, the interface index, and the state stay as the device answered them;
- the anonymizer still fails on a kind it does not know.

The module documentation of the anonymizer lists what it makes up and what stays, for the new kind
too. The size is about 230 lines with this file's deletion.

## Acceptance criteria

- [ ] Given a database of `scout serve` holding routing neighbours with given addresses, router
      IDs, and AS numbers, when `simulator record` writes a recording, then none of the values
      given stands in it, and each AS number lies within RFC 5398. A test of
      `crates/simulator/tests/recording.rs` cites `Verifies: API-routing-neighbours Q-6` and is seen
      to fail before the change (clause 17).
- [ ] Given a `local_address` that is the address of an interface of the same recording, when
      anonymized, then both carry the same made-up address.
- [ ] Given a router ID that is also an address of the recording, when anonymized, then both carry
      the same made-up value.
- [ ] Given the protocol, the interface index, and the state, when anonymized, then each stays as
      given.
- [ ] Given seventeen AS numbers other than 0, when anonymized, then the anonymizer refuses them,
      since 64496 to 64511 hold sixteen, as it refuses more IPv4 addresses than it makes up
      (clause 17).
- [ ] Given a recording with routing neighbours, when the check for real-looking data reads it,
      then it reports nothing, as `the_check_finds_real_looking_data_and_anonymizing_leaves_none`
      decides for the other kinds.
- [ ] Given the change, `git diff --stat <base>...HEAD -- docs/adr/ docs/SPECIFICATION.md
      crates/simulator/recorded/` shows nothing, the existing tests of the anonymizer pass
      unchanged, and `nuc gate` passes.

`<base>` is the commit this ticket's branch was cut from.

## Read first

- Touches: `crates/simulator/src/recording.rs`, `crates/simulator/tests/recording.rs`.
- `docs/SPECIFICATION.md`, *Constraints*, *Provenance*.
- `docs/adr/API-routing-neighbours.md`: clauses 1 and 17.
- The module documentation of `crates/simulator/src/recording.rs`, and its rule for addresses.
- The golden path: the anonymizer's handling of the resolution entries and of G-11's kinds.
- The seam: the tests of the anonymizer in `crates/simulator/tests/recording.rs`.

## Blocked by

- docs/plan/ospf-and-bgp-neighbours/01-a-router-s-ospf-neighbours-are-sent.md

## Mode

unattended. The conditions of NUC-large-work-is-planned §10, each answered:

- Tests decide criteria 1 to 6, a diff and `nuc gate` the last.
- The scope is the anonymizer of one crate and its tests. A wrong result costs one revert.
- It changes no ADR, not the specification, and no recording, and touches no credential code
  (DEV-agent-harness-of-three §1 and §11). One open ticket, worked in sequence.
- A wrong result shows as a value given that the recording still holds, in the tests. The review
  reads the diff, and ticket 08 reads every staged recording again before it is committed.
  Criterion 1, seen to fail before the change, proves it right.
- Stop: the session writes what it found here and hands off where a field could name a device and
  the *Provenance* constraint does not say whether it stays, where an existing test must change,
  or where `nuc gate` is still red after three attempts at one cause.
