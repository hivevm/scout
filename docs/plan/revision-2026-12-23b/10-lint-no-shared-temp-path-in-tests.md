# Ticket: A lint refuses a fixed path under the system's temporary directory

<!-- Filed by the design revision of 2026-12-23 (2). A mistake a check would have caught.
     Evidence: the review of ticket 06 of `snmp-discovery` found the TLS test writing its key to a
     predictable path under the temporary directory (f01f013). -->

## What to build

A new `clippy.toml` lists `std::env::temp_dir` among the `disallowed-methods`, with the reason
"use a `TempDir`". The lint `disallowed_methods` is on by default; `Cargo.toml` names it beside
`iter_over_hash_type` only if the build check does not already fail on it. A test then makes its
files in a `TempDir`, which no other process can predict or share.

## Acceptance criteria

- [ ] Given `clippy.toml`, when a test of `crates/app/tests/` reads it, then
      `disallowed-methods` lists `std::env::temp_dir` with its reason.
- [ ] Given a deliberate call of `std::env::temp_dir` in a test, when `scripts/check-build.sh`
      runs, then clippy fails and names the reason; the hand-off shows the output, and the
      call is removed.
- [ ] Given the workspace as it stands, when the checks run, then they pass.

## Read first

- Touches: `clippy.toml` (new), `Cargo.toml` (`[workspace.lints]`), a test of `crates/app/tests/`
- ADRs: OPS-rust-toolchain-with-fuzzing.

## Blocked by

- None (can start immediately)

## Mode

unattended, which the maintainer confirmed on 2026-12-23 (revision questions, item 9), as
[NUC-large-work-is-planned §10](../../adr/NUC-large-work-is-planned.md) allows:

- A test decides that the lint is configured; that clippy enforces it is shown once in the
  hand-off.
- The scope is the lint configuration, and a wrong result costs one revert.
- It touches no ADR, no credential code, and nothing DEV-agent-harness-of-three keeps with the
  human, and it is one ticket under that ADR's cap of three.
- A wrong result shows as a red build check; the review proves it right.
- Stop: after two red runs on the same cause, the session writes its state here and hands off.
