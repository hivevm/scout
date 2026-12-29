# Two readings of the derivation after a prune stand in no document

**Observed:** Clause 35 of
[API-subject-data-ends-after-absence](../adr/API-subject-data-ends-after-absence.md) says that
`app` derives each scope the prune marked, once the prune has committed. A derivation that fails
there leaves its scope marked, and `app` logs that failure as it logs a prune that failed. Ticket
01 of the plan `docs/plan/subject-data-lifetime/` implemented two readings of the clause. Round 1
of its review accepted both, but no document names them:

- `App::prune` returns a prune that failed as its error and does not log it. Only tests call
  it: the server prunes through the driver. `App::prune` logs only a derivation that fails after
  the prune. The run driver logs both a prune and a derivation that failed.
- `derive_every_marked` derives the marked scopes in the order of their names and stops at
  the first scope whose derivation fails. That scope and the marked scopes after it stay
  marked. A wave of a run of such a scope derives it, as does a batch that holds it, the next
  prune, or the next start. While the first scope fails again, the derivation after each later
  prune stops there again, and no prune derives the scopes after it. The clause asks for each
  scope the prune marked.

The ADR is accepted, so only a superseding ADR or a normalization can name the readings in the
ADR's own words.

Candidates, for an ADR to weigh:

- a superseding ADR, or the next normalization, names both readings as they stand;
- `derive_every_marked` derives every marked scope and returns the first failure after the last
  scope, and `App::prune` logs a prune that failed as the driver does;
- the architecture overview states both readings as known limits, where it describes the
  derivation after the prune.

**Where:** `App::prune` in `crates/app/src/lib.rs`; `After::run` in `crates/app/src/run.rs`;
`derive_every_marked` in `crates/core-app/src/core.rs`; the paragraph on the prune in
`docs/ARCHITECTURE.md`; clause 35 of
[API-subject-data-ends-after-absence](../adr/API-subject-data-ends-after-absence.md).
