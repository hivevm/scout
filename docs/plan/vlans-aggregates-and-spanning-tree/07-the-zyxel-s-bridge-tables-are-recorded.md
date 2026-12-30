# Ticket: The Zyxel's VLANs, trunks, aggregate, and spanning tree are recorded

<!-- Cut from docs/plan/vlans-aggregates-and-spanning-tree/spec.md on 2026-12-30. Point 9 of the
     maintainer's answers of 2026-12-30: after ticket 04 the dispatcher records the real device
     again by v2c and v3, as on 2026-12-29, the new recordings beside the old ones, and the
     maintainer rotates the credentials after. Every value here is a documentation value. -->

## What to build

New recordings of the Zyxel GS1915-26HPv2 carry its VLANs, its bridge ports, its aggregate, and
its spanning tree, and the inventory is tested against them: the data of G-11 from a real device.

- The maintainer configures the device as for the walk of the spec: a second VLAN, one tagged
  port, one aggregate of two ports, and the spanning tree, RSTP or STP. The maintainer hands the
  dispatcher the device's address and temporary credentials in the conversation. None is written
  to a file.
- The dispatcher runs `scout serve` against the device by SNMPv2c and by SNMPv3, as on
  2026-12-29, and records each run with `simulator record`. The servers and their databases stay
  outside the repository and are thrown away after.
- **The recordings carry documentation values only, as the anonymizer of ticket 06 makes them.**
  Every value that could name the device, its network, or its site is made up, by the
  specification's *Provenance*: addresses, MAC addresses, engine IDs, names, VLAN names,
  descriptions, and serial numbers. The session reads each recording for a value that still looks
  real, by eye, before anything is staged, and reads the staged diff again before the commit.
- The new recordings stand beside the old ones, under names of their own. The old recordings and
  the four test files that pin them stay as they are.
- Derive tests read the new recordings and pin what the Zyxel gives: its VLANs and their
  statuses, the tagged port as a trunk with its native VLAN, the aggregate of two ports, and the
  spanning tree with its version and the states of its ports.
- Where the Zyxel's answers show a rule of tickets 01 to 04 wrong, the session records a backlog
  entry and does not fix it here.
- The entry of `simulator` in `docs/ARCHITECTURE.md` names what the new recordings hold.
- After the recording, the maintainer rotates the credentials.

## Acceptance criteria

- [ ] Given the two new recordings, when `git diff --cached` is read before the commit, then no
      address, MAC address, engine ID, name, VLAN name, description, or serial number of the real
      device stands in them or in the commit message, and `nuc gate`'s secret scan passes.
- [ ] Given each new recording, when the inventory derives it, then the device's VLANs, its
      trunk with its native VLAN, its aggregate of two ports, and its spanning tree are pinned
      by value in a test of `crates/mod-inventory/tests/` that cites G-11. Where the device
      answers a table with no row, the test pins the empty list.
- [ ] Given the old recordings and the four test files that pin them, when the tests run, then
      they pass unchanged, and `git diff <base>...HEAD` changes none of them.
- [ ] Given the change, `git diff --stat <base>...HEAD -- docs/adr/ docs/SPECIFICATION.md` shows
      nothing, and `nuc gate` passes.
- [ ] Given the recording done, when the session hands off, then the hand-off asks the
      maintainer to rotate the credentials, and names it as waiting.

`<base>` is the commit this ticket's branch was cut from: the head of the branch it starts from,
not `origin/main`.

## Read first

- Touches: `crates/simulator/recorded/`, `crates/mod-inventory/tests/`, `docs/ARCHITECTURE.md`.
- `docs/SPECIFICATION.md`, *Constraints*, *Provenance*;
  `docs/adr/SEC-secret-scan-as-declared-check.md`.
- The module documentation of `crates/simulator/src/recording.rs`.
- The golden path: the recording of 2026-12-29 and the tests that derive from the recordings,
  such as the `RECORDINGS` of `crates/mod-inventory/tests/endpoints.rs`.
- The dispatcher's report of the walk, by table names, for what the device was seen to answer.

## Blocked by

- docs/plan/vlans-aggregates-and-spanning-tree/06-a-recording-anonymizes-the-bridge-entries.md

## Mode

with the human. Only the maintainer configures the Zyxel and hands out its credentials, so the
dispatcher records only with the device and the temporary credentials the maintainer gives it
(point 9). A recording of a real device enters the repository only with every value made up that
could name it (*Provenance*), and a value missed is compromised once committed. The dispatcher
reads the staged diff in the maintainer's place, as point 16 of 2026-12-29 let it for the last
recording. The maintainer rotates the credentials after. Stop: the session hands off where a
recording still holds a real value after the anonymizer, where an old test of the recordings has
to change, where the device answers a table the walk did not see it answer, or where `nuc gate` is
still red after three attempts at one cause.
