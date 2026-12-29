# API-lists-in-force-by-order: The order stored decides which list of a key is the latest, for every list, and one function of core-model selects the lists in force

- **Status:** ⚪ superseded by API-subject-data-ends-after-absence
- **Date:** 2026-12-23
- **Deciders:** Markus Brigl (maintainer)
- **Applies to:** `schema/scout/collect/failure/v1/`, `crates/collector/`, `crates/adapter-snmp/`, the scan dispatch port of `crates/core-app/`, the Repository port of `crates/core-app/` and its contract tests, `crates/core-model/`, `crates/mod-inventory/`, `crates/mod-topology/`, `crates/adapter-memory/`, `crates/adapter-sqlite/`, the tests of stale links in `crates/app/tests/`
- **Supersedes:** [API-failures-are-complete-lists](API-failures-are-complete-lists.md)

## Context

A list is what a source read of one kind under one subject in one run. A complete list replaces
the earlier one of its key, and an incomplete one only adds (G-17). The rule is written four
times, with four keys and two orders:

- in the repository, once per adapter: the comparison and `prune` in
  `crates/adapter-sqlite/src/lib.rs`, the comparison in `crates/adapter-memory/src/lib.rs`, each
  with its own copy of `key()` and `run()`;
- in `mod-inventory`, by subject, run, and kind, in the order the sightings were observed
  (`sighting.rs`, `output.rs`);
- in `mod-topology`, by the reporting device, run, and protocol, ordered by `observed_at_ms`;
- in `mod-topology`'s rule of silence, by the whole subject, in the order stored.

The copies have drifted:

- The first review of ticket 14 of snmp-discovery found that `prune` dropped the last complete
  list where an incomplete entry followed it (fixed in 7abb2c9). It also found that the two
  adapters differ where two runs of one key interleave in one batch. The SQLite adapter compares
  a complete list with the part of an earlier list of the same batch stored so far. The memory
  adapter compares it with that list whole.
- The review of ticket 17 found lesser drifts in `silent`, and a test of it that had turned
  vacuous (082f19f, 014ee89).

Whether "latest" means the time observed or the order stored was decided for the failure lists
alone, in the *Latitude* of the superseded ADR. Its clause 6 says "the latest stored list of that
address", while the code keys silence by the whole subject. Its *Sources* cite `Devices::find`
and `unreadable_target`, which no longer exist.

The maintainer decided on 2026-12-23, answering the questions of the design revision of
2026-12-23 (2):

- **Item 6:** the order stored decides "latest" for every list, as the failure lists already
  have it. It needs no trust in the clocks of several collectors, and the repository decides it
  in its transaction. The order by `observed_at_ms` in `mod-topology` and the order observed in
  `mod-inventory` give way to it.
- **Item 5:** this ADR supersedes the wording of the old clause 6 and the old *Sources*. No code
  changes for that wording. Whatever this ADR leaves is corrected at the next normalization.
- **Item 10:** the backlog entries on an incomplete list stored again in each run and on a
  subject no longer asked are decided together with this ADR.

A supersession replaces a whole ADR
([NUC-adrs-are-named-by-category §4](NUC-adrs-are-named-by-category.md)), and a superseded ADR
binds nothing. So this ADR carries the old clauses 1 to 4 unchanged, under the same numbers, and
rewrites clauses 5 and 6. The tests that cite the old clauses keep their numbers when the
citations move here.

The forces:

- **G-17**: an incomplete list or a silent device removes nothing. Every list must replace and add
  by one rule, or a module removes what another keeps.
- **Q-3** (trustworthy results): two adapters that keep different lists in force derive different
  devices and links from the same batches.
- **Q-4** (evolvability): a new list kind must not need a fifth copy of the rule.
- **Q-5** (scalability): the repository stores no unchanged state again. An incomplete list that
  is the same in every run stores each entry in every run today.
