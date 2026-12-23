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
backlog entry `an-observation-s-scope-is-not-checked-at-the-intake.md` keeps it. The maintainer
decided on 2026-12-23 (revision questions, item 10) that it becomes a ticket once this one lands:
the intake then takes the checked type, and refuses an undefined scope with the same rule as a
correction.

API-rest-on-axum-with-tokens, clause 6, says the store must refuse a revoked token. The token port
returns it marked revoked, and the adapter refuses it with 401, as clause 8 asks. The maintainer
decided on 2026-12-23 (revision questions, item 3): no code change, and clause 6 is reworded at the
next normalization ("must keep it, marked revoked"). This ticket keeps the port's behaviour.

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
- ADRs: API-rest-on-axum-with-tokens (its clause 13); the name rule in the doc of `is_valid_name`;
  ARC-ports-and-adapters,
  ARC-protobuf-schemas.
- Conventions: "A name with a rule is a type that keeps it".

## Blocked by

- None (can start immediately)

## Mode

with the human: it changes the signatures of the token port and of `Scope`, which the reviewer
weighs against API-rest-on-axum-with-tokens.

## Where it stands (2026-12-23, worker session)

Landed on this branch: `core_model::Name`, whose constructor alone keeps the rule, and
`core_model::InvalidName`, whose `Display` is the one message of the rule. `Scope` holds a `Name`,
so `Core::define_scope` no longer checks it and `DefineError::InvalidName` is gone; the REST parse
of a scope, a correction, and a link builds the `Name` (message "a scope's name …" as before); the
SQLite store fails the listing of a stored scope whose name breaks the rule, with a test.
`create_token` and the keyring check a token's and a credential's name through `Name::new` in the
place they checked it before. All three acceptance criteria hold.

**Stopped at the hard limit (DEV-agent-harness-of-three §11):** the token port does not take the
`Name` yet; `Token::name` stays a `String`, and `revoke_token` and `delete_token` keep `&str`.
Making `Token::name` a `Name` changes the type in signatures, which is allowed, but the SQLite
token store (`adapter-sqlite/src/settings.rs`, `into_token`) then has to build a `Name` from the
stored row, a new check in the lookup of a token by its hash: a stored name that breaks the rule
would fail the authentication of that token with 500 where it succeeds today. The dispatcher's
limit forbids changing how a token is looked up or checked. What is left for the maintainer:

- `Token::name: Name` in `core-app/src/token.rs`, `create_token` taking or building the `Name`;
- `into_token` of `adapter-sqlite/src/settings.rs` refusing a stored name that breaks the rule
  (like its refusal of a hash not 32 bytes or an unknown role), with a test that reaches it;
- whether `revoke_token` and `delete_token` take `&Name`, the routes answering 404 for a path
  name that breaks the rule, as they do today.
