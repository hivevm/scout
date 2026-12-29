# Ticket: An IPv4-mapped address in a recording reads back as another class

<!-- Filed on 2026-12-29 from the backlog entry
     an-ipv4-mapped-address-in-a-recording-reads-back-as-another-class, by the maintainer's triage
     of that day (a quick win), without a spec. The review of ticket 09 of triage-2026-12-28 found
     it. The line numbers stand here as on ea144e91. Every address here is a documentation
     address or one of the forms the anonymizer makes up. -->

## What to build

`Made::address` (`crates/simulator/src/recording.rs:311-354`) picks the class of a made-up
address by `is_unspecified`, `is_loopback`, `is_link_local`, and `is_unicast_link_local` on the
address as it was read. The readers it serves, `kinds::identifier::names_no_device` and
`left_out_of_own` (`crates/core-model/src/kinds.rs:183`, `:245`), read an address in its canonical
form, `to_canonical()`, so to them an IPv4-mapped address counts as the IPv4 address it embeds.
`grep to_canonical crates/simulator/src/recording.rs` finds nothing. So the anonymizer makes up:

- `::ffff:169.254.0.7`, link-local to the readers, as `2001:db8::n`, which names a device;
- `::ffff:127.0.0.7`, a loopback one to the readers, as `2001:db8::n`, which the own list keeps;
- `::ffff:0.0.0.0`, the unspecified address to the readers, as `2001:db8::n`, which names a
  device.

A recording read back then derives otherwise than the stored observations. That breaks the module
documentation of `recording.rs` (`:21-26`), that an IP address is made up within the class its
readers ask, and that of `crates/app/tests/recording.rs` (`:1-9`), that a recording read back
derives what the stored observations derive.

The session makes the anonymizer read an address as its readers do:

- **The class.** `Made::address` reads an address in its canonical form before it picks the class.
  An IPv4-mapped address that is unspecified stays as it is, as the unspecified addresses stay.
- **The made-up value.** Any other IPv4-mapped address is made up as the IPv4-mapped form of the
  IPv4 address made up for the address it embeds, in the class of that address: so
  `::ffff:169.254.0.7` and `169.254.0.7` of one recording are made up as one address.
- **The check.** `suspicious` (`:885-950`) admits the IPv4-mapped form of a made-up IPv4 address,
  read in its canonical form, and still finds a real one in that form.
- **The documentation.** The module documentation of `recording.rs` names the IPv4-mapped form.

The overview's paragraph of `simulator record` (`docs/ARCHITECTURE.md:460-471`) states the class
rule without the exception, so it holds after the fix and does not change. No committed recording
is remade, since the fix changes only recordings made later, and no real device is needed.

## Acceptance criteria

- [ ] Given a recording that holds `::ffff:169.254.0.7`, when it is anonymized, then the made-up
  address is one that `names_no_device` reads as naming no device, in the range the anonymizer
  makes up link-local IPv4 ones.
- [ ] Given a recording that holds `::ffff:127.0.0.7` in a device's own list, when it is
  anonymized, then `left_out_of_own` leaves the made-up address out.
- [ ] Given a recording that holds `::ffff:0.0.0.0`, when it is anonymized, then it stays, and
  `names_no_device` reads it as naming no device.
- [ ] Given a recording that holds `::ffff:198.51.100.7` and `198.51.100.7`, when it is anonymized,
  then the first is made up as the IPv4-mapped form of the address made up for the second, in
  `192.0.2.0/24`.
- [ ] Given those tests, when they run against `Made::address` of the base, then each of the first
  three fails: the run is seen to fail before the fix.
- [ ] Given each anonymized recording of these tests, when `suspicious` reads it, then it finds
  nothing; given `::ffff:198.51.100.7` not made up, then it finds it.
- [ ] Given the change, when the tests of `crates/simulator/tests/recording.rs` and
  `crates/app/tests/recording.rs` run, then every existing one passes unchanged.
- [ ] Given the change, when `git diff --stat <base>` runs, then it lists
  `crates/simulator/src/recording.rs`, `crates/simulator/tests/recording.rs`, at most
  `crates/app/tests/recording.rs` for a read-back test, and the deletion of this file, and nothing
  else; no committed recording changes.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass.

## Read first

- Touches: `crates/simulator/src/recording.rs`: the module documentation (`:1-51`),
  `Made::address` (`:311-354`), and `suspicious` with its documentation (`:849-950`);
  `crates/simulator/tests/recording.rs`: `of_classes` (`:1066`) and
  `a_recording_makes_up_each_value_within_its_class` (`:1118`), and new cases beside them;
  `crates/app/tests/recording.rs`, `derived_before_and_after` (`:209`, its documentation from
  `:207`), for a read-back test if the session adds one.
- Read only: `crates/core-model/src/kinds.rs`, `names_no_device` (`:177-192`) and
  `left_out_of_own` (`:240-250`); the documentation of `IpAddr::to_canonical` and
  `Ipv6Addr::to_ipv4_mapped` of the Rust standard library; RFC 4291, section 2.5.5.2, for the
  IPv4-mapped form; RFC 5737 and RFC 3849 for the documentation ranges.
- The ADRs that bind the paths, by `nuc sense binding-adrs --sections` with a `--path` for each;
  API-neighbours-end-at-their-endpoint §21 for the classes the readers ask.
- The glossary: *Observation*, *Endpoint*.
- The golden path: ticket 09 of triage-2026-12-28 (70678e09), which made up each value in the
  class its readers ask, and its test `a_recording_makes_up_each_value_within_its_class`.
- The seam: `anonymize` and `suspicious` of `simulator::recording`, through the tests of
  `crates/simulator/tests/recording.rs`, and the readers of `core_model::kinds::identifier`.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- The new tests decide criteria 1 to 4 and 6, and their run against the base criterion 5. The
  existing tests decide criterion 7, `git diff --stat` criterion 8, and the gate criterion 9.
- The scope is the anonymizer and its check. A wrong result costs one revert.
- It touches nothing DEV-agent-harness-of-three keeps with the maintainer: no ADR and no
  `docs/SPECIFICATION.md` (DEV-agent-harness-of-three §1), and no code that stores, encrypts,
  decrypts, assigns, or hands out credentials (DEV-agent-harness-of-three §11). It counts as one
  ticket under the cap of three (DEV-agent-harness-of-three §9).
- A wrong result shows as a made-up address outside the class its readers read, a mapped and a
  plain form of one address made up as two, a `suspicious` that admits a real-looking address, a
  changed committed recording, or a value in a test that is neither a documentation value nor one
  of the made-up forms. The revert undoes it. The new tests, red on the base and green after,
  prove it right.
- Stop: the session writes what it found here and hands off where another embedded form, such as
  an IPv4-compatible or a NAT64 address, would need a class of its own; where a committed
  recording or an existing test would have to change; where the overview's paragraph would have to
  change; where a value would need real data, or `SCOUT_PRIVATE_VALUES` set; or where the checks
  stay red after three attempts.
