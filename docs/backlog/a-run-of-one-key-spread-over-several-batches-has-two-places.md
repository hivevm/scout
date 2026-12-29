# A run of one key spread over several batches has two places

**Observed:** API-subject-data-ends-after-absence places a list by its first observation. The domain
(`core_model::lists::in_force`) groups by key and run across all stored observations, so a run
spread over several batches has its place at its first batch. The repository (`to_store` in
`crates/core-app/src/lists.rs`, and the condition of `in_force` and `prune` in
`crates/adapter-sqlite/src/lib.rs`) places a list by the batch it compares, so the same run has
its place at its last batch. Two cases reach it:

- a source that names no run sends every batch as run `""`, so all its lists of a key are one run;
- a run named again after another run's list of the same key.

In both, the domain and the repository disagree on the list in force until pruning, and pruning
then changes what the domain derives. The collector sends each run of a key in one batch, so it
does neither; a source at the intake can. The session of ticket 01 of the revision of 2026-12-23
(2) named it under its doubts, and its review widened it. Neither ran it.
Since ticket 03 of the revision of 2026-12-25 the server prunes after each run, so the
disagreement no longer waits for a call of `App::prune`.

Two candidates: the intake refuses a batch that names a run of a key stored before, or the run
gains an identifier of the batch where the source names none.

**Where:** `crates/core-model/src/lists.rs`; `to_store` in `crates/core-app/src/lists.rs`;
`in_force` and `prune` in `crates/adapter-sqlite/src/lib.rs`; the `ObservationIntake` port of
`crates/core-app/`.
