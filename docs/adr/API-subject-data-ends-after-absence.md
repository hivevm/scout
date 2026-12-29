# API-subject-data-ends-after-absence: A subject's observations end once its last answer is older than the retention, and until then the order stored ranks its lists and the core derives each marked scope once per wave

- **Status:** 🟢 accepted
- **Date:** 2026-12-28
- **Deciders:** Markus Brigl (maintainer)
- **Applies to:** `schema/scout/collect/failure/v1/`, `crates/collector/`, `crates/adapter-snmp/`, the scan dispatch port, the Repository port, the observation intake, `Core`, the derive input, the Deriver, and the steps of a run of `crates/core-app/` and its contract tests, `crates/core-model/`, `crates/mod-*/`, `crates/mod-inventory/`, `crates/mod-topology/`, `crates/adapter-memory/`, `crates/adapter-sqlite/`, the wiring of the repository, the prune, the derivation after it, and the start of `scout serve` in `crates/app/`, the tests of stale links and of the end of a subject in `crates/app/tests/`, every crate that adds rusqlite
- **Supersedes:** [API-lists-in-force-by-order](API-lists-in-force-by-order.md), [API-derive-per-wave](API-derive-per-wave.md)

## Context

Nothing ends a subject's lists. A list is replaced only by a later complete list of the same key
(clause 8 of API-lists-in-force-by-order). Pruning must not change the lists in force (its
clause 11), and it keeps the latest stored state of every subject and kind, however old (clause 8
of API-derive-per-wave). A subject that stops answering so keeps its last lists for ever. So does
a subject that is no longer asked, because its address left the ranges or its device was
renumbered. Everything derived from those lists lives as long. Three backlog entries name the
cases:

- `docs/backlog/a-latest-location-at-a-switch-that-stays-silent-is-never-pruned.md`: a silent
  switch keeps its forwarding list in force. The link to an endpoint stays stale
  ([ARC-forwarding-links-only-beyond-doubt §1](ARC-forwarding-links-only-beyond-doubt.md)), and
  the endpoint's latest location stays placed
  ([ARC-moves-kept-by-the-topology §2](ARC-moves-kept-by-the-topology.md)), so no prune ever
  deletes it. A silent router keeps its resolved addresses listed the same way
  ([API-endpoints-continued-by-their-device §9](API-endpoints-continued-by-their-device.md)).
- `docs/backlog/a-subject-no-longer-asked-keeps-its-lists.md`: a renumbered stack lists a member
  that is gone, against G-17. An address no longer asked keeps its last failure list, so a device
  that once answered there never turns silent.
- `docs/backlog/an-endpoint-no-longer-seen-is-never-removed.md`: an endpoint stays a device for
  ever.

**The third entry is wrong in its general form.** So are the Negatives of
[API-endpoints-continued-by-their-device](API-endpoints-continued-by-their-device.md) and of
[API-endpoints-by-learned-mac](API-endpoints-by-learned-mac.md) that say so. An endpoint's
sighting is read only from the forwarding and resolution lists in force (`endpoints` and
`in_force_of` in `crates/mod-inventory/src/sighting.rs`). The inventory builds devices only from
sightings, and every derivation replaces the results. A probe in a throwaway copy of the tree
derived a switch that listed MAC address 01, then a complete list of the same switch that named
02 alone: the endpoint of 01 was gone. An endpoint so leaves the inventory once no list in force
names its MAC address. It lives for ever only behind a list that never ends, which is the case of
the other two entries. A queried device differs: its sightings come from every stored observation
of its subjects, so a switch never seen again stays a device for ever.

**The specification conflicted with itself.** G-17 and Q-3 had no time bound. Read literally, a
switch that never answers again keeps its lists, its endpoints, their resolved addresses, and
their latest locations for ever. That broke the data protection constraint for the personal data
it names. The maintainer decided on 2026-12-28, answering the four questions of Q6 of the triage
of 2026-12-28 (the recommendation each time):

1. **Absence for a bound ends a subject's lists.** The repository records the stamp of each
   subject's last answer. Each prune ends every subject whose last answer is older than the
   bound. No domain module reads a clock. The evidence rule, which ends a renumbered subject at
   once from another subject's complete address list, stays a backlog entry.
2. **Every observation of the subject ends**, but a correction by hand (G-13). A queried device
   with no other subject leaves the inventory at the next derivation. Back again, it gets the
   same identifier and a new time first seen. A correction by hand that names a removed device
   waits, as a merge by hand waiting for its other side does.
3. **The bound is the retention of the observations**, one setting. Nothing of a subject outlives
   twice the retention after its last answer, but a move, which is kept its own retention. Point
   24 of the maintainer's answers of 2026-12-27 counts a location's retention "from when the
   device left it or was last seen there". It reads "from when the topology saw it leave".
   The rules of [ARC-moves-kept-by-the-topology](ARC-moves-kept-by-the-topology.md) stay.
4. **The specification bounds G-17**, gains the bound in the data protection constraint, and Q-3
   gains that the system keeps nothing of a subject absent for longer than the retention. The
   plan's pull request carries that change, and the maintainer lands it.