- **Q-6** (offline testability): one function of `core-model` is tested on generated observations,
  and the contract tests run against both adapters.
- [API-sqlite-transaction-per-batch §3, §4](API-sqlite-transaction-per-batch.md): one writer
  commits each batch in one transaction. So the order stored is one total order per repository,
  and no two batches interleave.
- [ARC-ports-and-adapters](ARC-ports-and-adapters.md): `core-model` depends on no adapter. A
  function there may serve the domain modules but not the adapters, which keep their own storage.
- The convention "A rule about a device holds for the device, not for one report of it" of
  [`docs/CONVENTIONS.md`](../CONVENTIONS.md).

### Decided in this proposal, for the maintainer to overturn

The maintainer was not in the session that wrote this proposal. These calls follow the
maintainer's earlier lines:

- **The key stays the caller's.** The one function groups lists by a key the caller gives, and by
  run. `mod-inventory` keeps its key of subject and kind, `mod-topology` its key of reporting
  device and protocol, and the rule of silence its key of subject. One key for all would change
  what each module replaces, which no question asked.
- **A list's place is its first stored observation.** That is the place SQLite records today in
  the column `list`, and `prune` keeps from it.
- **A list is complete only where each of its observations is.** A source sends a list complete
  or not, so this decides only a mixed list. It then only adds, which errs towards removing
  nothing (G-17). `mod-topology` does so today, while `mod-inventory` counts a list complete
  where any of its observations is.
- **The backlog entry on an incomplete list stored again in each run is fixed** with this rule
  (clause 10). It costs a comparison in both adapters, which this ticket changes anyway.
- **The backlog entry on a subject no longer asked stays.** The order stored ends no subject. Its
  remedy needs a rule of `mod-inventory` on when a subject's lists end, which no question of the
  revision posed.

## Decision

We will rank every list by the order stored, and select the lists in force in one function of
`core-model`.

1. `collect.failure/1` must have the field `bool answered = 4`.
   - It must say whether the target answered the query that sent the failure.
   - A failure that leaves it unset counts as one of a target that did not answer.
2. Each query must send its failures as one complete list of `collect.failure/1`.
   - Every failure of the list must name the asked address alone as its subject.
   - Every failure of one list must carry the same value of `answered`.
   - A table cut off in a query that answered must be a failure of the list, with `answered` set.
3. A query without a failure must send the complete, empty list.
   - The empty list is one complete observation of `collect.failure/1`.
   - Its payload must set `target` and `answered` alone, and its step must be empty.
4. The reader must set `answered` on each failure it sends.
   - The collector must set the subject of each failure to the asked target.
   - The collector must send the empty list when the reader sent no failure.
   - The collector must not decode a payload a reader sent
     ([ARC-protobuf-schemas §5](ARC-protobuf-schemas.md)).
5. The repository's key must not change: scope, subject, and kind.
   - The repository must drop an observation only as clause 10 allows.
6. `mod-topology` must count a device's silence from the failure lists alone.
   - Each subject of a failure list that resolves to the device must count with its list in
     force (clause 8).
   - A device must count as silent where the list in force of every one of its subjects says the
     target did not answer.
   - An observation of another kind must not decide whether a device is silent.
7. A list is the observations of one key and one run.
   - The repository's key is the scope, the subject, and the kind. A domain module's key is the
     one it gives the function of clause 9.
   - A list is complete where each of its observations is complete. Any other list is incomplete.
   - A list's place in the order stored is the place of its first stored observation.
   - A list is later than another where its place is later. No rule of lists may order lists by
     `observed_at_ms` or by the time stored.
8. The lists in force of a key are these:
   - the last complete list of the key, with every observation of it;
   - each incomplete list placed after that complete list;
   - for a key without a complete list, each of its incomplete lists.

   An observation of a list that is not in force is not in force.
