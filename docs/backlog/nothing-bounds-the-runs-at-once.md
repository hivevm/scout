# Nothing bounds the runs at once

**Observed:** Each `POST /api/v1/runs` that an operator sends starts a thread of its own, and each
wave of a run spawns 32 workers, also for a wave of one job (ticket 10). Nothing bounds how many
runs go at once, and two runs of one scope may overlap. A worker that panics ends the driver of
its run, which then stays `running` with its target open for ever. The review of ticket 10 found
it (finding 12).

A fix bounds the runs at once, or refuses a second run of a scope while one runs, and has a
panic of a worker fail its job instead of the run.

**Where:** `Driver` and `drive` in `crates/app/src/run.rs`.
