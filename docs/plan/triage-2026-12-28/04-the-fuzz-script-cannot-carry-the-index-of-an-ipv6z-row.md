# Ticket: The fuzz script cannot carry the index of an ipv6z row

<!-- Filed on 2026-12-28 from the backlog entry
     the-fuzz-script-cannot-carry-the-index-of-an-ipv6z-row, by the maintainer's triage of that
     day (point 8, a quick win), without a spec. The review of ticket 06 of
     endpoints-from-mac-and-arp-tables found it. The line numbers stand here as on c6b5a26. -->

## What to build

The target `snmp_resolution` never gives the reader a row of `ipNetToPhysicalTable` of the type
`ipv6z(4)`. Such a row's index needs 23 arcs after its column: the interface, the type, the length
20, and twenty octets of address and zone. The script format of
`crates/adapter-snmp/src/fuzzing.rs` gives an identifier as the asked one with up to 15 arcs more,
or as up to 31 arcs of its own, of which the column alone takes 10 (`:17-18`, read by `oid` at
`:217-238`). So no input of the fuzzer reaches the branch of a zoned IPv6 address
(`crates/adapter-snmp/src/resolution.rs:86`), and the one seed,
`crates/adapter-snmp/tests/fuzz/snmp_resolution/seed-entries`, holds no such row. The branch
cannot panic, and the agent test `an_address_of_another_type_is_sent_empty_and_a_zone_is_dropped`
(`crates/adapter-snmp/tests/resolution.rs:413`) covers it; the fuzzer does not.

The session lets an identifier of the script carry the index of an `ipv6z` row and gives the
target a seed that holds one:

- **The identifier.** The asked one takes enough arcs more for an `ipv6z` index, for example up to
  31 arcs more in place of 15. The module documentation says the new bound.
- **The seed.** A new seed of `snmp_resolution` holds a row of the type `ipv6z(4)`, its address of
  the documentation range `2001:db8::/32` and a zone, and a MAC address of the documentation range
  `00:00:5e:00:53:00`–`ff`.
- **The replay.** A test of `crates/adapter-snmp/tests/fuzz_replay.rs` replays the seeds of the
  target and finds the entry of the zoned address, its zone dropped.

A wider bound reads a byte that counts arcs more as before only where the byte, modulo the new
bound, lies below 16. The replay tests of the existing seeds and inputs of every target must pass
as they do today, and criterion 3 decides it.

## Acceptance criteria

- [ ] Given the seeds of `snmp_resolution` with the new seed, when the replay test runs, then one
  entry holds the IPv6 address of the seed's `ipv6z` row without its zone, and its MAC address.
- [ ] Given the new seed and the script format as it stands, with 15 arcs more at most, when the
  replay test runs, then the test of the first criterion fails: it is seen to fail before the
  bound is widened.
- [ ] Given the seeds and the committed inputs of every target, when the tests of
  `crates/adapter-snmp/tests/fuzz_replay.rs` run, then each passes, with no existing input and no
  existing test changed.
- [ ] Given the change, when `git grep -n 'up to 15 arcs more' -- crates/adapter-snmp` runs, then
  it prints nothing, and the module documentation names the new bound.
- [ ] Given the new seed, when the review reads it, then it holds documentation values alone: the
  expected address and MAC address of criterion 1 are of the documentation ranges, and the seed
  holds no other address.
- [ ] Given the change, when `git diff --stat <base>` runs, then it lists
  `crates/adapter-snmp/src/fuzzing.rs`, the new seed, `crates/adapter-snmp/tests/fuzz_replay.rs`,
  and the deletion of this file, and nothing else.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass.

## Read first

- Touches: `crates/adapter-snmp/src/fuzzing.rs`, its module documentation (`:9-25`) and `oid`
  (`:217-238`); a new file under `crates/adapter-snmp/tests/fuzz/snmp_resolution/`;
  `crates/adapter-snmp/tests/fuzz_replay.rs`, `resolution_entries` (`:174`) and
  `the_seeds_of_the_physical_resolution_table_replay_with_both_families_and_an_empty_entry`
  (`:189`).
- Read only: the reading of the index in `crates/adapter-snmp/src/resolution.rs` (`:74-90`); the
  columns of `ipNetToPhysicalTable` in `crates/adapter-snmp/src/mib.rs`; RFC 4293, the index of
  `ipNetToPhysicalTable`; RFC 4001, `InetAddressIPv6z`.
- The ADRs that bind the paths, by `nuc sense binding-adrs --sections` with a `--path` for each.
  OPS-rust-toolchain-gated-by-nuc §10 names the seam, OPS-rust-toolchain-gated-by-nuc §14 the
  replay of the inputs, and API-forwarding-and-resolution-entries the reading of the table.
- The golden path: the seed `seed-entries` and the replay test of the physical resolution table.
- The seam: the replay test of the committed inputs, through `adapter_snmp::fuzzing::observe`.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- The replay test decides criteria 1 and 3. The run against the old bound decides criterion 2.
  `git grep` decides criterion 4, the review criterion 5, the gate criterion 7, and
  `git diff --stat` criterion 6.
- The scope is the script format of the fuzz seam, one seed, and one test file. A wrong result
  costs one revert.
- It touches nothing DEV-agent-harness-of-three keeps with the maintainer: no ADR and no
  `docs/SPECIFICATION.md` (DEV-agent-harness-of-three §1), and no code that stores, encrypts,
  decrypts, assigns, or hands out credentials (DEV-agent-harness-of-three §11). It counts as one
  ticket under the cap of three (DEV-agent-harness-of-three §9).
- A wrong result shows as a red replay, of the new seed or of an existing seed or input, a seed
  with a value outside the documentation ranges, or a line outside the named files. The revert
  undoes it. The replay of the new seed, red before the bound and green after, proves it right.
- Stop: the session writes what it found here and hands off where the wider bound makes a replay
  test of an existing seed or a committed input fail; where the reader itself would have to
  change; where a clause of an ADR would have to change; or where the checks stay red after three
  attempts.
