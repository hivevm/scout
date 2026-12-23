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

- [ ] Given a test that calls `std::env::temp_dir`, when `scripts/check-build.sh` runs, then clippy
      fails and names the reason.
- [ ] Given the workspace as it stands, when the checks run, then they pass.

## Read first

- Touches: `clippy.toml` (new), `Cargo.toml` (`[workspace.lints]`)
- ADRs: OPS-rust-toolchain.

## Blocked by

- None (can start immediately)

## Mode

unattended, which the maintainer confirmed on 2026-12-23 (revision questions, item 9), as
[NUC-large-work-is-planned §10](../../adr/NUC-large-work-is-planned.md) allows:

- The first criterion is shown by a deliberate call that fails clippy, then removed.
- The scope is the lint configuration, and a wrong result costs one revert.
- It touches no ADR, no credential code, and nothing DEV-agent-harness-of-three keeps with the
  human.
- A wrong result shows as a red build check; the review proves it right.
- Stop: after two red runs on the same cause, the session writes its state here and hands off.