After the first review of this proposal, the maintainer decided on 2026-12-28 that the repository
knows an answer from the kind and the subject of an observation alone, and reads no payload; that
a move is excepted from the bound of twice the retention; and that a scope no run asks for longer
than the retention loses everything, as the Consequences name.

The datum the bound needs is new. Since ticket 17 of snmp-discovery each query sends a failure
list that says whether the target answered (clauses 22 to 25 below). The repository stores no
unchanged answer (clause 31), so no stored datum says when a subject last answered. A domain
module must not read a clock (clause 13). Measuring from the newest `observed_at_ms` of the scope
was rejected in ARC-moves-kept-by-the-topology, because a quiet scope never ages. So the bound
belongs to the repository and its prune, as the stamp of a latest location already does.

**Why this ADR supersedes both ADRs whole.** A supersession replaces a whole ADR
([NUC-adrs-are-named-by-category §4](NUC-adrs-are-named-by-category.md)), and a superseded ADR
binds nothing. The record has no supersession of one clause. The `Extends:` and `Narrows:` fields
take `NUC-` clauses alone ([NUC-base-is-fixed §1](NUC-base-is-fixed.md)). Clause 8 of
API-derive-per-wave is already narrowed once, by the text of clause 6 of
ARC-moves-kept-by-the-topology. The backlog entry on that exemption,
`docs/backlog/moves-and-latest-locations-are-exempt-from-api-derive-per-wave-by-another-adr.md`,
names the cost: a reader of API-derive-per-wave does not see it. A third exemption in the text of
another ADR would deepen that. The maintainer chose to supersede (answer 1). Clause 11 of
API-lists-in-force-by-order and clause 8 of API-derive-per-wave state one thing from two sides:
what a prune may delete of what is in force. Their decisions have grown into one.

So this ADR carries both, with every clause but two word for word:

- Clauses 1 to 21 are the clauses 1 to 21 of
  [API-derive-per-wave](API-derive-per-wave.md), under the same numbers. Clause 8 is rewritten.
- Clauses 22 to 32 are the clauses 1 to 11 of
  [API-lists-in-force-by-order](API-lists-in-force-by-order.md), each under its old number plus
  21. Their references to each other move by 21 with them. The first bullet of clause 32 gains
  the end of a subject.
- Clauses 33 to 39 are new.

Where each old clause went, for the move of its citations at the acceptance:
API-derive-per-wave §n becomes §n, and API-lists-in-force-by-order §n becomes §(n + 21).

The ADRs that stay, read against this one:

- [API-devices-merge-by-identifier-strength](API-devices-merge-by-identifier-strength.md):
  clause 14 keeps a device's identifier after the observations it was founded on are pruned. It
  speaks of a device the inventory still holds, from other observations. A device of which no
  stored observation is read into a sighting was not covered. Clause 37 states its removal and
  return beside that ADR, which no rule of it contradicts.
- [API-endpoints-continued-by-their-device](API-endpoints-continued-by-their-device.md): no rule
  changes. Clause 9 lists a resolved address only while an entry in force resolves it, and the
  entries of a silent router now end.
- [ARC-moves-kept-by-the-topology](ARC-moves-kept-by-the-topology.md): no rule changes. Once a
  switch's lists end, clause 2 marks the location left, and the stamp and the prune take it from
  there. Its Negative on a silent switch becomes obsolete. Its clause 6 narrows clauses 8, 12, and
  15 of API-derive-per-wave. It reads against clauses 8, 12, and 15 of this ADR, which carry them
  under the same numbers. A move is kept its own retention, which may be longer than twice the
  retention of the observations.
- [ARC-forwarding-links-only-beyond-doubt](ARC-forwarding-links-only-beyond-doubt.md): no rule
  changes. A stale link lives until its device's subjects end, and then it goes.
- [ARC-hand-set-links-are-corrections](ARC-hand-set-links-are-corrections.md): no rule changes. A
  link set by hand is a correction by hand and does not end.
- [ARC-protobuf-schemas](ARC-protobuf-schemas.md): no rule changes. The repository reads whether
  an observation shows an answer from its kind and its subject alone, and decodes no payload
  (clause 5 there, clause 33 here).

The forces:

- **G-17**, as bounded: an incomplete list or a silent device removes nothing until the subject
  has not answered for the retention.
- **The data protection constraint**: nothing a subject's observations show, and nothing derived
  from them, is kept longer than twice the retention after the subject last answered, but a move,
  which is kept its own retention, and a correction by hand.
- **G-13**: a correction by hand is kept over every later discovery.
- **Q-3** (trustworthy results): a failed query is no proof that a device is gone, but the system
  keeps nothing of a subject absent for longer than the retention.
- **Q-5** (scalability): the last answer costs one write per subject and batch.
- **Q-6** (offline testability): the bound follows from the repository's clock, which a test
  supplies, not from a clock in a domain module.

### Decided beyond the maintainer's answers

The maintainer's answers leave these open. Each follows the line of the answers:

