# Ticket: The recording check misses an IPv6 address whose trailing `::` another sign follows

<!-- Filed on 2026-12-30 from the backlog entry
     the-recording-check-misses-an-ipv6-address-whose-trailing-double-colon-another-sign-follows,
     by the maintainer's mini triage of that evening (a quick win), without a spec. The review of
     ticket 02 of triage-2026-12-30 found it. The line numbers stand here as on 13270a70. Every
     value here is a documentation value or one of a reserved range that names no device. -->

## What to build

`suspicious` in `crates/simulator/src/recording.rs` (`:895-912`) asks `real_looking`
(`:920-999`) for each token of an anonymized recording whether it looks like a real address. A
token keeps hex digits, `:`, `.`, `-`, and spaces (`:901`). Ticket 02 of triage-2026-12-30 taught
`real_looking` to read a word that ends in `::` as the IPv6 address it is, such as `fe80:1::`:
each word is read trimmed of `:`, `.`, and `-` at its end, and, where it ends in `::`, as it stands
too (`:933-948`, read at `:974`).

A word whose `::` one more sign follows, such as `fe80:1::.` or `fe80:1::-`, as at the end of a
sentence, does not end in `::`. It is read trimmed only, as `fe80:1`, which parses as no address
and has no MAC shape. The check reports nothing.

The session makes `real_looking` read such a word as the one that ends in `::` is read: the signs
after a trailing `::` are trimmed, and the word that keeps `::` is read beside the trimmed one. A
`:` after the `::`, as in `fe80:1:::`, stays out: that word ends in `::` and is read as today.
What the check finds today, and what it lets pass as made up, stays: the words that end in `::`,
the leading `::`, the MAC shapes, the IPv4-mapped forms, every address of a token, and the made-up
classes of IPv4 and IPv6.

**Order against G-11.** This ticket lands before ticket 06 of
docs/plan/vlans-aggregates-and-spanning-tree/, which asks `suspicious` to report a VLAN name that is
not made up and so edits the same check, in the same file, and the same tests; the maintainer
decided that order on 2026-12-30. Ticket 06 does not name this ticket as its blocker, so the
dispatcher holds the order.

## Acceptance criteria

- [ ] Given a recording whose observation holds an IPv6 address that is none of the made-up ones,
  written with a trailing `::` that one or more of `.` and `-` follow, such as `fe80:1::.`,
  `fe80:1::-`, and `fe80:1::.-`, when `suspicious` reads it, then it reports that address as the
  IPv6 address `fe80:1::`.
- [ ] Given the made-up forms with such a sign, such as `2001:db8::.`, `fe80::-`, and `::.`, when
  `suspicious` reads them, then it reports what it reports of the same observations without them.
- [ ] Given a word that `::` and one or more of `.` and `-` follow and that is an address or the
  piece of a MAC without them, such as `198.51.100.1::.`, when `suspicious` reads it, then it
  reports it as it reports `198.51.100.1::` today.
- [ ] Given the new tests, when they run against the code as it stands on the base, then those of
  criterion 1 fail: the run is seen to fail before the fix. Each cites Q-6 as the tests of the
  check do.
- [ ] Given the change, when the existing tests of `crates/simulator/tests/recording.rs` run,
  then they pass unchanged, `the_recording_holds_nothing_that_looks_like_real_data` and the tests
  of ticket 02 of triage-2026-12-30 (`:1299-1353`) among them.
- [ ] Given the change, when
  `git diff --stat <base> -- crates/simulator/recorded/ docs/adr/ docs/SPECIFICATION.md` runs,
  then it prints nothing: no recording is remade.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass.

`<base>` is the commit this ticket's branch was cut from.

## Read first

- Touches: `crates/simulator/src/recording.rs`, `real_looking` (`:920-999`), its trim of the words
  (`:933-948`) and its loop over them (`:973-997`); `crates/simulator/tests/recording.rs`, the
  tests of the check, such as `the_check_finds_an_address_that_ends_in_a_double_colon` (`:1303`)
  and `the_check_finds_an_address_that_a_double_colon_follows` (`:1340`).
- The ADRs that bind the paths, by `nuc sense binding-adrs --compact` with a `--path` for each.
- `docs/SPECIFICATION.md`, *Constraints*, *Provenance*, and Q-6; the documentation of
  `suspicious` in `crates/simulator/src/recording.rs`, what it reads (`:858-894`).
- The golden path: ticket 02 of triage-2026-12-30 (a8680f5b and bd04c888), which taught the same
  function the word that ends in `::`.
- The seam: `suspicious` over observations built in `crates/simulator/tests/recording.rs`, as
  `of_addresses` (`:1175`) builds them.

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
