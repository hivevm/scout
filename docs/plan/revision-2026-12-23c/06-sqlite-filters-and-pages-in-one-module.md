# Ticket: The SQLite adapter builds its filters and pages in one module of their own

<!-- Filed by the design revision of 2026-12-23 (3). A concept spread over several files, and
     logic written a second time. Evidence: lesser finding 5 of the review of ticket 02 of
     revision-2026-12-23b (#27), on `matches` and `paged` left in `topology.rs` though devices and
     observations use them. -->

## What to build

`crates/adapter-sqlite/src/topology.rs` holds `matches` and `paged`, the builders of a filter and
a page, which `lib.rs` calls for the devices and the observations too. The count of a listing
and its page are run in two places by the same steps, the count cut out of the page's values by
hand: `devices` in `lib.rs` and `links` in `topology.rs`. `lib.rs` has grown to about 1,070
lines that hold the schema and its migrations, the batch, the observations and their lists, the
stored shapes of the devices, and the listings.

- The builders of a filter and a page, and one function that runs a count and its page, stand in
  a module of their own, which `lib.rs` and `topology.rs` call.
- The stored shapes of the devices and their listing move out of `lib.rs` into a module of the
  devices, as `topology.rs` is of the links.

No query, no schema, and no result changes.

## Acceptance criteria

- [ ] Given `crates/adapter-sqlite/src/`, when it is read, then `matches` and `paged` stand in a
      module that names neither devices nor links, and a count with its page is run in one place.
- [ ] Given the plan tests of the filters (schema version 6), when they run, then they pass
      unchanged.
- [ ] Given the suites of `adapter-sqlite` and `app`, when they run, then they pass unchanged.

## Read first

- Touches: `crates/adapter-sqlite/src/lib.rs`, `crates/adapter-sqlite/src/topology.rs`, a new
  module under `crates/adapter-sqlite/src/`
- ADRs: API-sqlite-transaction-per-batch, ARC-topology-derives-after-the-inventory.

## Blocked by

- None (can start immediately)

## Mode

unattended: the change moves listing code and leaves `credentials.rs`, the token functions, and
the store of a batch untouched. The stop: a test that fails after a move, twice, or a criterion
that asks to touch `crates/adapter-sqlite/src/credentials.rs` or `settings.rs`.
