# Derivation after of the load test does not hold the derivation of run 1

**Observed:** The line "derivation after (ms)" of the load test's report reads under 0.1 ms in
every run (0.034 and 0.025 ms for run 1 at 5,000 and 10,000 devices). The derivation of run 1
runs before its status reads completed (`Runner::next` → `derive_marked`), so it sits inside
"duration" of run 1, and the derivation after the prune finds nothing left to do. A reader of the
report takes the line for the cost of the derivation. Ticket 01 of docs/plan/load-2026-12-30/
found it.

**Where:** `scripts/load-test.sh` (the report and the line of the prune it reads);
`Runner::next` in `crates/core-app/src/run.rs`.
