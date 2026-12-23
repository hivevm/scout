# The runs live in memory, and a finished run is never dropped

**Observed:** The runner keeps each run in memory while the server runs (ticket 10). A finished
run drops what it planned from and keeps its status, but no run is ever removed, so a server that
starts runs often grows by one status per run until it restarts. After a restart,
`GET /api/v1/runs/{id}` answers 404 for a run the server accepted with 202; a run in progress then
never completes, and what it observed stays stored. No route lists the runs, so an operator learns
of a run only from the answer that started it. The review of ticket 10 found it (findings 3 and
15).

A fix decides how many finished runs, or for how long, the server keeps; whether a run's status
is stored with the database, so that it outlives a restart; and a route that lists the runs.

**Where:** `Runner` and `State` in `crates/core-app/src/run.rs`; the routes of the runs in
`crates/adapter-rest/src/routes.rs`.
