# Ticket: Decide which list is the latest, and state the lists in force once

<!-- Filed by the design revision of 2026-12-23 (2). A concept spread over several files, and a
     shape no ADR decides. Evidence: must-fix 1 of the first review of ticket 14 of
     `snmp-discovery` (prune dropped the last complete list, fixed in 7abb2c9), and its finding
     that the memory and the SQLite adapters differ where two runs of one key interleave in one
     batch; the lesser findings of the review of ticket 17 on `silent` (454a74f), and its test t8
     that had turned vacuous (082f19f, 014ee89). -->

## What to build

The rule "a complete list replaces the earlier one of its key, an incomplete one only adds" is
written four times, with four keys and two orders:

- the repository, once per adapter: `crates/adapter-sqlite/src/lib.rs` (the comparison and
  `prune`) and `crates/adapter-memory/src/lib.rs`, each with its own copy of `key()` and `run()`;
- `mod-inventory`, by subject, run, and kind, in the order observed (`sighting.rs`, `output.rs`);
- `mod-topology`, by the reporting device, run, and protocol, ordered by `observed_at_ms`;
- `mod-topology`'s failure lists, by the whole subject, in the order stored.

Whether "latest" means the time observed or the order stored is decided for failure lists alone
(API-failures-are-complete-lists, *Latitude*, now API-lists-in-force-by-order). This ticket
first proposes an ADR through
`propose-adr` that decides it for every list. Then it moves the selection of the lists in force into
one function of `core-model` that the domain modules call. The two adapters keep their own
storage, held together by new contract cases.

The maintainer decided on 2026-12-23, answering the questions of the revision of 2026-12-23 (2):

- Item 6: the ADR takes the order stored for every list,
  as API-failures-are-complete-lists (now API-lists-in-force-by-order)
  already chose for failures. It needs no trust in the clocks of several collectors, and the
  repository decides it in its transaction. The order by `observed_at_ms` in `mod-topology` and
  the order observed in `mod-inventory` give way to it.
- Item 5: the ADR supersedes the wording of
  API-failures-are-complete-lists (now API-lists-in-force-by-order), clause 6 ("the latest
  stored list of that address", where the code keys silence by the whole subject), and its
  *Sources*, which still cite `Devices::find` and `unreadable_target`. No code changes for that
  wording; whatever the ADR leaves is corrected at the next normalization.
- Item 10: the backlog entries `an-incomplete-list-is-stored-again-each-run.md` and
  `a-subject-no-longer-asked-keeps-its-lists.md` are decided together with this ADR.

## Acceptance criteria

- [ ] Given the proposed ADR, when the maintainer accepts it, then it names the order stored as
      the order that decides "latest" for each list, supersedes the wording of
      API-failures-are-complete-lists (API-lists-in-force-by-order), clause 6, and its
      *Sources*, settles the two backlog
      entries or names why each stays, and the work below starts.
- [ ] Given two runs of one key whose lists interleave in one batch, when both repository
      adapters store it, then the contract tests of `core_app::repository_contract!` see the same
      lists in force in each.
- [ ] Given a case of `prune` with a complete list followed by an incomplete entry, when it runs
      in the contract tests, then both adapters keep the complete list (the memory adapter gains
      `prune` or the case names why it has none).
- [ ] Given `mod-inventory` and `mod-topology`, when they select the lists in force, then both
      call the one function, and `grep -rn "fn run\b\|fn is_kind" crates/mod-*/src` finds no copy.

## Read first

- Touches: `crates/core-model/src/`, `crates/mod-inventory/src/`, `crates/mod-topology/src/lib.rs`,
  `crates/adapter-memory/src/lib.rs`, `crates/adapter-sqlite/src/lib.rs`,
  `crates/core-app/src/contract.rs`
- ADRs: API-lists-in-force-by-order, ARC-derivers-read-their-earlier-results,
  API-sqlite-transaction-per-batch, ARC-ports-and-adapters.
- Conventions: "A rule about a device holds for the device, not for one report of it".
- Backlog: `docs/backlog/an-incomplete-list-is-stored-again-each-run.md` and
  `docs/backlog/a-subject-no-longer-asked-keeps-its-lists.md` touch the same rule.

## Blocked by

- None (can start immediately)

## Mode

with the human: it starts with a proposed ADR, which the maintainer accepts before the code changes
([NUC-decisions-are-proposed-then-accepted §4](../../adr/NUC-decisions-are-proposed-then-accepted.md)).
