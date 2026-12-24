# Ticket: The REST adapter maps an error to its response in one place

<!-- Filed by the design revision of 2026-12-23 (2). Logic written a second time. Evidence:
     must-fix 5 of the first review of ticket 06 of `snmp-discovery`, a 500 that named its cause
     (6aeec12); its re-review found the path of `TokenError::Store` untested (a50f28e). -->

## What to build

`crates/adapter-rest/src/routes.rs` turns `StoreError` and `QueryError` into a response through
`From`, but matches `DefineError`, `IntakeError`, and `TokenError` inline in each handler.
`TokenError::Random` and `TokenError::Store` still carry their cause in `Display`
(`secret.rs`). Each error of a port gets one `From` into the failure response, so that every 500
answers "the server failed" by construction, and each handler uses `?`.

## Acceptance criteria

- [ ] Given each port error that ends in 500, when the stub of `crates/adapter-rest/tests/` makes
      the port fail, then the body is "the server failed" and holds no word of the cause.
- [ ] Given the handlers, when `routes.rs` is read, then no handler matches an error of a port to a
      status inline.
- [ ] Given the tests of `crates/app/tests/rest.rs`, when they run, then they pass unchanged.

## Read first

- Touches: `crates/adapter-rest/src/routes.rs`, `crates/adapter-rest/src/secret.rs`,
  `crates/adapter-rest/tests/failure.rs`
- ADRs: API-rest-on-axum-with-tokens.
- Sensor: the mutants sensor (OPS-mutants-on-the-diff) reports each arm no test reaches.

## Blocked by

- docs/plan/revision-2026-12-23b/03-names-as-types.md (the errors it maps)

## Mode

with the human: the adapter serves tokens, and DEV-agent-harness-of-three keeps the review of
security code with the maintainer.
