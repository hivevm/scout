# clippy.toml stands outside the toolchain ADR

**Observed:** revision ticket 10 of 2026-12-23b added a top-level `clippy.toml` that refuses
`std::env::temp_dir`. OPS-rust-toolchain-with-fuzzing names a floor of lints in clause 5, and its
*Enforcement* says `Cargo.toml` decides that clause. Its *Applies to* does not name `clippy.toml`,
so the binding ADRs sensor routes no later change of that file to the ADR. The test in
`crates/app/tests/lints.rs` cites the ADR for a method no clause names yet.

**Where:** the next supersession or normalization of OPS-rust-toolchain-with-fuzzing names
`clippy.toml` in *Applies to*, and the disallowed method beside clause 5. Found by the full review
of that ticket (lesser finding 3).