9. One function of `core-model` must select the lists in force.
   - It must take the observations in the order stored and a key for each observation from its
     caller.
   - It must return the observations in force, in the order stored.
   - `mod-inventory`, `mod-topology`, and the rule of silence must select the lists in force
     through it.
   - A domain module must not select lists in force by a rule of its own.
   - A domain module must not keep its own copy of reading the run or the kind of an observation.
     `core-model` must hold that reading.
10. The repository must store an observation of a batch only where it changes the lists in force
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
11. Every adapter of the repository must give the same lists in force for the same batches.
    - Pruning must not change the lists in force of any key.
    - The contract tests of `core_app::repository_contract!` must hold clauses 10 and 11 against
      both adapters.

**Out of scope:**

- how a subject no longer asked ends its lists, which the backlog entry on it holds, for silence
  too;
- how the API shows the failures of a run;
- a second reader, which takes the duty of clause 4 as it stands;
- the order of the rules of `mod-inventory` that read no list. These are the system carried
  forward, a correction by hand, and the time a device was seen first and last.

## Latitude

- The name and signature of the function of clause 9, and whether it groups by a closure or by a
  trait. No ADR.
- How each adapter stores the place of a list and finds the lists in force of a key. No ADR.
- Whether the memory adapter gains pruning, or the contract case names why it has none. No ADR.
- The wording of a step and of a reason of a failure. No ADR.
- Where the collector adds the empty list, before or after the reader's observations in the
  batch. No ADR.

## Alternatives considered

- **The time observed for every list**, as `mod-topology` orders its neighbour lists — it trusts
  the clocks of several collectors, and the repository cannot decide it in its transaction. The
  maintainer chose the order stored (item 6).
- **The order of sightings for every list**, as `mod-inventory` reads them — it orders by the time
  a sighting was first observed, with the same flaw.
- **A list's place by its last stored observation** — two runs of one key interleaved in one batch
  then swap places by the order of their last entries. SQLite records the first today, and
  `prune` keeps from it.
- **An addition beside the old ADR** — clause 6 of the old ADR stays in force with a wording the
  code does not follow. The maintainer chose to supersede it (item 5).
- **The repository returns the lists in force** — it puts a domain rule into each adapter, two
  copies again. The domain modules read the history as well, for the time a device was first
  seen.
- **One key for every module, the device** — wrong where two subjects of one device show
  different views, such as a stack asked at two addresses. The backlog entry on a subject no
  longer asked gives the reason.
- **One key for every module, the subject** — `mod-topology` would keep the neighbours of an
  address no longer asked beside those of the device's other address. It changes what a module
  replaces, which no question asked.
- **The incomplete list stays stored again in each run** — it costs storage and change records in
  every run of a device with a cut-off table, against Q-5.
- **No decision** — the four copies drift on, and the adapters keep differing on interleaved runs,
  against Q-3.

## Sources / Prior art

- The ticket `docs/plan/revision-2026-12-23b/01-lists-in-force-once.md` and the maintainer's
  answers to items 5, 6, and 10 of the design revision of 2026-12-23 (2).
- The first review of ticket 14 of snmp-discovery and its fix 7abb2c9; the review of ticket 17
  and its commits 454a74f, 082f19f, and 014ee89.
- [API-failures-are-complete-lists](API-failures-are-complete-lists.md), whose clauses 1 to 4 this
  ADR carries;
  [API-sqlite-transaction-per-batch](API-sqlite-transaction-per-batch.md);
  [ARC-derivers-read-their-earlier-results](ARC-derivers-read-their-earlier-results.md);
  [ARC-ports-and-adapters](ARC-ports-and-adapters.md);
  [ARC-protobuf-schemas](ARC-protobuf-schemas.md).
- The backlog entries `docs/backlog/an-incomplete-list-is-stored-again-each-run.md` and
  `docs/backlog/a-subject-no-longer-asked-keeps-its-lists.md`.
