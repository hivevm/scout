# Ticket: The operator sets the retention of moves and lists locations and moves through the API

<!-- Cut from docs/plan/endpoints-from-mac-and-arp-tables/spec.md on 2026-12-27. Points 4 and 12
     of the maintainer's answers; the maintainer decided question 6 of step 2.1 on 2026-12-27 by
     its recommendation a. Every value here is a documentation value. -->

## What to build

`scout serve` reads `move_retention_days`, default 90, and hands it to the prune. The REST API
lists the locations and the moves by a scope, a device, and a page, for each role.

- The setting in the file `serve` reads, within the bounds `retention_days` allows
  (ARC-moves-kept-by-the-topology §7); `Config` carries it, and `app` passes it to each prune in
  place of ticket 13's 90 days.
- The inquiry lists locations and moves, through the Repository port of ticket 07.
- The REST adapter serves `GET /api/v1/locations` and `GET /api/v1/moves`, each with the query
  parameters `scope`, `device`, and the page parameters of the links, for read, operate, and
  administer (clause 9).
- The module doc of `serve.rs`, the README's run section where it names the settings, and the
  entries of `adapter-rest` and `app` in `docs/ARCHITECTURE.md` name the setting and the routes.

## Acceptance criteria

- [ ] Given a configuration with `move_retention_days = 30`, when `serve` reads it, then the
      prune after a run deletes the moves older than 30 days; a value of 0, or one over the
      largest value `retention_days` may take, is refused with its name and the bounds:
      `move_retention_days_is_read_and_a_value_out_of_bounds_is_refused` of
      `crates/app/tests/serve.rs`.
- [ ] Given no such line, then the retention is 90 days:
      `move_retention_days_defaults_to_90` of the same file.
- [ ] Given a run that moved an endpoint, when a read token lists `GET /api/v1/moves?scope=lab`,
      then it gets the move with its device, both locations, its time, and its evidence; the same
      for operate and administer; a request without a token gets 401:
      `each_role_lists_the_locations_and_moves_of_a_scope` of `crates/app/tests/rest.rs`.
- [ ] Given `GET /api/v1/locations?device=<endpoint>`, then only that endpoint's latest location:
      `the_locations_are_filtered_by_a_device` of the same file.
- [ ] Given each new test, the line above it cites `Verifies: ARC-moves-kept-by-the-topology G-7
      G-16`, and the tests of roles cite Q-7 too.
- [ ] Given the change, `git diff <base>...HEAD -- crates/*/tests/ | grep -c '^-[^-]'` counts
      0, `git diff --stat <base>...HEAD -- docs/adr/ docs/SPECIFICATION.md schema/
      crates/core-model/src/credential.rs` shows nothing, and `nuc gate` passes.

`<base>` is the commit this ticket's branch was cut from: the head of the branch it starts from,
not `origin/main`. That branch is the spec's `feat/` branch, cut from `main` once this plan is on
`main`.

## Read first

- Touches: `crates/app/src/serve.rs`, `crates/app/src/lib.rs`, `crates/core-app/src/` (the
  inquiry), `crates/adapter-rest/src/routes.rs`, `crates/adapter-rest/src/json.rs`,
  `crates/app/tests/serve.rs`, `crates/app/tests/rest.rs`, `README.md` where it names the
  settings, `docs/ARCHITECTURE.md`.
- `docs/adr/ARC-moves-kept-by-the-topology.md` clauses 7, 9;
  `docs/adr/API-rest-on-axum-with-tokens.md`
  clause 7 and its route table.
- The golden path: `retention_days` in `serve.rs` and its test, and how `app` passes it to the
  prune; the link list with its filter and page in `routes.rs` and `rest.rs`.
- The seam: the binary through `serve.rs`; HTTP requests in `rest.rs`.

## Blocked by

- docs/plan/endpoints-from-mac-and-arp-tables/07-an-endpoint-s-move-is-recorded-with-its-time.md
- docs/plan/endpoints-from-mac-and-arp-tables/13-the-prune-deletes-old-moves-and-left-locations.md

## Mode

unattended. The conditions of NUC-large-work-is-planned §10, each answered:

- Tests decide criteria 1 to 5, a search and `nuc gate` the last.
- The scope is one setting and two read routes. A wrong result costs one revert.
- It changes no ADR and not the specification. The routes return no credential, and the ticket
  stores, encrypts, decrypts, assigns, or hands out none (clauses 1, 11 of
  DEV-agent-harness-of-three).
  One open ticket, worked in sequence.
- A wrong result shows as a route a role cannot reach, a refused valid setting, or an existing REST
  test failing. Criteria 1 and 3, seen to fail before the change, prove it right.
- Stop: the session writes what it found into this ticket and hands off where the maintainer sent
  ARC-moves-kept-by-the-topology back or superseded it, or its text changed since the plan landed on
  `main` other than by its flip to accepted, where a route needs a role the ADR does not name, or
  where `nuc gate` is still red after three attempts at one cause.
