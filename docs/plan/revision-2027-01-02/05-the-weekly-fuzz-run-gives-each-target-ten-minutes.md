# Ticket: The weekly fuzz run gives each target its ten minutes again

<!-- Filed on 2027-01-02 by the design revision of proto-snmp-on-the-async-snmp-release, on the
     maintainer's answer of that day, in place of the backlog entry
     the-weekly-fuzz-run-gives-sixteen-targets-less-than-ten-minutes-each.md, which is deleted
     (NUC-large-work-is-planned §8). Evidence: the scheduled run 53279295067 of
     `.github/workflows/fuzz.yml` on `main` at beb6f541, on 2027-01-02, failed. No target found an
     input that fails. Each of the 16 targets ran 487 seconds, and the workflow failed on its own
     guard: "16 targets got 487 seconds each, not the ten minutes of
     OPS-rust-toolchain-gated-by-nuc §11: raise FUZZ_BUDGET_SECONDS and timeout-minutes". It was
     the first run after vlans-aggregates-and-spanning-tree added six targets on 2026-12-31. The
     budget of 7,800 seconds holds 13 targets of ten minutes. `main` stays red each Saturday until
     this ticket lands. -->

## What to build

The weekly fuzz run gives each target the ten minutes of OPS-rust-toolchain-gated-by-nuc §11
again, with room for the targets already planned, and passes its own guard.

- `FUZZ_BUDGET_SECONDS` of the job `fuzz` holds ten minutes for each of 19 targets, 11,400
  seconds: the 16 of today and the three that ticket 11 of `ospf-and-bgp-neighbours` adds by
  clause 16 of API-routing-neighbours.
- `timeout-minutes` of the job rises with it, by the 20 minutes the job's comment gives the
  toolchain, the build of the targets, and the caches, to 210.
- The comment above `timeout-minutes` names the new budget, 190 minutes, and the comment at the
  head of the file names nineteen targets in place of thirteen.

The sum stays below the time GitHub lets one job run on a hosted runner; the session confirms
that limit from GitHub's documentation and cites it in the hand-off. The guard stays as it reads,
so a target beyond the 19 fails the run again and asks for the next raise. About 6 changed lines,
and the deletion of this file.

## Acceptance criteria

- [ ] Given `.github/workflows/fuzz.yml`, when `FUZZ_BUDGET_SECONDS` is divided by 19, then the
      share is at least 600 seconds, and `timeout-minutes` exceeds the budget in minutes by at
      least 20.
- [ ] Given the 16 targets that `cargo +<the pinned nightly> fuzz list --fuzz-dir crates/fuzz`
      lists, when the step *Run every target for its share of the budget* computes the share,
      then it gives 600, and the guard on a share under 600 does not fire; the hand-off shows the
      arithmetic.
- [ ] Given the branch, when `git diff --name-only <base>...HEAD` runs, then it lists
      `.github/workflows/fuzz.yml`, the deletion of this file, and at most a backlog entry in a
      commit of its own (NUC-large-work-is-planned §6 and §7), and `nuc gate` passes.
- [ ] Given the merge, when the next scheduled run of the workflow ends, then it passes, or fails
      only on an input that fails; the maintainer reads it, since no local test decides it.

`<base>` is the commit this ticket's branch was cut from.

## Read first

- Touches: `.github/workflows/fuzz.yml`, the job `fuzz` and its step that runs every target.
- OPS-rust-toolchain-gated-by-nuc, *Decision* clauses 10 and 11.
- API-routing-neighbours, clause 16; ticket 11 of `ospf-and-bgp-neighbours`, which adds the three
  targets.
- Commit 4a6e0ce2, which divides a fixed budget by the count of targets and fails a share under
  ten minutes.
- GitHub's usage limits of Actions, the time a job may run on a hosted runner.

## Blocked by

- None (can start immediately)

## Mode

with the human. No test in the tree decides that the workflow passes its guard on the host: only a
run of the workflow does, the scheduled one after the merge or one by hand, which leaves the
machine on the maintainer's instruction alone (NUC-main-only-via-pr §2). Stop: where the 19
targets of ten minutes, with the 20 minutes beside them, would pass the time GitHub lets one job
run, the session hands off with the numbers and changes nothing, since a split of the run into
several jobs is a change of the workflow that the maintainer decides.
