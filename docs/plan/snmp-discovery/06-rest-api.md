# Ticket: REST API with role-bound tokens for devices, links, scopes, and corrections

## What to build

The inquiry port gets its REST adapter. An operator lists devices and links with filters and
pages, defines scopes, and sets a merge or a split by hand. Every request carries a
bearer token bound to one role: read lists, operate also defines scopes and corrects,
administer also manages tokens. The API forms the subject of each correction it writes as
`inventory.correction/1` states, from the identifiers and the devices of both sides, so that a
split of the same sides undoes a merge. An ADR records the HTTP framework and the token scheme
before the code. Starting a run comes with the run ticket.

The maintainer chose on 2026-12-22, for the ADR to record:

- axum on tokio;
- tokens of 256 random bits, shown once, stored only as their SHA-256 hash, one role each; the
  first administrator token comes from a command on the server;
- TLS with rustls built in. Without a certificate, the server listens on the loopback address
  only, so that no token crosses the network in clear text.

The ADR also decides with the maintainer how a listed link names its scope, as the review of
ticket 16 found. A device identifier and a placeholder's identifier are unique within a scope
only, and `Repository::links` lists a link without its scope. So either the listed link carries
its scope, as a device does, or a filter of links requires a scope.

## Acceptance criteria

- [ ] Given a scope with allowed ranges of more than 65,536 addresses, when an operator defines
      the scope, then it is refused with the size and the limit; the maintainer set the limit on
      2026-12-22, a /16 of IPv4 or a /112 of IPv6. The refusal of a run moved to ticket 10.
- [ ] Given stored devices and links, when a reader lists them with a filter and a page, then the
      response holds the matching page and the link states and evidence.
- [ ] Given a request without a token, or with an unknown or revoked token, then it is refused
      with 401.
- [ ] Given a reader's token, when it defines a scope or sets a merge or a split, then it is
      refused with 403.
- [ ] Given an operator's token, when it sets a merge and then a split of the same sides, in
      either order of the sides, then the two devices are listed apart again; the link set by
      hand moved to ticket 18.
- [ ] Given an administrator's token, when it creates a token of a role, then the secret of the
      token is shown once and stored only as a hash.
- [ ] No response and no log line holds a token's secret after its creation.

## Read first

- Touches: `crates/adapter-rest/`, `crates/core-app/`, `crates/core-model/`,
  `crates/adapter-memory/`, `crates/adapter-sqlite/`, `crates/app/`, `Cargo.toml`, `deny.toml`,
  `.gitleaks.toml`, `docs/adr/`, `docs/ARCHITECTURE.md`
- Glossary: Device, Link, Scope, Evidence.
- The golden path in `docs/ARCHITECTURE.md`; the spec's sections *API* and *Ports*.
- Seam: HTTP requests against the wired application with the SQLite repository.

## Blocked by

- docs/plan/snmp-discovery/02-sqlite-repository.md
- docs/plan/snmp-discovery/04-topology-neighbours.md
- docs/plan/snmp-discovery/15-fixed-device-ids.md
- docs/plan/snmp-discovery/16-topology-links-stored.md

## Mode

unattended —
- a test decides each criterion;
- the scope is one adapter and its wiring, and a wrong result costs one revert;
- it touches no credential code (the credential endpoints are their own ticket) and fits under
  the cap of two;
- a wrong answer shows in the HTTP tests; the role matrix of the criteria proves it right;
- stop: the ADR is written and waits for the maintainer before the code; past three failing
  attempts at one criterion, the session writes its state here and hands off.

## State

2026-12-23: the maintainer answered all nine questions as recommended: 1a, 2a, 3a, 4a, 5a, 6a, 7b,
8a, 9a. The maintainer accepts the text of `docs/adr/API-rest-on-axum-with-tokens.md`; its status
stays proposed on this branch, and the dispatcher flips it with the hand-off.

- 1a: the Repository and Inquiry ports list each link with its scope; a filter by an end without
  a scope matches in every scope.
- 2a, 3a: rustls on ring, through axum-server with `tls-rustls`.
- 4a: a token port of `core-app`, kept by `adapter-sqlite` in the same database and by
  `adapter-memory`.
- 5a: `define_scope` and `scopes` on the Repository port, in the same schema version; the core
  checks the size limit.
- 6a, 7b: the link set by hand moved to ticket 18, as `topology.correction/1`; removing a link by
  hand went to the backlog; the refusal of a run over 65,536 addresses moved to ticket 10.
- 8a: a secret is `scout_` and 43 base64url characters, found by a gitleaks rule of its own.
- 9a: `app` gains its binary now, with `token create <role>` on a database path.

Next: turn the criteria into failing HTTP tests against the wired application.