- The code as of this proposal:
  - `store`, `lists`, `key`, `run`, and `prune` in `crates/adapter-sqlite/src/lib.rs`;
  - `append`, `lists`, `key`, and `run` in `crates/adapter-memory/src/lib.rs`;
  - `read` and `is_kind` in `crates/mod-inventory/src/sighting.rs`, and `Lists` in
    `crates/mod-inventory/src/output.rs`;
  - `current`, `silent`, `is_kind`, and `run` in `crates/mod-topology/src/lib.rs`;
  - `Repository::append` and `Stored::observations` in `crates/core-app/src/ports.rs`;
  - `dispatch` in `crates/collector/src/lib.rs`, `read` in `crates/adapter-snmp/src/read.rs`, and
    `schema/scout/collect/failure/v1/failure.proto`.
- The SQLite documentation on `AUTOINCREMENT`, <https://www.sqlite.org/autoinc.html>, read on
  2026-12-23. Without `AUTOINCREMENT`, a new row of a table such as `observations` gets a rowid
  one larger than the largest in use. Rowids grow monotonically as long as the row with the
  largest rowid is never deleted. `prune` never deletes the last row of a key, so it keeps that
  row, and `seq` stays the order stored.

## Consequences

- Positive: one rule decides "latest" for every list, in one place, so the modules and the
  adapters cannot drift on it again. That serves G-17 and Q-3.
- Positive: no rule of lists reads a collector's clock.
- Positive: a new list kind calls the function and needs no copy of the rule, which serves Q-4.
- Positive: a device whose table is cut off in every run stores nothing in a steady state, which
  serves Q-5.
- Negative / trade-offs: a list observed earlier but stored later wins. A collector that sends an
  old batch late replaces a newer list until the next run.
- Negative / trade-offs: the repository drops per subject, while `mod-topology` replaces per
  device. An incomplete entry that one subject sends again after another subject's complete list
  is dropped, as it is today, though the device's list in force no longer holds it. It removes
  nothing (G-17).
- Negative / trade-offs: `mod-inventory` orders lists by the order stored, and its other rules by
  the time observed.
- Follow-ups: the backlog entry on an incomplete list stored again in each run leaves the backlog
  with the work of this ADR.
- Follow-ups: the backlog entry on a subject no longer asked stays, and names this ADR's function
  as the place where a rule that ends a subject filters its keys.
- Follow-ups: the module documentation of `mod-topology`, the port documentation of
  `Repository::append`, and `docs/ARCHITECTURE.md` state the rule by the order stored.

## Enforcement

- The tests of the function of clause 9 in `core-model` cite this ADR with
  `Verifies: API-lists-in-force-by-order`:
  - a complete list replaces the earlier lists of its key, and an incomplete list only adds
    (clause 8);
  - two runs of one key interleaved take their places by their first observations (clause 7);
  - a list with one incomplete observation only adds (clause 7);
  - a list stored later wins over one observed later (clause 7).
- The contract tests of `core_app::repository_contract!` cite this ADR, against both adapters:
  - two runs of one key whose lists interleave in one batch give the same lists in force in each
    adapter (clauses 10, 11);
  - an incomplete list sent again unchanged after its key's last complete list stores nothing
    (clause 10);
  - `prune` keeps a complete list followed by an incomplete entry (clause 11).
- The tests that cite the old ADR move their citation here when this ADR is accepted, with their
  clause numbers. They hold clauses 1 to 4 and 6 as before.
- `grep -rn "fn run\b\|fn is_kind" crates/mod-*/src` finds no copy (clause 9). Review runs it.
  The tests of `mod-inventory` and `mod-topology` that order lists cite this ADR (clause 9).

**Not mechanically decidable:** two properties, because no test sees every way to break them.

- that the collector decodes no payload a reader sent (clause 4). No test sees a decode that
  yields the same bytes. Review reads the collector.
- that a domain module selects no list in force by a rule of its own (clause 9). A copy may look
  like anything. Review reads the modules.