- **What shows an answer**, from the kind and the subject alone. An observation of another kind
  than `collect.failure/1` shows that its subject answered, but a correction by hand. The SNMP
  reader sends only its failures for a target that did not answer, and a query that answered
  always sends `discovery.reachable/1` (`read` and `observe` in
  `crates/adapter-snmp/src/read.rs`). One query names two subjects: its failure list the asked
  address alone (clause 23), its other observations the address with the engine ID. A failure so
  shows an answer where its batch holds an observation that shows an answer and whose subject
  holds every identifier of the failure's subject. A last answer read from the failure lists
  alone would never reach the second subject. This also covers a subject without a failure list,
  such as one of a batch from no run. The repository reads no payload for it, `answered`
  included, so [ARC-protobuf-schemas §5](ARC-protobuf-schemas.md) stays whole.
- **A subject without a last answer**, such as a target that never answered, counts from the
  oldest observation of it that the repository holds, a correction by hand not counted. A
  failure list of a target that never answers so ends too, even where its reason changes within
  each retention.
- **A subject that holds corrections by hand alone has no end.** Otherwise it would end at every
  prune once its first correction is older than the retention, and mark its scope each time, for
  a derivation that changes nothing.
- **The step of the schema** stamps every subject with the time of the step, not with its latest
  stored observation. The repository stores no unchanged answer, so the latest stored observation
  of a healthy subject may be older than the retention. Its lists would end at the first prune,
  and its device would leave and come back with a new time first seen. The step so errs towards
  removing nothing, for one retention after the upgrade.
- **The end follows the repository's key**, per scope. A subject asked in two scopes ends in
  each by its own last answer there.
- **`app` derives each scope a prune marked at once.** Without it, a scope the prune ended
  subjects in derives at the next wave of a run in it, or at the next start of `scout serve`, and
  the results of a gone device stay until then.
- **The end deletes the last answer too.** A subject that returns gets a new one from its batch.

## Decision

We will keep the observations of a subject only while its last answer lies within the
retention. Its corrections by hand are kept without end. The rules of the two ADRs this one
supersedes are carried.

**The store.**

1. Only the crate `adapter-sqlite` may depend on rusqlite. It must enable the feature `bundled`
   and must not link a SQLite of the host.
2. The adapter must call SQLite synchronously. It must not depend on an async runtime or an async
   SQLite crate.
3. The adapter must send every write through one connection, held behind a lock. No second
   connection of the process may write.
4. The repository port must take a batch alone as one unit of work.
   - The repository must commit the stored observations and a mark on each scope they belong to
     together.
   - A batch that stores no observation must mark no scope.
   - A failure of the append must leave the repository as it was before the batch.
5. The repository port must take the derivation of one scope as one unit of work of its own.
   - The core hands the repository the derivation as a synchronous callback.
   - Inside the unit, the core reads every stored observation of the scope and returns the results
     of each derive scope.
   - The repository must commit the replaced results and the removal of the scope's mark together.
   - A failure of a read or of the callback must leave the results and the mark as they were.
6. Every adapter of the repository must give the guarantees of clauses 4 and 5. The memory adapter
   gives them too.
7. The adapter must stamp each stored observation with the time of its transaction, from a clock
   the caller of the adapter supplies.
8. Pruning must delete each stored observation whose stamp is older than the retention.
   - Pruning must keep the lists in force of each subject and kind in each scope, however old.
   - That holds until the subject ends (clauses 33 and 34). A correction by hand in force is kept
     without end.
   - Pruning must end each subject by clause 34.
   - Pruning must delete no result, but a latest location by
     [ARC-moves-kept-by-the-topology §2](ARC-moves-kept-by-the-topology.md) and a move by its
     clause 6.
   - Pruning must delete no mark. It must set a mark only by clause 34.
   - The retention must default to 90 days. `app` must take a different one from its
     configuration.
   - Pruning is a method of the adapter that `app` calls. It is not a port of the core.
9. The adapter must create its tables when it opens a database without them. It must record the
   version of its schema in the database. It must refuse to open a database whose schema version
   it does not know.
   - A step to a new schema version must carry the results and the marks over.

**The derive input.**

10. The derive input of `core-app` must carry, beside the scope and its observations, the results
    the same module last committed for the same derive scope.
    - The results are empty for a derive scope without committed results.
11. The core must read the earlier results inside the unit of work of the derivation.
    - The core must read them through the view of the store that the repository hands the
      derivation.
12. The repository must return the earlier results of a derive scope as it last committed them.
    - A unit of work that failed must leave the earlier results as they were before it.
    - Every adapter of the repository must give this guarantee. The contract tests of `core-app`
      must hold it.
13. A domain module may derive from its earlier results as well as from the observations. It still
    must not use I/O, a clock, or randomness.
14. A domain module must derive the same results from the same observations and the same earlier
    results.
15. An adapter must not delete or rebuild the results of a derive scope. It may only replace them
    in the unit of work of a derivation.

**When the core derives.**

16. The batch of a run's job must be stored by clause 4 alone. Its intake must not derive.
17. At the end of each wave, the run must derive its scope once by clause 5, where the scope is
    marked.
    - The end of a wave is when every job of the wave has returned.
    - `Runner::next` of `core-app` must derive the marked scope before it plans. So the call that
      yields no job derives the last wave.
    - The derivation must commit before the planner yields the next wave.
    - A wave at whose end the scope is not marked must not derive.
    - Where the derivation of a wave fails, the run goes on to its next wave.
