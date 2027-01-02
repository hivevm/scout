# Spec: The SNMP reader builds on the release of async-snmp, with no patch and no copy

<!-- Planned on 2027-01-01 from the backlog entry
     proto-snmp-builds-on-async-snmp-0-20-and-scout-still-patches-0-18.md, which the maintainer
     asked on 2026-12-31 to take up right after G-11. The maintainer answered the eleven questions
     of the planning round the same day, each by its recommendation; a number in parentheses, such
     as (decision 3), cites that answer. Under decision 3 the planning session read async-snmp at
     its tag v0.20.2 before the tickets were cut; what it found is under *Implementation
     decisions*, and the ADR of ticket 01 carries its sources. The maintainer answered the three
     questions of the plan's review the same day; decisions 12 to 14 cite those answers. On
     2027-01-01 the maintainer asked to recut ticket 02 to the limit of 400 lines of template
     v0.19.0; tickets 06 and 07 came out of it. -->

## Problem

The SNMP reader queries devices through `proto-snmp` of IMEdge. That crate was built on a copy of
async-snmp 0.18.1 that IMEdge kept with three changes, one of them the fix that reads a DES or
3DES answer padded with a whole block. Scout names that copy as a patch of its workspace.

IMEdge has moved on. Its `proto-snmp` now builds on the async-snmp 0.20.2 release from crates.io,
which reads such answers itself, and the copy is gone from IMEdge's tree. Scout still pins the old
commit of IMEdge with the copy. So no fix of IMEdge reaches Scout by a raise of the pin alone,
which was the point of taking the crate, and Scout carries a patched library that nobody else
maintains any more.

This is upkeep of a dependency. It advances no goal of the specification. It keeps three
criteria the reader meets today, and it measures one of them again.

## Solution

Scout builds `proto-snmp` of IMEdge's `main` on the async-snmp release from crates.io. The
workspace names no patch and holds no copy. For the operator nothing changes:

- a DES or 3DES answer padded with a whole block is still read;
- the rate per target still holds, with the engine discovery of SNMPv3 counted in it;
- a run over 50,000 simulated devices still completes within four hours;
- the Zyxel GS1915-26HPv2 still gives the lists it gave on 2026-12-31, by v2c and by v3.

One thing changes that the operator may see. The release refuses an answer that holds an INTEGER
or an Unsigned32 out of its range, which 0.18.1 cut to a wrong value, as IMEdge's ADR records. The
reader then records the list as incomplete, with its reason, instead of a list with a wrong value
in it (decision 4). The text of a failure's reason may also read differently, since it comes
from the library's errors.

## Existing behaviour

- **What changes.**
  - The build: the pin of `proto-snmp` moves to the head of IMEdge's `main` when the switch starts
    (decision 1), and the patch of the workspace goes.
  - The test agents of the reader, and its responder that pads DES and 3DES, move to the
    interface of async-snmp 0.20.2, which the test requirement names exactly, equal to the one
    async-snmp of the lock file (decisions 2, 5, and 12).
  - The notice of third-party code drops its async-snmp entry (decision 6).
  - The architecture test checks the new rules of the build instead of the patch.
  - An answer with a value out of its range ends as an incomplete list, not as a wrong value.
- **What stays, and the tests that pin it.**
  - Every test of the reader, with its agents moved to the new interface and its assertions
    unchanged. Where an assertion has to change, the change names its reason.
  - A DES and a 3DES answer with a whole padding block are read: the reader's padding test,
    rewritten against the new interface (decision 5).
  - The rate per target, with the discovery: the relay test that counts every datagram of a v3
    job. The planning session read the engine cache of 0.20.2 and found the premises of the v3
    pace hold (see *Implementation decisions*), so the pace changes nothing.
  - Only the reader names the SNMP libraries, and its public items name none of their types: the
    check of the architecture test for that clause, unchanged.
  - The reading of the public interface of `proto-snmp`: unchanged between the two commits of
    IMEdge, so the reader's code changes at most in comments.
- **The data.** Nothing stored changes. A reason of a failure written before the switch keeps its
  text.

## Goals served

- No `G-n`. The specification does not ask for this change. It keeps the reader open to IMEdge's
  fixes by a raise of the pin, as the ADR that chose `proto-snmp` wanted.
