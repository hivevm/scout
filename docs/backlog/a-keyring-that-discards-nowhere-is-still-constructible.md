# A keyring that discards nowhere is still constructible

**Observed:** `Keyring::open` of `core-app` takes an `Option<Arc<Gate>>`. Since the application
opens one way (ticket 02 of the design revision of 2026-12-23 (3)), `app` always passes `Some`,
and `None` stands only in tests: the contract of `core-app`, a test of `adapter-sqlite`, and a test
of `app`. A keyring that discards nowhere, the state clause 13 of SEC-credentials-sealed-in-sqlite
rules out, is still built below `app`. The review of ticket 02 found it.

A fix makes the gate a parameter that is not optional, and the tests pass a gate of their own. It
changes the keyring, credential code under DEV-agent-harness-of-three clause 11, so it is worked
with the maintainer.

**Where:** `Keyring::open` in `crates/core-app/src/credential.rs`; its callers in
`crates/core-app/src/contract.rs`, `crates/adapter-sqlite/tests/sqlite.rs`, and
`crates/app/tests/key.rs`.
