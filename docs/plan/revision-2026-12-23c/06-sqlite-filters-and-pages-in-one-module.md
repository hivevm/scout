# Ticket: The SQLite adapter builds its filters and pages in one module of their own

<!-- Filed by the design revision of 2026-12-23 (3). A concept spread over several files, and
     logic written a second time. Evidence: lesser finding 5 of the review of ticket 02 of
     revision-2026-12-23b (#27), on `matches` and `paged` left in `topology.rs` though devices and
     observations use them. -->

## What to build

`crates/adapter-sqlite/src/topology.rs` holds `matches` and `paged`, the builders of a filter and
a page, which `lib.rs` calls for the devices and the observations too. The count of a listing
and its page are run in two places by the same steps, the count cut out of the page's values by
hand: `devices` in `lib.rs` and `links` in `topology.rs`.

- The builders of a filter and a page, and one function that runs a count and its page, stand in
  a module of their own, which `lib.rs` and `topology.rs` call.

No query, no schema, and no result changes.

## Acceptance criteria

- [ ] Given `crates/adapter-sqlite/src/`, when it is read, then `matches` and `paged` stand in a
      module that names neither devices nor links, and a count with its page is run in one place.
- [ ] Given the plan tests of the filters (schema version 6), when they run, then they pass,
      their assertions unchanged; only the path of a moved function changes.
- [ ] Given the suites of `adapter-sqlite` and `app`, when they run, then they pass unchanged.

## Read first

- Touches: `crates/adapter-sqlite/src/lib.rs`, `crates/adapter-sqlite/src/topology.rs`, a new
  module under `crates/adapter-sqlite/src/`
- ADRs: API-sqlite-transaction-per-batch, ARC-topology-derives-after-the-inventory.

## Blocked by

- None (can start immediately)

## Mode

unattended. The conditions of NUC-large-work-is-planned §10:

- Tests decide the criteria: the plan tests of the filters and the suites of `adapter-sqlite` and
  `app`.
- The scope is isolated: three functions move, and no query, schema, or result changes. A wrong
  result costs one revert of the pull request.
- It touches no function of clause 11: `credentials.rs`, `settings.rs`, and the implementations of
  the token port and the credential store in `lib.rs` stay as they are. From its claim it counts
  as one of the three open tickets of clause 9.
- A wrong result shows as a test that fails or as a diff of a statement's text. A revert undoes
  it. `scripts/check-all.sh` green proves it right.
- The stop: a test that fails after a move, twice, or a criterion that asks to touch
  `credentials.rs`, `settings.rs`, the migrations, or those implementations in `lib.rs`.
