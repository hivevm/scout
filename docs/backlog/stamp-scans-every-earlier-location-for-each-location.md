# Stamp scans every earlier location for each location

**Observed:** `stamp` gives each location a derivation stores the stamp of the latest location of
the same device in `before`, and finds it by a scan of all of `before` per location. Its cost
grows with the square of the locations. The load test does not show it, since its run 2 derives
nothing. The session that searched for the quadratic step of the first run of the load test
(ticket 01 of docs/plan/load-2026-12-30/) named it, and the maintainer had it recorded here.

A fix looks `before` up by device once per derivation.

**Where:** `stamp` in `crates/core-app/src/derive.rs`.
