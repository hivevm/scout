# Ticket: A scope's hop limit over its bound is refused

## What to build

A run follows at most `core_app::HOP_LIMIT_BOUND` neighbour steps, 16, whatever hop limit its
scope names; ticket 10 bounds it there. The definition of a scope still takes any `u32` and stores
it, so a scope may name a hop limit no run follows. The core refuses a scope whose hop limit lies
over the bound, and the API answers that refusal with 400, naming the hop limit and the bound.

Found by the review of ticket 06 (lesser finding 13); the maintainer decided on 2026-12-23 that
ticket 10 decides the bound and a small ticket then makes the API refuse a value over it. On
2026-12-23 the maintainer decided the bound: 16.

## Acceptance criteria

- [ ] Given a scope with a hop limit of 17, when an operator defines it, then it is refused with
      400, and the answer names 17 and the bound of 16.
- [ ] Given a scope with a hop limit of 16, when an operator defines it, then it is defined.
- [ ] A scope stored before with a hop limit over the bound still runs, bounded, as ticket 10 left
      it.

## Read first

- Touches: `crates/core-app/`, `crates/adapter-rest/`, `crates/app/tests/rest.rs`
- `ScopeDefinition::define_scope` in `crates/core-app/src/core.rs`; `parse_scope` in
  `crates/adapter-rest/src/json.rs`; `HOP_LIMIT_BOUND` in `crates/core-app/src/run.rs`.
- Seam: HTTP requests against the application wired by `app`.

## Blocked by

- docs/plan/snmp-discovery/10-run-end-to-end.md

## Mode

unattended —
- a test decides each criterion;
- the scope is one refusal of the core and its status code, and a wrong result costs one revert;
- stop: past three failing attempts at one criterion, the session writes its state here and hands
  off.
