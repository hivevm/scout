# Spec: A subject's data ends once it has not answered for the retention

<!-- Planned on 2026-12-28 from Q6 of the triage of 2026-12-28. The maintainer answered its four
     questions the same day, each by its recommendation: absence for a bound ends a subject's
     lists (1), every observation of it ends but a correction by hand (2), the bound is the
     retention of the observations (3), and the specification is bounded in a change the
     maintainer lands (4). After the first review of the plan, the maintainer took all seven of
     its recommendations the same day: the repository knows an answer from the kind and the
     subject alone, a move is excepted from twice the retention, Q-3 takes the reviewer's wording,
     the acceptance of the ADR is a ticket of its own, and a scope no run asks for loses
     everything, as named. Every value here is a documentation value. -->

## Problem

A security team runs Scout in a network of personal devices. A switch is taken out of service,
or its address leaves the ranges, or it stops answering for good. Today Scout keeps everything
it ever learned from that switch, for ever:

- its forwarding list stays in force, so every endpoint it learned stays a device, with its MAC
  address;
- the link to each such endpoint stays, stale, and the endpoint's latest location stays placed,
  so no prune ever deletes it;
- a router that stops answering keeps its resolved addresses listed the same way;
- the switch itself stays a device, with its last components, interfaces, and addresses.

The specification names the MAC addresses, resolved addresses, locations, and moves of endpoints
as personal data, and keeps a current location only while the device is seen. Keeping them for
ever breaks that.

The same mechanism hurts a network device that was renumbered. A stack asked at a new address
keeps the members its old address listed, so the inventory lists a member that is gone. An
address no longer asked keeps its last failure list, so a device that once answered there never
turns silent, and its links never turn stale.

## Solution

Each subject's data lives for a bound after the subject last answered. The bound is the
retention of the observations the operator already sets, 90 days by default.

- Once a subject has not answered for the retention, the next prune deletes every observation of
  it, but a correction by hand, and the scope derives again at once.
- A device of which no observation read into a sighting is stored leaves the inventory. Its
  endpoints go with the lists that named them, and so do their links and resolved addresses.
- The latest location of an endpoint at such a switch is left from that derivation, and goes one
  retention later. Nothing of a subject so outlives twice the retention after its last answer,
  but a move, which is kept its own retention, and a correction by hand. The bound holds while
  runs go on, since the prune runs after a run alone.
- A device that comes back gets the same identifier, where it comes back with the identifier it
  was named by, and a new time first seen.
- A correction by hand that names a device that left waits, and applies when the device is back.
  A merge by hand that names devices does not join a side that left while its merged device
  stayed. A split by hand that names devices does not keep apart a side that left.
- A renumbered stack lists its current members again one retention after its old address last
  answered.
- A scope that no run asks for longer than the retention loses every subject at the next prune
  after a run of another scope. The operator who pauses a scope raises the retention.

## Existing behaviour

- **What changes.** Pruning keeps the lists in force of every subject and kind, however old.
  After this work it keeps them only while the subject's last answer lies within the retention.
  A prune that ends a subject marks its scope, which no prune does today.
- **What stays, and the tests that pin it.**
  - Within the retention, pruning keeps the lists in force: the case of the repository contract
    that pruning keeps the lists in force. It prunes with a retention of zero, so it may need a
    last answer within the retention to keep its meaning. A change to it names its reason.
  - A merge by hand that waits for its other side outlasts pruning: the case of the repository
    contract that pruning keeps such a merge.
  - A complete list replaces only the list of its own subject: the test of `mod-inventory` by
    that name. The keying per subject stays; the renumbered stack recovers by the end of the old
    subject, not by another key.
  - A latest location left is stamped and pruned after the retention, and a move after the move
    retention: the tests that cite ARC-moves-kept-by-the-topology.
  - The tests of stale links: a silent device's links turn stale and stay within the retention.
- **The data.** A new schema version of `adapter-sqlite` holds each subject's last answer. The
  step to it stamps every subject that has a stored observation other than a correction by hand
  with the time of the step, so nothing ends sooner than one retention after the upgrade. The
  memory adapter keeps no prune; its contract cases name why.

## Goals served

- G-17, as the specification change of this plan bounds it: a silent device or an incomplete
  list removes nothing until its subject has not answered for the retention.
- The data protection constraint of the specification, as bounded by the same change.
- G-13: a correction by hand is kept over the end of the subject it names.
- Q-3: the system keeps nothing of a subject absent for longer than the retention, and a failed
  query stays no proof that a device is gone.
- Q-6: the bound follows from the repository's clock, which a test supplies.

## User stories

1. As a security team, I want the endpoints of a switch taken out of service to leave Scout after
   a bound, so that it keeps no personal data of people who no longer use that network.
2. As a security team, I want the resolved addresses of a router that stopped answering to go
   after the same bound, so that no address is tied to a MAC address for ever.
3. As an operator, I want the latest location of an endpoint at a silent switch to be left and
   then pruned, so that no location outlives twice the retention after the switch last answered.
4. As an operator, I want a switch that stays silent for less than the retention to keep its
   endpoints and its stale links, so that a maintenance window removes nothing.
5. As an operator, I want a switch that comes back after the bound to get the identifier it had,
   so that my notes and my corrections still find it.