- Q-3, kept: answers with a whole block of DES or 3DES padding are read, and a value out of range
  gives an incomplete list with its reason, never a wrong value.
- Q-2, kept: the rate per target, with the engine discovery.
- Q-5, measured again against the run of 2026-12-31 (decision 10).
- Q-8, lightly: the release bounds the values it decodes.

## User stories

1. As a security team, I want the reader to build on the library IMEdge maintains, so that a fix
   of IMEdge reaches Scout by a raise of the pin alone.
2. As a security team, I want a device that pads DES or 3DES with a whole block still to be read,
   so that no such device turns into a false failure.
3. As a security team, I want an answer with a value out of its range to give an incomplete list
   with its reason, so that Scout never shows a value the device did not send.
4. As an operator, I want the rate per target to hold after the switch, the discovery of an
   SNMPv3 engine included, so that no device sees more requests than I configured.
5. As an operator, I want a run over 50,000 devices still to finish within four hours, so that
   the switch costs no scale.
6. As the maintainer, I want the Zyxel queried after the switch to give the lists it gave before,
   so that a real device confirms what the tests decide.
7. As the maintainer, I want the specification to stop saying that the SNMP part depends on a
   locally changed library, so that it states the project as it is.

## Implementation decisions

- **The rules of the build** are the superseding ADR `API-proto-snmp-on-the-release`,
  which ticket 01 proposed (#206). Its clauses, as the maintainer answered:
  - only the reader names the SNMP libraries, as before;
  - `proto-snmp` by git from IMEdge, pinned by rev to a commit of IMEdge's `main` that holds the
    merge of IMEdge's pull request #77 (decision 1);
  - no patch of async-snmp, and the lock file holds exactly one async-snmp, from crates.io, at the
    version the test requirement names (decision 2);
  - the test requirement is an exact requirement, equal to the one async-snmp that the lock file
    holds, from crates.io; the clause names this rule, not a number, and the ADR names 0.20.2 as
    the state of today (decisions 2 and 12);
  - the git source of IMEdge stays allowed, with a new reason;
  - the notice names `proto-snmp`, with IMEdge's copyright notice and the MIT permission notice,
    and no async-snmp (decision 6);
  - a raise moves the rev, the test requirement, and the notice in one commit, with no new ADR
    (decision 12);
  - a build of `proto-snmp` on a changed or copied async-snmp, or a move away from `proto-snmp`,
    needs a superseding ADR.
- **What the planning session read in async-snmp 0.20.2** (decision 3), at the tag's commit:
  - The engine cache keeps a learned engine 300 seconds after it was last refreshed. An accepted,
    timely, authenticated response refreshes it, whichever client of the shared cache sent the
    request. A lookup does not refresh it, and an expired entry is removed on lookup. An
    authenticated response restores an entry that expired or was evicted. So "reuse no longer
    extends it" in IMEdge's note means the lookup, which 0.18.1 did not extend either.
  - An accepted, authenticated Report refreshes the entry as a response does, and so does a
    discovery that stores it. The reader notes an engine only at an answer, so it counts on
    less than the library gives.
  - A client that already holds its engine keeps it past the 300 seconds. It reads the cache only
    when it holds no engine.
  - At its capacity the cache evicts the entry least recently refreshed. `proto-snmp` still sets
    the capacity to 100,000.
  - So the 240 seconds of the v3 pace, counted from the last authenticated answer, stay below the
    library's 300, and the bound of 50,000 engines stays below its 100,000. The pace and its
    bounds stay as they are, and no ticket of their own is cut.
  - The default decoding accepts the whole padding block after DES and 3DES. A configuration
    with its switch off, the strict one among them, refuses it, and `proto-snmp` sets none.
  - An INTEGER or Unsigned32 out of its range fails the decoding under the default and the strict
    configuration alike.
  - A GetBulk answer is checked for nothing but its decoding: its bindings come back in the order
    received, with no check of their number, order, or values. So the reader's own checks of a
    column stay what decides an incomplete list.
  - Not read: whether an answer that fails to decode ends as a request error or is dropped and
    ends as a timeout. Either ends as an incomplete list with a reason; ticket 06's test pins
    which.
- **The new transitive dependency** `nix`, under MIT, enters through `proto-snmp`'s trap receiver,
  which the reader does not use. The license and source checks decide it.
- **The fuzzing ADR stays untouched** (decision 8): the seventh item of the list "The choices this
  ADR carries over" in its *Context*, "What the targets reach", names IMEdge's copy and becomes
  stale; the new ADR and the architecture overview name it, and a backlog entry takes it to the
  next design revision.
- **The architecture overview** names the release instead of the copy, in the entry of the reader
  and in that of the fuzz targets.
- **The specification's assumption** on the SNMP part is reworded as a drafted change that the
  maintainer lands (decision 7).
- **Integration:** the tickets land one after another on `main` (decision 11).

## Testing decisions

- The seam is the reader at its scan dispatch port, as every test of the reader uses it, with its
  agents of async-snmp in the test process.
- The padding test keeps its responder of its own and moves to the new interface, after the
  padding test of IMEdge at the pinned commit. It also shows that its answer is one the strict
  decoding refuses, so that it cannot pass on an answer that needs no leniency.
- A new test copies that responder: it answers a Get and a GetBulk with an INTEGER out of its
  range, and the reader records the list as incomplete, with a failure that names a reason.
- The relay test of the v3 pace runs unchanged against the new library.
- The architecture test keeps its form: each rule of the build has a check on the real manifests
  and a test that feeds the check a violation. The check of the test requirement asks for an
  exact requirement equal to the lock file, not for a number (decision 12).
- The load test of Q-5 and the recordings of the Zyxel are the checks beyond the suite; their
  tickets are with the maintainer. The Zyxel keeps, or gets back, its configuration of 2026-12-31
  for ticket 03 (decision 14).

## Out of scope

- The pacing as a feature of `proto-snmp`, which IMEdge names as a candidate.
- The move of IMEdge's protocol crates to hivevm/netproto.
- Telling a refused v3 credential apart from a timeout.
- Traps and informs, the sweep, and walks.
- A lenient decoding of values out of range, by IMEdge or upstream.
- Fuzzing the BER decoding of async-snmp here.
- The Zyxel's address table in the v3 run, which its backlog entry holds; ticket 03 may shed
  light on it but does not fix it.
- The supersession of the fuzzing ADR (decision 8).

## ADR impact

- **New:** `API-proto-snmp-on-the-release`, proposed by ticket 01 (#206) and superseding
  API-snmp-through-proto-snmp (superseded by API-proto-snmp-on-the-release), whose clause 8 asks
  for it. Ticket 02, the switch, and tickets 06 and
  07, the tests of the decoding and of the lock file it leaves, implement it while it is proposed.
  Ticket 05 is its acceptance, after tickets 03, 04, 06, and 07 and with the specification change of
  decision 7, which only the maintainer decides (decision 13). From the merge of ticket 02 until
  then, `main` departs from clauses 3 and 4 of the accepted
  API-snmp-through-proto-snmp (superseded by API-proto-snmp-on-the-release), which ask
  for the patch and for `=0.18.1`; the maintainer took that with the order (decision 13). A finding
  of the device or the load test is a revision of the ADR while it is proposed, and a further ADR
  once it is accepted (decision 13).
- **Bind this work, unchanged:** ARC-ports-and-adapters, ARC-synchronous-core,
  ARC-collector-between-core-and-protocols, OPS-rust-toolchain-gated-by-nuc (the commands of the
  build, and the license and source checks), SEC-credentials-sealed-in-sqlite (the whole client
  discarded on a credential change, unchanged), SEC-secret-scan-as-declared-check (the
  recordings of ticket 03), DEV-agent-harness-of-three, and the `NUC-` ADRs that
  `nuc sense binding-adrs` lists, NUC-decisions-are-proposed-then-accepted,
  NUC-documents-are-fixed, NUC-decisions-cite-tests, and NUC-large-work-is-planned among them.
- **The specification change** of ticket 05 names
  API-snmp-through-proto-snmp (superseded by API-proto-snmp-on-the-release), whose basis it
  moves, and lands with the acceptance that supersedes it.
