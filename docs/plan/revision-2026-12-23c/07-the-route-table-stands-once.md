# Ticket: The routes of the API and their roles stand in one table

<!-- Filed by the design revision of 2026-12-23 (3). A statement written a second time, already
     false. Evidence: the module doc of `crates/adapter-rest/src/routes.rs` lacks the two routes
     of runs that ticket 10 of snmp-discovery (#31) added to `ROUTES`, the class of finding
     "A rule changes everywhere it is stated" names as the reviews' most frequent. -->

## What to build

The module doc of `crates/adapter-rest/src/routes.rs` repeats, as a table, each route and its
role, which `ROUTES` in the same file decides. The table lacks `GET /api/v1/runs/{id}` (read)
and `POST /api/v1/runs` (operate).

The roles stand once: either the module doc points to `ROUTES` and keeps no table, or a test
fails where the table and `ROUTES` differ. The session takes the first unless a reader of the
doc needs the table, and says which in the hand-off.

## Acceptance criteria

- [ ] Given `crates/adapter-rest/src/routes.rs`, when a route is added to `ROUTES` alone, then no
      sentence of the module doc is false, or a test fails.
- [ ] Given `each_role_is_refused_with_403_above_it_and_passes_its_own`, when it runs, then it
      passes unchanged.

## Read first

- Touches: `crates/adapter-rest/src/routes.rs`
- ADRs: API-rest-on-axum-with-tokens (clauses 7 and 8).
- Conventions: "A rule changes everywhere it is stated".

## Blocked by

- None (can start immediately)

## Mode

unattended: a doc comment, or a test that reads it, and no handler, role, token, or credential
code. The stop: a criterion that asks to change a role or a handler.