6. As an operator, I want a merge or a split by hand that names a device that left the inventory
   to wait for it, so that my correction applies again once the device is back.
7. As an operator, I want a renumbered stack to stop listing a member that is gone, so that the
   inventory shows the stack as it is.
8. As an operator, I want an address that is no longer asked to stop keeping its device from
   turning silent, so that the links of a device that is gone turn stale and then go.
9. As an operator, I want to set the bound once, by the retention I already set, so that one
   setting decides how long Scout keeps what it observed.

## Implementation decisions

- The decision is the ADR API-subject-data-ends-after-absence. It carries the
  clauses of the two ADRs it supersedes:
  - API-lists-in-force-by-order, superseded by API-subject-data-ends-after-absence;
  - API-derive-per-wave, superseded by API-subject-data-ends-after-absence.
- The repository keeps the last answer of each subject in each scope: the stamp of the last
  batch that holds an observation of the subject showing an answer. It reads that from the kind
  and the subject alone, and decodes no payload. An observation of another kind than a failure
  shows one, but a correction by hand. A failure shows one where its batch holds an observation
  that shows one under a subject that holds the failure's. It is set from each batch, also where
  the batch stores nothing.
- A subject without a last answer counts from the oldest observation of it the repository holds,
  a correction by hand not counted. A subject that holds corrections by hand alone has no end.
- Each prune ends each subject whose last answer is older than the retention. The end deletes
  its observations, but a correction by hand, and its last answer. It marks each scope in which
  it deleted an observation, and no other, in the prune's transaction.
- `app` derives each scope a prune marked, right after each prune it runs. A derivation that
  fails leaves its scope marked and is logged as a prune that failed is.
- The inventory needs no rule of its own for removal: it builds devices only from sightings. A
  device that comes back takes its identifier as a new device does. A merge or a split by hand
  that names its identifiers applies at once. A merge that names the device applies at the
  latest in the derivation after the one in which a device takes that identifier again. A merge
  that names devices does not join a side that left while its merged device stayed: that side
  comes back told apart by `~2`. A split that names devices does not keep apart a side that
  left: back again, that side joins the device the split kept it from. Both limits are stated
  and in the backlog.
- The topology needs no rule change: a location whose switch's lists ended is left, stamped, and
  pruned by the rules that stand.
- `scout serve` takes no new setting. The bound is `retention_days`.
- The glossary gains *Last answer*. *Stale* says that a stale link lives until its subject ends.
- The architecture overview states the end of a subject in the repository, the prune, and the
  topology, and drops the limit of a silent switch.

## Testing decisions

- The repository contract, which both adapters run, holds the last answer and the end: a batch
  that stores nothing still sets the last answer; a batch that holds the subject's failures alone
  leaves it; a prune past the retention ends the subject and marks the scope; a correction by
  hand older than the retention, alone in its subject, stays and marks nothing; a prune within
  the retention keeps the lists in force. The memory adapter names why it has no
  prune, as today.
- The tests of `adapter-sqlite` hold the step of the schema, with a supplied clock.
- One test in `app`, with a supplied clock, follows the tracer bullet end to end: an endpoint
  learned at a switch, the switch silent, the bound passed, the prune and the derivation after
  it, and then the retention of the latest location. It copies the tests of stale links and of
  locations in `app`.
- The renumbered stack, the silent router, the device that comes back, and the correction that
  waits are tested at the highest seam that shows them: `app` where a prune is needed, the
  derivation of `mod-inventory` from generated observations where it is not.

## Out of scope

- An end of a renumbered subject at once, from another subject's complete address list. It
  stays a backlog entry.
- Retiring a subject or a device by hand.
- Traffic metadata of passive sources.
- Hosts (G-6).
- The retention of corrections by hand, one that names an endpoint's MAC address included.
- How the API shows a subject's last answer, or a correction by hand that waits.
- That the prune runs after a run alone.
- A memory adapter with pruning.

## ADR impact

- **New:** API-subject-data-ends-after-absence, proposed with this plan. It supersedes
  two ADRs:
  - API-lists-in-force-by-order, superseded by API-subject-data-ends-after-absence;
  - API-derive-per-wave, superseded by API-subject-data-ends-after-absence.

  Ticket 01 implements API-subject-data-ends-after-absence. Ticket 03 is its
  acceptance, which the maintainer decides after the tests that first cite it.
- **Bind this work, unchanged:** API-devices-merge-by-identifier-strength (the identifier of a
  device that comes back, and the merge by hand that waits),
  API-endpoints-continued-by-their-device, ARC-moves-kept-by-the-topology,
  ARC-forwarding-links-only-beyond-doubt, ARC-hand-set-links-are-corrections,
  ARC-topology-derives-after-the-inventory, ARC-protobuf-schemas (the repository decodes no
  payload), ARC-ports-and-adapters, ARC-synchronous-core, and the
  `NUC-` ADRs that `nuc sense binding-adrs` lists, NUC-decisions-are-proposed-then-accepted,
  NUC-decisions-cite-tests, and NUC-large-work-is-planned among them.
- **The specification change** of this plan's pull request bounds G-17, Q-3, and the data
  protection constraint. Its commit names every ADR whose basis it moves.