18. A run must report itself completed only after the derivation of its last wave has returned.
    - A derivation that failed must stand in the run's status as a failure of the server.
    - Its scope stays marked.
19. Every batch that does not come from a run's job must be stored and derived at once.
    - Its intake must derive its scope by clause 5 before it returns.
    - That derivation covers every observation of the scope, a running wave's included.
20. A query of devices or links must return the results as last committed. Nothing derives at the
    time of a query.
21. `scout serve` must derive each marked scope after it opens the repository, before it serves a
    request or starts a run.
    - A derivation that fails there must fail the start.

**The lists in force.**

22. `collect.failure/1` must have the field `bool answered = 4`.
    - It must say whether the target answered the query that sent the failure.
    - A failure that leaves it unset counts as one of a target that did not answer.
23. Each query must send its failures as one complete list of `collect.failure/1`.
    - Every failure of the list must name the asked address alone as its subject.
    - Every failure of one list must carry the same value of `answered`.
    - A table cut off in a query that answered must be a failure of the list, with `answered` set.
24. A query without a failure must send the complete, empty list.
    - The empty list is one complete observation of `collect.failure/1`.
    - Its payload must set `target` and `answered` alone, and its step must be empty.
25. The reader must set `answered` on each failure it sends.
    - The collector must set the subject of each failure to the asked target.
    - The collector must send the empty list when the reader sent no failure.
    - The collector must not decode a payload a reader sent
     ([ARC-protobuf-schemas §5](ARC-protobuf-schemas.md)).
26. The repository's key must not change: scope, subject, and kind.
    - The repository must drop an observation only as clause 31 allows.
27. `mod-topology` must count a device's silence from the failure lists alone.
    - Each subject of a failure list that resolves to the device must count with its list in
     force (clause 29).
    - A device must count as silent where the list in force of every one of its subjects says the
     target did not answer.
    - An observation of another kind must not decide whether a device is silent.
28. A list is the observations of one key and one run.
    - The repository's key is the scope, the subject, and the kind. A domain module's key is the
     one it gives the function of clause 30.
    - A list is complete where each of its observations is complete. Any other list is incomplete.
    - A list's place in the order stored is the place of its first stored observation.
    - A list is later than another where its place is later. No rule of lists may order lists by
     `observed_at_ms` or by the time stored.
29. The lists in force of a key are these:
    - the last complete list of the key, with every observation of it;
    - each incomplete list placed after that complete list;
    - for a key without a complete list, each of its incomplete lists.

    An observation of a list that is not in force is not in force.
30. One function of `core-model` must select the lists in force.
    - It must take the observations in the order stored and a key for each observation from its
     caller.
    - It must return the observations in force, in the order stored.
    - `mod-inventory`, `mod-topology`, and the rule of silence must select the lists in force
     through it.
    - A domain module must not select lists in force by a rule of its own.
    - A domain module must not keep its own copy of reading the run or the kind of an observation.
     `core-model` must hold that reading.
31. The repository must store an observation of a batch only where it changes the lists in force
    of its key.
    - The lists of a batch take their places by their first observations in the batch.
    - The repository must compare a complete list as a whole, in any order of its payloads. It
      must compare it with the last complete list of its key before it, one of the same batch
      included.
    - The repository must store a complete list whole or not at all.
    - The repository must store a complete list whole where an incomplete list of its key is in
      force.
    - The repository must store an incomplete observation unless an observation in force of its
      key has the same payload.
32. Every adapter of the repository must give the same lists in force for the same batches.
    - Pruning must not change the lists in force of any key, but by the end of a subject
      (clause 34).
    - The contract tests of `core_app::repository_contract!` must hold clauses 31 and 32 against
      both adapters.

**The end of a subject.**

33. The repository must keep the last answer of each subject in each scope.
    - The last answer is the stamp of clause 7 of the last batch that holds an observation of the
      subject that shows an answer.
    - An observation of another kind than `collect.failure/1` shows an answer, but a correction by
      hand.
    - A failure shows an answer where its batch holds an observation that shows an answer and
      whose subject holds every identifier of the failure's subject.
    - The repository must read the kind and the subject alone for this. It must decode no payload
      ([ARC-protobuf-schemas §5](ARC-protobuf-schemas.md)).
    - The repository must set the last answer from each batch, also where clause 31 stores none
      of its observations.
    - A subject without a last answer must count from the stamp of its oldest observation that
      the repository holds. A correction by hand is not counted.
    - A subject that holds corrections by hand alone has no end.
34. Each prune must end each subject whose last answer is older than the retention of clause 8.
    - The end of a subject deletes every stored observation of the subject in its scope, but a
      correction by hand.
    - The end of a subject deletes its last answer.
    - The prune must mark each scope in which the end deleted an observation, in the same
      transaction as the end. It must mark no other scope.
    - The end must use the retention of clause 8. No setting of its own may bound it.
    - The prune must decide the end of each subject before it deletes any other observation.
