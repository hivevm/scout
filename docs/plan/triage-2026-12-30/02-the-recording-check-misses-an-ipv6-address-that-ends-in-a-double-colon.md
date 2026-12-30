# Ticket: The recording check misses an IPv6 address that ends in `::`

<!-- Filed on 2026-12-30 from the backlog entry
     the-recording-check-misses-an-ipv6-address-that-ends-in-a-double-colon, by the maintainer's
     triage of that day (a quick win), without a spec. The review of ticket 05 of
     triage-2026-12-29 found it. The line numbers stand here as on e12adca9. Every value here is a
     documentation value or one of a reserved range that names no device. -->

## What to build

`suspicious` in `crates/simulator/src/recording.rs` (`:895-912`) asks `real_looking`
(`:921-982`) for each token of an anonymized recording whether it looks like a real address. Two
addresses go unreported:

- **An IPv6 address that ends in `::`.** Each word of a token is trimmed of `:`, `.`, and `-` at
  both ends; only a word that starts with `::` keeps that start (`:933-937`). A word such as
  `fe80:1::`, as an address whose last groups are zero is written, is trimmed to `fe80:1`, which
  has fewer than two colons, parses as no address, and has no MAC shape. The check reports
  nothing, where the untrimmed word parses as an IPv6 address that is none of the made-up ones. A
  word with three groups of four digits in a row, such as `fe80:0000:0001::`, is reported, but as
  a MAC.
- **A second address in a token.** A token keeps its spaces, so it may hold several words. The
  loop over its words (`:961-980`) returns at the first word that parses as an IPv4 (`:963`) or an
  IPv6 address (`:978`), with nothing where that one is made up. An address the check reports on
  its own is not read in a later word of the same token, such as the second of
  `192.0.2.1 198.51.100.1`.

The session makes `real_looking` read both: a word that ends in `::` is read as the IPv6 address
it is, and every word of a token is read, so a token reports its first address that is not made
up. What the check finds today, and what it lets pass as made up, stays: the MAC shapes, the
IPv4-mapped forms of ticket 05 of triage-2026-12-29, and the made-up classes of IPv4 and IPv6.

**Order against G-11.** This ticket lands before ticket 06 of
docs/plan/vlans-aggregates-and-spanning-tree/, which asks `suspicious` to report a VLAN name that is
not made up and so edits the same check, in the same file, and the same tests; the maintainer
decided that order on 2026-12-30. Ticket 06 does not name this ticket as its blocker, so the
dispatcher holds the order.

## Acceptance criteria

- [ ] Given a recording whose observation holds an IPv6 address written with a trailing `::` that
  is none of the made-up ones, such as `fe80:1::`, when `suspicious` reads it, then it reports
  that address as an IPv6 address.
- [ ] Given a token that holds a made-up address and, after it, one that is not, such as
  `192.0.2.1 198.51.100.1`, when `suspicious` reads it, then it reports the second address; and
  the same for an IPv6 address after a made-up one.
- [ ] Given the made-up forms of an address that ends in `::`, such as `2001:db8::` and `::`, when
  `suspicious` reads them, then it reports nothing.
- [ ] Given the new tests, when they run against the code as it stands on the base, then those of
  criteria 1 and 2 fail: the run is seen to fail before the fix. Each cites Q-6 as the tests of the
  check do.
- [ ] Given the change, when the existing tests of `crates/simulator/tests/recording.rs` run,
  then they pass unchanged, `the_recording_holds_nothing_that_looks_like_real_data` among them.
- [ ] Given the change, when
  `git diff --stat <base> -- crates/simulator/recorded/ docs/adr/ docs/SPECIFICATION.md` runs,
  then it prints nothing: no recording is remade.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass.

## Read first

- Touches: `crates/simulator/src/recording.rs`, `real_looking` (`:920-982`);
  `crates/simulator/tests/recording.rs`, the tests of the check, such as
  `the_check_finds_a_link_local_or_a_loopback_address_not_made_up` (`:1150`) and
  `the_check_finds_a_mapped_address_not_made_up` (`:1263`).
- The ADRs that bind the paths, by `nuc sense binding-adrs --compact` with a `--path` for each.
- `docs/SPECIFICATION.md`, *Constraints*, *Provenance*, and Q-6; the documentation of
  `suspicious` in `crates/simulator/src/recording.rs`, what it reads (`:858-894`).
- The golden path: ticket 05 of triage-2026-12-29 (#166; 803e0d62 and 2f8b9a9f), which taught
  the same function the IPv4-mapped forms.
- The seam: `suspicious` over observations built in `crates/simulator/tests/recording.rs`, as
  `of_addresses` builds them.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- The new tests decide criteria 1 to 3, and their run against the base criterion 4. The existing
  tests decide criterion 5, `git diff` criterion 6, and the gate criterion 7.
- The scope is one function of the simulator's check and its tests. A wrong result costs one
  revert.
- It touches nothing DEV-agent-harness-of-three keeps with the maintainer: no ADR and no
  `docs/SPECIFICATION.md` (DEV-agent-harness-of-three §1), and no code that stores, encrypts,
  decrypts, assigns, or hands out credentials (DEV-agent-harness-of-three §11). It counts as one
  ticket under the cap of three (DEV-agent-harness-of-three §9).
- A wrong result shows as a new test red after the fix, an existing test that fails, a committed
  recording the check now reports, or a remade recording. The revert undoes it. The new tests, red
  on the base and green after, and the unchanged suite prove it right.
- Stop: the session writes what it found here and hands off where the fix makes the check report
  a committed recording, which would ask to remake it; where it would change the anonymizer
  (`anonymize`) or the made-up classes; where a test needs a value that is neither a documentation
  value nor one of a reserved range that names no device; or where the checks stay red after three
  attempts.
