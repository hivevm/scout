# Ticket: The name of a scope and of a token is a type that keeps its rule

<!-- Filed by the design revision of 2026-12-23 (2). A concept spread over several files: a
     primitive where a checked type was due. Evidence: lesser finding 7 of the first review of
     ticket 06 of `snmp-discovery` (3ae4d71), then problem C of its second review, the same rule
     missed for the scope of a correction (fdbb653). -->

## What to build

The rule of a name, 1 to 64 letters, digits, `.`, `_`, or `-`, is `core_app::is_valid_name` in a
port file, and each caller remembers it: `Core::define_scope` (`core.rs`), `create_token`
(`adapter-rest/src/secret.rs`), and the scope of a correction (`adapter-rest/src/json.rs`, which
borrows `DefineError::InvalidName` for its message). The message is written twice (`error.rs`,
`secret.rs`). `core_model::Scope` holds its name as a `String`.

A type of `core-model`, one for a scope's name and one for a token's or one shared, checks the rule
in its constructor. `Scope`, the token port, and the parse of a correction take it. The convention
"A name with a rule is a type that keeps it" states why.

Whether the observation intake holds an observation's scope to this rule is not this ticket's: the
backlog entry `an-observation-s-scope-is-not-checked-at-the-intake.md` keeps that decision for the
maintainer.

## Acceptance criteria

- [ ] Given a scope, a token, or a correction whose name breaks the rule, when the REST API
      receives it, then it answers as it does today (the tests of `crates/app/tests/rest.rs` stay
      green unchanged).
- [ ] Given the crates, when `grep -rn "is_valid_name" crates/*/src` runs, then it finds the
      constructor alone.
- [ ] Given the message of a name that breaks the rule, when the tree is searched for it, then it
      stands once.

## Read first

- Touches: `crates/core-model/src/scope.rs`, `crates/core-app/src/ports.rs`,
  `crates/core-app/src/core.rs`, `crates/core-app/src/error.rs`, `crates/core-app/src/token.rs`,
  `crates/adapter-rest/src/secret.rs`, `crates/adapter-rest/src/json.rs`,
  `crates/adapter-memory/src/lib.rs`, `crates/adapter-sqlite/src/settings.rs`
- ADRs: API-rest-on-axum-with-tokens (its clause 13 and the name rule), ARC-ports-and-adapters,
  ARC-protobuf-schemas.
- Conventions: "A name with a rule is a type that keeps it".

## Blocked by

- None (can start immediately)

## Mode

with the human: it changes the signatures of the token port and of `Scope`, which the reviewer
weighs against API-rest-on-axum-with-tokens.
