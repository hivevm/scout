# No test holds that a merge by hand waiting for its other side outlasts pruning

**Observed:** Since ticket 04 of triage-2026-12-27d, a merge by hand whose other side no device
holds yet joins the devices of the first side. Once a device comes to hold the other side, it joins
them in the next derivation
(`a_stored_merge_by_hand_joins_the_device_of_its_other_side_once_it_appears` in
`crates/mod-inventory/tests/identity.rs:2349`). That other side may appear long after the
correction was stored, past the retention. The text of
[API-derive-per-wave §8](../adr/API-derive-per-wave.md) keeps the correction: pruning must keep
the latest stored state of each subject and kind in each scope, however old. The REST adapter
stores a correction as a complete list of one (`crates/adapter-rest/src/correction.rs:74-78`), so
it is the last complete list of its key, and the query of `prune` keeps it
(`crates/adapter-sqlite/src/lib.rs:268-286`). No test holds this for a correction:

- `pruning_keeps_the_lists_in_force` of `crates/core-app/src/contract.rs:978` stores lists of
  components alone;
- the pruning tests of `crates/adapter-sqlite/tests/sqlite.rs` (`:159`, `:179`, `:293`, `:416`,
  `:444`) store reachability facts, lists, and results, and no correction;
- the pruning tests of `crates/app/tests/sqlite.rs` (`:89`, `:182`, `:313`, `:353`, `:393`) store
  reachability facts and answers of a device, and no correction;
- the tests of ticket 04 run in `mod-inventory` on the observations they hand it, and no
  repository prunes them.

A change of the query, or of how a correction is stored, could drop a merge that still waits, and
every test would stay green. The review of ticket 04 left it open by name (*Could not confirm*,
pruning; *Could not verify*, its first point).

`adapter-memory` does not prune. `MemoryRepository` has no `prune`, and its contract runs without
`prune:` (`crates/adapter-memory/tests/repository.rs:8`), so it keeps every correction and has
nothing to hold. The contract's cases of pruning run against `adapter-sqlite` alone
(`crates/adapter-sqlite/tests/repository.rs:47-51`).

A candidate: a test that stores a merge by hand whose other side no device holds, advances the
clock past the retention, prunes, then stores a sighting of the other side and derives. The two
devices are then one. It may stand in `crates/adapter-sqlite/tests/sqlite.rs`, beside
`append_and_derive`, or as a case of the `@pruning` list of `core_app::repository_contract!`, which
would hold it for every adapter that prunes.

**Where:** `prune` in `crates/adapter-sqlite/src/lib.rs`; the pruning tests of
`crates/adapter-sqlite/tests/sqlite.rs` and of `crates/core-app/src/contract.rs`.

Drafted: 2026-12-27