35. After each prune `app` runs, `app` must derive each scope that the prune marked, by clause 5,
    once the prune has committed.
    - A derivation that fails there must leave its scope marked.
    - `app` must log that failure as it logs a prune that failed.
36. A new schema version must add the last answer.
    - The step to it must set the last answer of each subject with a stored observation other
      than a correction by hand.
    - It must set it to the time of the step.
    - The step must read that time from the clock of clause 7.

**What leaves with a subject.**

37. A device must leave the inventory at the first derivation without a stored observation that
    the inventory reads into a sighting of it.
    - Its identifiers, its aliases, and the time it was first seen must leave with it.
    - An endpoint leaves by the rules of
      [API-endpoints-continued-by-their-device](API-endpoints-continued-by-their-device.md), once
      no entry in force names its MAC address. This clause adds no rule for it.
    - A device that returns must take its identifier by
      [API-devices-merge-by-identifier-strength §12](API-devices-merge-by-identifier-strength.md),
      as a new device does.
    - The time first seen of a device that returns must be the time of its first sighting after
      its return.
38. A correction by hand that names a device the inventory no longer holds must wait.
    - `mod-inventory` must apply a merge or a split by hand whose side names identifiers in the
      first derivation in which a device holds them again.
    - It must apply a merge by hand whose side names a device at the latest in the next
      derivation. That is the derivation after the one in which a device takes that identifier
      again.
    - It so waits as a merge by hand waits for its other side.
    - `mod-topology` must keep an end of a link set by hand that no device holds as named, by
      [ARC-hand-set-links-are-corrections §4](ARC-hand-set-links-are-corrections.md).
39. The retention of a latest location must count from the derivation that first stores it as
    left, by [ARC-moves-kept-by-the-topology §2](ARC-moves-kept-by-the-topology.md).
    - A latest location at a forwarding device whose subjects end is left from the derivation of
      clause 35.
    - This is the reading of point 24 of the maintainer's answers of 2026-12-27: the retention
      counts "from when the topology saw it leave".
    - A latest location so lives at most twice the retention after the last answer of its
      forwarding device, and the time until the next prune.

**Out of scope:**

- an end of a renumbered subject at once, from another subject's complete address list, which a
  backlog entry holds;
- retiring a subject or a device by hand;
- the retention of a correction by hand, one that names an endpoint's MAC address included
  (G-13);
- how the API shows a subject's last answer, or a correction by hand that waits;
- when `app` runs the prune, which runs after a run alone;
- traffic metadata of passive sources, which the data protection constraint settles before a
  passive source is connected;
- how the API shows the failures of a run;
- a second reader, which takes the duty of clause 25 as it stands;
- the order of the rules of `mod-inventory` that read no list. These are the system carried
  forward, a correction by hand, and the time a device was seen first and last;
- a derivation that reads less than a whole scope, by the subjects a batch changed. The
  Consequences of API-derive-per-wave name it as the next step if a whole scope grows too slow;
- the exact signatures of the two units of work, of the intake a run uses, and of the step at the
  end of a wave;
- the form in which a run's status names a failed derivation;
- how a run's status or the REST API shows that a scope is marked;
- a re-derivation of all scopes after a change of a module's rules;
- a PostgreSQL adapter, which the next load test decides;
- the bridge from an async adapter to a repository write, which
  [ARC-synchronous-core §4](ARC-synchronous-core.md) decides.

## Latitude

- Whether the mark is a flag per scope, a counter, or the identifier of the last observation
  stored. No ADR, as long as clauses 4 and 5 hold.
- Whether the intake of a run is a second method of the observation intake or a port of its own.
  No ADR.
- Whether reads go through a second, read-only connection in WAL mode. No ADR.
- Whether the one writer is a lock around the connection or a dedicated thread with a channel.
  No ADR, as long as clause 3 holds.
- The tables, the indexes, and the encoding of a subject as a key. No ADR.
- The journal mode and the synchronous setting of SQLite. Configuration, no ADR.
- Whether the earlier results are the whole `Derived` value or a part a module names. No ADR.
- Whether an adapter stores the earlier results in the table it lists devices from or in a table
  of its own. No ADR, as long as clause 12 holds.
- How a domain module derives a new identifier from the first observation that founded a device.
  No ADR, as long as clause 14 holds.
- The name and signature of the function of clause 30, and whether it groups by a closure or by a
  trait. No ADR.
- How each adapter stores the place of a list and finds the lists in force of a key. No ADR.
- Whether the memory adapter gains pruning and the last answer, or the contract case names why it
  has none. No ADR.
- The wording of a step and of a reason of a failure. No ADR.
- Where the collector adds the empty list, before or after the reader's observations in the
  batch. No ADR.
- How the adapter stores the last answer, in a table of its own or beside the key. No ADR.
- Whether the derivation of clause 35 is a step of the driver of the runs or of the prune of
  `app`. No ADR.
- Whether `app` derives the scopes the prune names or every marked scope. No ADR. A derivation
  in the middle of another run's wave is then allowed, as clause 19 already allows it.

## Alternatives considered

On the end of a subject:

- **Contrary evidence alone** — a subject's lists end when another subject of the same device has
  a complete address list in force that no longer holds the asked address. It needs no clock, and
  a renumbered device recovers at once. It does nothing for a switch taken out of service or whose
  address left the ranges, so it misses the data protection case. The maintainer kept it in the
  backlog (answer 1).
