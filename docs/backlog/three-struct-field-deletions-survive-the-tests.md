# Three struct-field deletions survive the tests

**Observed:** The runs of cargo-mutants 27.1.0 for ticket 02 of revision-2026-12-28 also tested
the struct-field deletions of each file, since `--re` does not filter them in that release. Three
of them survive, at the head too: with the field's line deleted by hand, `cargo test --workspace`
stays green.

- `delete field subjects` in `Rules::new_group`, `crates/mod-inventory/src/identity.rs`;
- `delete field last_ms` in `read`, `crates/mod-inventory/src/sighting.rs`;
- `delete field payload` in `store`, `crates/adapter-sqlite/src/lib.rs`.

Whether each is an equivalent mutant was not judged. The review of that ticket found them on
2026-12-28, in these three files only; `output.rs` and the two `forwarding.rs` were not looked at.

**Proposed:** for each, a test that tells the field apart, or a sentence that names it equivalent
and why, as `docs/CONVENTIONS.md` asks of a survivor. The mutants sensor reaches them only where a
change touches the file.
