# Ticket: The Zyxel gives the lists it gave before the switch

<!-- Cut from docs/plan/proto-snmp-on-the-async-snmp-release/spec.md on 2027-01-01, from decision 9
     of the maintainer's answers of 2027-01-01: the real device by v2c and v3, compared with the
     recordings of G-11, and a v3 user with DES or AES privacy where the device allows one, with
     the maintainer and temporary credentials, and from decision 14 of the maintainer's answers to
     the plan's review: the device's configuration of 2026-12-31. Every value here is a
     documentation value. -->

## What to build

A real device confirms, after the switch, what the tests decide: the Zyxel GS1915-26HPv2 gives
the lists it gave on 2026-12-31, and the stricter decoding of the release refuses nothing it
sends.

- The Zyxel keeps, or gets back, its configuration of 2026-12-31: the second VLAN 20, port 23
  tagged, and the spanning tree (decision 14). `--test recorded` asserts that configuration.
  Where the device holds another configuration after all, only the criteria on failures and
  kinds decide, and the hand-off names the tests of `recorded` that fail for that reason.
- The maintainer hands the dispatcher the device's address and new temporary credentials in the
  conversation: a v2c community, the v3 user of 2026-12-31 (authNoPriv), and, where the device
  allows one, a v3 user with DES or AES privacy. None is written to a file.
- The dispatcher runs `scout serve` on the tree of `main` after ticket 02 against the device, once
  per credential, as ticket 07 of vlans-aggregates-and-spanning-tree did, and records each run
  with `simulator record` into `.scratch/`. The servers and their databases stay outside the
  repository and are thrown away after.
- The comparison is a command: each new recording stands in turn in place of the G-11 recording
  of its version, the v2c one for the v2c run and the v3 one for both v3 runs, and the tests that
  derive the Zyxel's VLANs, bridge ports, aggregates, and spanning tree from it run. The G-11
  recordings are restored after.
- Where all runs match, nothing of them is committed: the recordings stay as they are, and the
  hand-off reports the result. Where a run differs, gives an incomplete list, or gives a failure
  the G-11 run did not, the session records a backlog entry with the difference and does not fix
  it here; a new recording enters only on the maintainer's word, by the rules of ticket 07 of
  G-11.
- After the runs, the maintainer rotates or removes the temporary credentials.

## Acceptance criteria

- [ ] Given each run, when its status is read from the REST API, then it reads completed, and
      the hand-off names the targets done and failed.
- [ ] Given each new recording in place of the G-11 recording of its version, when
      `cargo test -p mod-inventory --test recorded` runs, then it passes; the hand-off names the
      command and its result for each run, and `git status` shows the G-11 recordings restored.
      Given a device whose configuration differs from that of 2026-12-31, the hand-off names the
      tests of `recorded` that fail for that reason, and the criteria on failures and kinds
      decide (decision 14).
- [ ] Given each new recording, when `grep '^# Failure {' <recording>` runs, then it prints
      one line, with `step: "", reason: ""`, as the G-11 recording of its version does; and
      `grep '^# scout/' <recording> | grep -c ' incomplete \['` prints 0.
- [ ] Given each new recording and the G-11 recording of its version, when
      `grep '^# scout/' <file> | awk '{print $3, $4}' | sort -u` runs on both, then the two
      outputs are equal: the same kinds, each complete. The hand-off names each kind whose
      number of observations differs.
- [ ] Given a v3 user with privacy, when the device allows none, then the hand-off says so and the
      criteria above hold for the two other runs.
- [ ] Given a difference under the criteria on failures and kinds, or a test of `recorded` that
      fails for another reason than the device's configuration, when the session hands off, then
      a backlog entry names it by table and run, with no value of the real device in it, and the
      ticket's branch holds that entry and the deletion of this file alone.
- [ ] Given the branch, when `git diff --stat <base>...HEAD` runs, then it lists only the deletion
      of this file and any backlog entry, `nuc gate` passes, and the hand-off asks the maintainer
      to rotate the credentials.

`<base>` is the commit this ticket's branch was cut from.

## Read first

- Touches: `docs/backlog/` (only where a run differs); reads `crates/simulator/recorded/` and
  `crates/mod-inventory/tests/recorded.rs`.
- `docs/SPECIFICATION.md`, *Constraints*, *Provenance*; SEC-secret-scan-as-declared-check.
- The module documentation of `crates/simulator/src/main.rs` and
  `crates/simulator/src/recording.rs`.
- The golden path: ticket 07 of vlans-aggregates-and-spanning-tree, as commit e18f0464 deleted
  it, and its hand-off, commit 55e28681.
- The backlog entry `the-zyxel-s-address-table-gave-no-address-in-the-v3-run-of-ticket-07.md`:
  the hand-off says whether the v3 runs read `ipAddressTable`, without fixing anything.

## Blocked by

- docs/plan/proto-snmp-on-the-async-snmp-release/02-the-reader-builds-on-the-async-snmp-release.md

## Mode

with the human. Only the maintainer reaches the device and hands out its credentials, and a query
of a real device is the maintainer's act (decision 9). Stop: without the device or the
credentials, the session releases its claim and the ticket stays open.