- **Contrary evidence and the bound** — a second rule for a gain of at most the bound's length.
- **By hand only** — the operator retires a subject or a device by a correction. The data
  protection constraint would rest on the operator's discipline.
- **A last answer read from the failure lists alone** — one query's failure list names the asked
  address, and its other observations name the address with the engine ID. The second subject
  would never get a last answer.
- **A last answer read from the field `answered` of a failure** — the repository would decode a
  payload, against [ARC-protobuf-schemas §5](ARC-protobuf-schemas.md). An exemption of that
  clause in this ADR's text is the unseen exemption rejected below. The maintainer chose the kind
  and the subject alone.
- **The bound from the newest `observed_at_ms` of the scope** — a quiet scope never ages, and the
  repository would trust the collectors' clocks. ARC-moves-kept-by-the-topology rejected it for
  the same reason.
- **The step of the schema stamps each subject with its latest stored observation** — the
  repository stores no unchanged answer, so a healthy subject unchanged for longer than the
  retention would end at the first prune.

On what ends:

- **Only the lists that carry other devices' data**, forwarding, resolution, neighbour, and
  failure lists — it bounds the personal data, but it leaves the renumbered stack against G-17.
- **Every list, and the device stays as a record of a device that is gone** — it keeps the
  history of network devices, at the cost of a new state of a device in the model and the API.
- **The end of a correction by hand too** — against G-13.

On the bound:

- **A setting of its own, `absence_days`** — a trade-off the operator could set, at the cost of a
  second setting. The maintainer chose one (answer 3).
- **One bound counted from the last answer** — the repository stamps a location left at its
  forwarding device's last answer. That meets point 24 literally. It needs a join from a location
  to its forwarding device's subjects in the repository, and it changes clause 2 of
  ARC-moves-kept-by-the-topology.

On the record:

- **The specification unchanged, G-17 read as "within the bound"** — a silent reinterpretation,
  which [NUC-decisions-are-proposed-then-accepted §7](NUC-decisions-are-proposed-then-accepted.md)
  forbids.
- **Only the data protection constraint changes** — the specification still conflicts with
  itself.
- **A text exemption of clause 8 of API-derive-per-wave in this ADR**, as
  ARC-moves-kept-by-the-topology made one — the reader of that ADR does not see it, which a
  backlog entry already names.
- **A second ADR that supersedes API-derive-per-wave alone** — two ADRs that state one thing from
  two sides, a prune's deletion of what is in force. Each would have to cite the other's new
  clause.
- **No decision** — a silent switch keeps its endpoints, their resolved addresses, and their
  latest locations for ever, against the data protection constraint.

The alternatives of API-derive-per-wave and of API-lists-in-force-by-order carry over as they
stood.

## Sources / Prior art

- The maintainer's answers of 2026-12-28 to Q6 of the triage of 2026-12-28, and point 24 of the
  answers of 2026-12-27 to the plan endpoints-from-mac-and-arp-tables.
- The backlog entries
  `docs/backlog/a-latest-location-at-a-switch-that-stays-silent-is-never-pruned.md`,
  `docs/backlog/a-subject-no-longer-asked-keeps-its-lists.md`, and
  `docs/backlog/an-endpoint-no-longer-seen-is-never-removed.md`, as of 2e2cd37.
- The probe that derived a switch's second complete list without an endpoint's MAC address, in a
  throwaway copy outside the tree, deleted afterwards.
- The code as of 2e2cd37:
  - `prune` and `SCHEMA_VERSION` in `crates/adapter-sqlite/src/lib.rs`;
  - `endpoints` and `in_force_of` in `crates/mod-inventory/src/sighting.rs`, and `in_force` in
    `crates/mod-inventory/src/output.rs`;
  - `silent` in `crates/mod-topology/src/lib.rs`;
  - `dispatch` and `close_failures` in `crates/collector/src/lib.rs`, and `read` in
    `crates/adapter-snmp/src/read.rs`;
  - `merge_by_hand` in `crates/mod-inventory/src/identity.rs`;
  - the driver's prune, `After::run` in `crates/app/src/run.rs`, and `App::prune` in
    `crates/app/src/lib.rs`.
- [API-devices-merge-by-identifier-strength](API-devices-merge-by-identifier-strength.md),
  [API-endpoints-continued-by-their-device](API-endpoints-continued-by-their-device.md),
  [ARC-forwarding-links-only-beyond-doubt](ARC-forwarding-links-only-beyond-doubt.md),
  [ARC-hand-set-links-are-corrections](ARC-hand-set-links-are-corrections.md), and
  [ARC-moves-kept-by-the-topology](ARC-moves-kept-by-the-topology.md).
- The SQLite documentation on `AUTOINCREMENT`, <https://www.sqlite.org/autoinc.html>, as
  API-lists-in-force-by-order read it on 2026-12-23. Without `AUTOINCREMENT`, a new row gets a
  rowid one larger than the largest in use. The end of a subject may delete the row with the
  largest rowid. A new row then still gets a rowid larger than every row kept, so `seq` stays the
  order stored of what is kept. A rowid of a deleted row may come back, and no kept row refers to
  it: a list's place refers to its own first row. This was not checked again for this proposal.
