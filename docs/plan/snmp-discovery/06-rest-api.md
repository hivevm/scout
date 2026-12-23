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

## State

2026-12-23: stopped at the ADR, as the *Mode* says. No production code is written.

- Proposed: `docs/adr/API-rest-on-axum-with-tokens.md`, in commit 62a85eb, which waits for the
  maintainer. It records the choices of 2026-12-22. Its *Decision* follows the recommendations
  below, and the answers revise it before the code.
- The tree lacks four things the ticket assumes: a store of scopes, a store of tokens, a form of a
  link set by hand, and the paths those touch in *Read first*. Questions 4 to 7 take them up.

Questions for the maintainer, one batch. Each names the alternatives and the recommendation; the
ADR's *Context* gives the reasons.

1. **How a listed link names its scope** (review of ticket 16): (a) the port lists each link with
   its scope, and a filter by an end without a scope matches in every scope; (b) a filter by an
   end requires a scope; (c) both. Recommended: (a).
2. **The crypto provider of rustls:** (a) ring, default features off; (b) aws-lc-rs, the default,
   which needs the OpenSSL license in `deny.toml`; (c) RustCrypto's provider, not ready for
   production. Recommended: (a).
3. **How TLS joins axum:** (a) axum-server with `tls-rustls`; (b) tokio-rustls with an accept
   loop of our own. Recommended: (a).
4. **Where tokens are stored:** (a) a token port of `core-app`, kept by `adapter-sqlite` in the
   same database and by `adapter-memory`; (b) a file of its own. Recommended: (a).
5. **Where scopes are stored:** (a) `define_scope` and `scopes` on the Repository port, in the
   same schema version, keyed by name, the size limit checked in the core; (b) scopes as
   observations; (c) scopes in the configuration file. Recommended: (a).
6. **How a link is set by hand:** (a) a new kind `topology.correction/1` that `mod-topology` reads
   and keeps over the derivation, marked as set by hand; (b) the store keeps manual links beside
   the derived ones. Recommended: (a), removing a link by hand to the backlog.
7. **How the ticket is cut:** (a) ticket 06 keeps all and widens its *Touches*; (b) a new ticket
   takes the link set by hand, and the refusal of a run over 65,536 addresses moves to ticket 10.
   Recommended: (b).
8. **The form of a token's secret:** (a) `scout_` and 43 base64url characters, found by a gitleaks
   rule of its own; (b) 64 hexadecimal characters. Recommended: (a).
9. **The first administrator token:** (a) `app` gains its binary now with `token create <role>`
   on a database path; (b) a function of `app` now, the command with ticket 10. Recommended: (a).

Next session: once the ADR is accepted, or revised by the answers, cut the ticket as question 7
decides, then turn the criteria into failing HTTP tests against the wired application.
