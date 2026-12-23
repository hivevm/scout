# Ticket: The name of a scope and of a token is a type that keeps its rule

<!-- Filed by the design revision of 2026-12-23 (2). A concept spread over several files: a
     primitive where a checked type was due. Evidence: lesser finding 7 of the first review of
     ticket 06 of `snmp-discovery` (3ae4d71), then problem C of its second review, the same rule
     missed for the scope of a correction (fdbb653). -->

## What to build

`core_model::Name` keeps the rule of a name, 1 to 64 letters, digits, `.`, `_`, or `-`, in its
constructor. `Scope` and the parse of a scope, a correction, and a link hold it; that part
landed (see *Where it stands*). The token port does not take it yet: `Token::name` is a
`String`, `create_token` checks the name with `Name::new` and drops the result, and
`revoke_token` and `delete_token` take `&str`.

The token port takes the `Name`. The convention "A name with a rule is a type that keeps it"
states why.

Whether the observation intake holds an observation's scope to this rule is not this ticket's:
the backlog entry `an-observation-s-scope-is-not-checked-at-the-intake.md` keeps it. The
maintainer decided on 2026-12-23 (revision questions, item 10) that it becomes a ticket once
the checked type exists. It exists, so that ticket does not wait for this remainder.

API-rest-on-axum-with-tokens, clause 6, says the store must refuse a revoked token. The token
port returns it marked revoked, and the adapter refuses it with 401, as clause 8 asks. The
maintainer decided on 2026-12-23 (revision questions, item 3): no code change, and clause 6 is
reworded at the next normalization ("must keep it, marked revoked"). This ticket keeps the
port's behaviour.

## Acceptance criteria

- [ ] Given `core_app::Token`, when its `name` is read, then it is a `core_model::Name`, and
      `create_token` stores the `Name` it built.
- [ ] Given a token whose name breaks the rule, when the REST API or `token create` receives
      it, then it answers as it does today (the tests of `crates/app/tests/rest.rs` stay green
      unchanged).
- [ ] Given a stored token whose name breaks the rule, when the SQLite store reads it, then it
      refuses the row as it refuses a hash not 32 bytes, and a test reaches that.
- [ ] Given a path name that breaks the rule, when a token is revoked or deleted by it, then
      the API answers 404 as it does today.

## Read first

- Touches: `crates/core-app/src/token.rs`, `crates/adapter-rest/src/secret.rs`,
  `crates/adapter-rest/src/routes.rs`, `crates/adapter-memory/src/lib.rs`,
  `crates/adapter-sqlite/src/settings.rs`
- ADRs: API-rest-on-axum-with-tokens (its clauses 6 and 8); DEV-agent-harness-of-three (its
  clause 11); ARC-ports-and-adapters.
- Conventions: "A name with a rule is a type that keeps it".

## Blocked by

- None (can start immediately)

## Mode

with the human, attended (DEV-agent-harness-of-three §11): it changes the signatures of the
token port, and it adds a check of the stored name to the lookup of a token by its hash.

## Where it stands (2026-12-23, worker session)

Landed on this branch: `core_model::Name`, whose constructor alone keeps the rule, and
`core_model::InvalidName`, whose `Display` is the one message of the rule. `Scope` holds a `Name`,
so `Core::define_scope` no longer checks it and `DefineError::InvalidName` is gone; the REST parse
of a scope, a correction, and a link builds the `Name` (message "a scope's name …" as before); the
SQLite store fails the listing of a stored scope whose name breaks the rule, with a test.
`create_token` and the keyring check a token's and a credential's name through `Name::new` in the
place they checked it before. The three acceptance criteria the ticket was filed with hold; the
ones above are of the remainder.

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