- The Sources of API-derive-per-wave and of API-lists-in-force-by-order carry over as they stood.
- No external source was consulted on retention by absence. Expiring an entry that has not been
  refreshed for a bound, as a switch ages out a forwarding entry, is common practice, recalled
  and not verified for this proposal.

## Consequences

- Positive: nothing of a subject but a move and a correction by hand outlives twice the retention
  after its last answer, and the time until the next prune. A move is kept its own retention
  ([ARC-moves-kept-by-the-topology §7](ARC-moves-kept-by-the-topology.md)). That meets the data
  protection constraint for the endpoints of a silent switch or router.
- Positive: one rule closes three backlog entries. A renumbered stack lists its members again one
  retention after its old address last answered, which meets G-17 as bounded. An address no
  longer asked stops keeping its device from turning silent.
- Positive: a queried device that is gone leaves the inventory, by the same rule as an endpoint.
- Positive: no domain module reads a clock, which serves Q-6.
- Negative / trade-offs: a device away for longer than the retention, in a long maintenance
  window or behind a collector that is down, leaves the inventory. Back again, it has a new time
  first seen and no alias. A device known by weak identifiers alone may get another identifier,
  where its first sighting after the return is at another address. An identifier told apart by
  `~2` may come back without it. A correction by hand that names such a device by its old
  identifier then waits for ever. A subject that ends while its merged device stays comes back as
  a device of its own. Where the merged device kept its identifier as an alias, it is told apart
  by `~2`
  ([API-devices-merge-by-identifier-strength §13, §14](API-devices-merge-by-identifier-strength.md)).
  A merge by hand that names devices does not join it. The operator sets the merge again, or
  names identifiers. A split by hand that names devices does not keep apart a side that left.
  Back again, that side continues no earlier device, so it joins the device the split kept it
  from. The operator sets a split that names identifiers. The derivation after the return, which
  clause 38 waits for, runs when the scope is next marked, in practice at the next run.
- Negative / trade-offs: a scope that no run asks for longer than the retention loses every
  subject at the next prune after a run of any other scope. The same holds in the middle of a run
  of a scope whose runs lie further apart than the retention, when a prune after another scope's
  run falls into it. The operator who pauses a scope for longer than the retention must raise
  the retention. The maintainer accepted this on 2026-12-28.
- Negative / trade-offs: a subject that had not answered for longer than the retention at the
  upgrade is kept for one more retention after it.
- Negative / trade-offs: a renumbered stack keeps the member that is gone for up to one retention.
  The evidence rule stays in the backlog.
- Negative / trade-offs: the repository writes the last answer of each subject of each batch,
  one write per subject and batch, against Q-5. A second run without changes, which stored
  nothing, now writes one row per subject.
- Negative / trade-offs: a prune that ends a subject costs a derivation of its scope, about 17 s
  at the design target if linear (API-derive-per-wave, *Consequences*).
- Negative / trade-offs: a correction by hand that names an endpoint's MAC address is kept for
  ever (G-13). It is personal data the bound does not reach.
- Negative / trade-offs: the prune runs after a run alone. A server that runs nothing ends
  nothing, and keeps its data past the bound until the next run.
- Negative / trade-offs: this ADR is long. It carries 32 clauses of two ADRs to change two of
  them. A normalization may restate it shorter.
- Follow-ups: the evidence rule for a renumbered subject, in the backlog.
- Follow-ups: how the API shows a subject's last answer, and a correction by hand that waits.
- Follow-ups: the module documentation of `adapter-sqlite` and `app`, the glossary entry *Stale*,
  and `docs/ARCHITECTURE.md` state the end of a subject.
- The Consequences of API-derive-per-wave and of API-lists-in-force-by-order carry over as they
  stood, but these: the follow-up that leaves the backlog entry on a subject no longer asked open,
  and the follow-up on when `app` runs pruning, which it does after each run.

## Enforcement

- The contract tests of `core_app::repository_contract!` cite this ADR with
  `Verifies: API-subject-data-ends-after-absence`. Each runs against both adapters, or names why
  the memory adapter has no prune:
  - a batch that holds an observation that shows an answer sets the subject's last answer, also
    where it stores nothing (clauses 31 and 33);
  - a batch that holds the subject's failures alone leaves the last answer as it was
    (clause 33);
  - a prune past the retention after the last answer deletes the subject's observations, and
    marks its scope (clauses 8 and 34);
  - a correction by hand stored longer ago than the retention is the only observation of its
    subject. It stays at the prune, and its scope is not marked (clauses 33 and 34);
  - a prune within the retention after the last answer keeps the lists in force, however old
    (clauses 8 and 32).
- The tests of `adapter-sqlite` cite this ADR. The step to the schema version of the last answer
  sets each subject's last answer to the time of the step. The clock is supplied (clause 36).
