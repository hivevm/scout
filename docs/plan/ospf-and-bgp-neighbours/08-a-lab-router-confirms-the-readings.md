# Ticket: A lab router of FRRouting confirms the readings, and the Zyxel gives three empty lists

<!-- Cut from docs/plan/ospf-and-bgp-neighbours/spec.md on 2027-01-01. Decision 8 of the
     maintainer's answers of 2027-01-01: a lab router of FRRouting that the maintainer sets up
     outside the Dev Container, plus the Zyxel once; this ticket records it with the maintainer.
     Every value here is a documentation value. -->

## What to build

A real router confirms what the agents of the simulator decide only as the RFCs write it: that
FRRouting serves the three standard tables, how it fills them, and what an idle switch answers.

- **The lab, the maintainer's act.** The maintainer sets up, outside the Dev Container
  (NUC-container-hides-host-daemon), two FRRouting instances on one link, with OSPF, OSPFv3, and
  one eBGP session between them, and net-snmp as the AgentX master of `ospfd`, `ospf6d`, and
  `bgpd`. The AS numbers are documentation numbers of RFC 5398. Where the maintainer adds a peer
  with a four-octet AS number of RFC 5398, the run shows what BGP4-MIB gives for it.
- The maintainer hands the dispatcher the lab router's address and temporary credentials in the
  conversation: a v2c community and a v3 user. None is written to a file.
- The dispatcher runs `scout serve` against the lab router once by v2c and once by v3, and records
  each run with `simulator record` into `.scratch/`. The servers and their databases stay outside
  the repository and are thrown away after.
- **One recording is committed**, the v2c one, beside the Zyxel's, under a name of its own. The v3
  recording stays in `.scratch/` and is compared by kinds and counts alone.
- **The recording carries documentation values only**, as the anonymizer of ticket 06 makes them
  (*Provenance*). The session reads the recording for a value that still looks real, by eye, before
  anything is staged, and reads the staged diff again before the commit.
- Derive tests read the new recording and pin what the lab router gives: its OSPF, OSPFv3, and BGP
  lists, each neighbour's state, the local interface of each OSPF neighbour, and the AS numbers.
- The dispatcher queries the Zyxel once by v2c on the same tree. Its run is not committed. The
  hand-off reports its three empty complete lists and its failures.
- Where the lab router or the Zyxel shows a clause of the ADR wrong, the session records a backlog
  entry with the difference, or, before ticket 07, names it for a revision of the proposed ADR. It
  does not fix the reader here.
- The entry of `simulator` in `docs/ARCHITECTURE.md` names what the new recording holds.
- After the runs, the maintainer rotates or removes the temporary credentials.

**Why it passes 400 lines.** The committed recording is one file that `simulator record` writes
whole, about as long as the Zyxel's of G-11, some 370 lines. With its derive tests and this file's
deletion the ticket comes to about 550 lines. A recording cannot be cut, and the v3 recording is
already left out of the commit for the limit. The session names the diff's size in the doubts of
its hand-off ([NUC-large-work-is-planned §3](../../adr/NUC-large-work-is-planned.md)).

## Acceptance criteria

- [ ] Given each run, when its status is read from the REST API, then it reads completed, and the
      hand-off names the targets done and failed.
- [ ] Given the v2c recording staged, when `git diff --cached` is read before the commit, then no
      address, MAC address, engine ID, name, description, location, contact, or serial number of
      the lab router stands in it or in the commit message, and `nuc gate`'s secret scan passes.
- [ ] Given the new recording, when the inventory derives it, then the lab router's OSPF, OSPFv3,
      and BGP lists are pinned by value in a test of `crates/mod-inventory/tests/` that cites
      `Verifies: API-routing-neighbours G-12`, each state and each AS number among them.
- [ ] Given the v2c and the v3 recording, when `grep '^# scout/' <file> | awk '{print $3, $4}' |
      sort -u` runs on both, then the outputs are equal. The hand-off names each kind whose number
      of observations differs.
- [ ] Given the Zyxel's recording, when `grep -A1 ' routing.neighbor/1 ' <file>` runs, then it
      shows three lists, each `complete`, one per protocol, each payload with its `protocol`
      alone, and `grep '^# Failure {' <file>` shows no failure of a routing step.
- [ ] Given the old recordings and the tests that pin them, when the tests run, then they pass
      unchanged, and `git diff <base>...HEAD` changes none of them.
- [ ] Given the change, `git diff --stat <base>...HEAD -- docs/adr/ docs/SPECIFICATION.md` shows
      nothing, and `nuc gate` passes. The hand-off names the FRRouting version, asks the
      maintainer to rotate the credentials, and names it as waiting.

`<base>` is the commit this ticket's branch was cut from.

## Read first

- Touches: `crates/simulator/recorded/`, `crates/mod-inventory/tests/`, `docs/ARCHITECTURE.md`.
- `docs/SPECIFICATION.md`, *Constraints*, *Provenance*;
  `docs/adr/SEC-secret-scan-as-declared-check.md`.
- `docs/adr/API-routing-neighbours.md`: *Sources* and *Consequences*, for what is unconfirmed.
- The module documentation of `crates/simulator/src/recording.rs`.
- The golden path: ticket 07 of G-11, the recording of the Zyxel's bridge tables, and the tests
  that derive from the recordings, such as `crates/mod-inventory/tests/recorded.rs`.

## Blocked by

- docs/plan/ospf-and-bgp-neighbours/02-the-routing-neighbours-are-listed-with-the-device.md
- docs/plan/ospf-and-bgp-neighbours/03-a-router-s-ospfv3-neighbours-are-sent.md
- docs/plan/ospf-and-bgp-neighbours/04-a-router-s-bgp-peers-are-sent.md
- docs/plan/ospf-and-bgp-neighbours/06-a-recording-anonymizes-the-routing-neighbours.md
- docs/plan/ospf-and-bgp-neighbours/10-an-ospf-neighbour-s-interface-and-state-are-sent.md
- docs/plan/ospf-and-bgp-neighbours/12-a-bgp-peer-s-state-and-identifier-are-not-guessed.md

## Mode

with the human. Only the maintainer sets up the lab router and the Zyxel and hands out their
credentials (decision 8). A recording of a real device enters the repository only with every value
made up that could name it (*Provenance*), and a value missed is compromised once committed. The
maintainer rotates the credentials after. Stop: the session hands off where a recording still holds
a real value after the anonymizer, where FRRouting serves a table under another root than the ADR
reads, where an old test of the recordings has to change, or where `nuc gate` is still red after
three attempts at one cause.
