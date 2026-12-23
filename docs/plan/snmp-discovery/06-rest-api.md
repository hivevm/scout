# Ticket: REST API with role-bound tokens for devices, links, scopes, and corrections

## What to build

The inquiry port gets its REST adapter. An operator lists devices and links with filters and
pages, defines scopes, and sets a link, a merge, or a split by hand. Every request carries a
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

- [ ] Given a scope with an allowed range, or a run with a start range, of more than 65,536
      addresses, when an operator defines the scope or starts the run, then it is refused with the
      size and the limit; the maintainer set the limit on 2026-12-22, a /16 of IPv4 or a /112 of
      IPv6.
- [ ] Given stored devices and links, when a reader lists them with a filter and a page, then the
      response holds the matching page and the link states and evidence.
- [ ] Given a request without a token, or with an unknown or revoked token, then it is refused
      with 401.
- [ ] Given a reader's token, when it defines a scope or corrects a link, then it is refused with
      403.
- [ ] Given an operator's token, when it sets a link by hand, then the link is listed as set by
      hand and survives a later derivation.
- [ ] Given an administrator's token, when it creates a token of a role, then the secret of the
      token is shown once and stored only as a hash.
- [ ] No response and no log line holds a token's secret after its creation.

## Read first

- Touches: `crates/adapter-rest/`, `crates/core-app/`, `crates/app/`, `Cargo.toml`, `deny.toml`,
  `docs/adr/`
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