- A test of `app` with a supplied clock cites this ADR. Endpoint E is learned at switch A port 5,
  and A turns silent. Then the retention after A's last answer passes. The prune and the
  derivation after it leave A and E gone and the link gone. They leave E's latest location left
  and stamped. Past another retention, the location is gone (clauses 34, 35, 37, and 39).
- A test cites this ADR for a stack asked at two addresses. Once the subject of the old address
  ended, the device lists the members of the new one alone (clauses 32 and 34).
- The tests of `mod-inventory` cite this ADR:
  - a device of which no observation read into a sighting is stored leaves the results. Back
    again, it has the same identifier and a new time first seen (clause 37);
  - a merge by hand whose sides name identifiers, and the subject of one side ended, waits. It
    joins that side in the first derivation after the side answers again (clause 38);
  - a merge by hand whose sides name devices waits once both devices left. Back again, they are
    joined at the latest in the second derivation (clause 38);
  - a split by hand whose side names identifiers of a device that left waits. It keeps the two
    sides apart in the first derivation after the device answers again (clause 38).
- The tests that cite API-derive-per-wave or API-lists-in-force-by-order move their citations here
  at the acceptance of this ADR. A clause of API-derive-per-wave keeps its number, and a clause of
  API-lists-in-force-by-order takes its number plus 21.

The Enforcement of API-derive-per-wave, as it stood:

- The contract tests of `core-app`, which both adapters run, cite this ADR:
  - an append without a derivation stores the batch, marks its scope, and leaves the results as
    they were (clauses 4, 6, and 20);
  - an append that stores nothing marks no scope (clause 4);
  - a derivation replaces the results of the scope and removes its mark (clauses 5 and 6);
  - a derivation that fails leaves the results and the mark as they were (clauses 5, 6, and 12);
  - a derivation reads the results the same module last committed for the same derive scope
    (clauses 10 to 12).
- The tests of `adapter-sqlite` cite this ADR:
  - the restart test, which reopens the same database file and finds a scope still marked
    (clauses 4 and 9);
  - the pruning tests at the default and at a configured retention, with a supplied clock. They
    leave the results and the marks (clauses 7 and 8);
  - a test that refuses a database of an unknown schema version (clause 9).
- The architecture test fails on a crate other than `adapter-sqlite` that depends on rusqlite, and
  on rusqlite without the feature `bundled` (clause 1). It cites this ADR.
- The tests of the runner in `core-app`, with the memory adapter and a deriver that counts its
  calls, cite this ADR. They decide how often a run derives:
  - a run of many jobs in one wave derives its scope once, at the wave's end (clauses 16 and 17);
  - a run of three waves derives at most three times, and each derivation commits before the next
    wave is planned (clause 17);
  - a second run that stores nothing derives nothing (clause 17);
  - after a derivation that failed, the next wave of the scope derives it, though the wave
    stored nothing (clauses 17 and 18);
  - when a run reports itself completed, the devices hold every observation of the run (clause 18);
  - a derivation that fails stands in the run's status, and the scope stays marked (clause 18).
- A test of `core-app` cites this ADR: a batch submitted outside a run is listed in the devices or
  links when its intake returns (clause 19).
- A test of `app` cites this ADR: a database with a marked scope is derived when `scout serve`
  opens it, before the first request. A derivation that fails there fails the start (clause 21).
- The tests of `mod-inventory` that derive from generated observations and earlier results cite
  this ADR:
  - a device keeps its identifier after its founding observations are gone (clause 13);
  - the same observations derived twice from empty earlier results give the same identifiers
    (clause 14).
- The load test of `scripts/load-test.sh`, run by hand, measures the run against Q-5. It decides
  nothing in CI.

The Enforcement of API-lists-in-force-by-order, as it stood, with its clause numbers plus 21:

- The tests of the function of clause 30 in `core-model` cite this ADR:
  - a complete list replaces the earlier lists of its key, and an incomplete list only adds
    (clause 29);
  - two runs of one key interleaved take their places by their first observations (clause 28);
  - a list with one incomplete observation only adds (clause 28);
  - a list stored later wins over one observed later (clause 28).
- The contract tests of `core_app::repository_contract!` cite this ADR, against both adapters:
  - two runs of one key whose lists interleave in one batch give the same lists in force in each
    adapter (clauses 31 and 32);
  - an incomplete list sent again unchanged after its key's last complete list stores nothing
    (clause 31);
  - `prune` keeps a complete list followed by an incomplete entry (clause 32).
- The tests that held clauses 1 to 4 and 6 of API-lists-in-force-by-order hold clauses 22 to 25
  and 27.
- `grep -rn "fn run\b\|fn is_kind" crates/mod-*/src` finds no copy (clause 30). Review runs it.
  The tests of `mod-inventory` and `mod-topology` that order lists cite this ADR (clause 30).

**Not mechanically decidable:** four properties, because no test sees every way to break them.

- Clause 3, because the number of connections that write is a property of the code at run time.
- The bullet of clause 9 and clause 15, because a schema migration that drops the results is code
  not yet written.
- That the collector decodes no payload a reader sent (clause 25). No test sees a decode that
  yields the same bytes. Review reads the collector.
- That a domain module selects no list in force by a rule of its own (clause 30). A copy may look
  like anything. Review reads the modules.

Review holds all four.
