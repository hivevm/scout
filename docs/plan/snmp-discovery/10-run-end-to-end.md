# Ticket: A run end to end, started and followed through the API

## What to build

The core runs a run: an operator starts it through the API for a scope; the core asks
`mod-discovery` for targets, dispatches jobs to the collector, takes the observations in, asks
`mod-discovery` again for the neighbours found, and derives inventory and topology when the jobs
are done. The run reports its progress and its failures. The `app` crate wires every adapter of
this spec into one binary.

The maintainer decided on 2026-12-23 (questions of the revision of 2026-12-23 (2), items 4 and
10):

- The refusal of another listen address (API-rest-on-axum-with-tokens, clause 4) sits today in
  `adapter_rest::Server::bind`, not in `app::Config`. When the binary gains its serve command
  here, this ticket shows the refusal at start through `app`.
- The bound of a scope's hop limit is decided with this ticket, the first to read it; a small
  ticket then makes the API refuse a value over it
  (`docs/backlog/a-scope-s-hop-limit-takes-any-number.md`).

The review of ticket 07 (2026-12-23, finding 1) leaves this ticket four duties of the credential
store:

- The run wires the collector through `App::open_with_dispatch`; `App::open` discards nothing.
- A job opens the credentials of its scope by `Keyring::for_scope` for each dispatch, not
  once for the run, and a replacement or deletion that commits while a job holds opened
  credentials must not leave them in a client opened after the discard.
- Each credential in `ScopeCredentials.unopened` is shown in the failures of the run, by its
  name and scope alone.
- A failure "the SNMP client did not open" is a fault of the server, not of the target; the
  run decides whether it stops or goes on (see the pull request of ticket 07, *Doubts*, lazy
  reopen).

## Acceptance criteria

- [ ] Given a scope over a range of simulated SNMP agents in the test process, two of them LLDP
      neighbours of each other and one an excluded address, when an operator starts a run, then
      the run completes, the excluded agent saw no request, and the API lists the devices and one
      confirmed link between the two.
- [ ] Given a neighbour reported in the allowed ranges but not in the swept range, then it is
      queried in the same run, once.
- [ ] Given a run in progress, when its status is fetched, then it names the targets done, open,
      and failed.
- [ ] Given a second run in which one agent is silent, then its links are stale and its device is
      kept.
- [ ] Given a reader's token, when it starts a run, then it is refused with 403.
- [ ] Given a run with a start range of more than 65,536 addresses, when an operator starts it,
      then it is refused with the size and the limit, a /16 of IPv4 or a /112 of IPv6; moved here
      from ticket 06 on 2026-12-23.
- [ ] The binary starts from a configuration file and serves the API.
- [ ] Given a configuration that names another listen address than the API's ADR allows, when the
      binary starts, then it refuses to start and says why.
- [ ] The hand-off names the bound of a scope's hop limit the maintainer decided, and the
      ticket filed for it.

## Read first

- Touches: `crates/core-app/`, `crates/app/`, `crates/adapter-rest/`, `crates/collector/`
- Glossary: Run, Job, Target, Scope, Collector, Stale.
- The spec's sections *Solution*, *Discovery*, and *Collector in process*.
- Seam: HTTP requests against the wired binary with simulated agents.

## Blocked by

- docs/plan/snmp-discovery/05-discovery-targets.md
- docs/plan/snmp-discovery/07-credential-store.md
- docs/plan/snmp-discovery/09-snmp-neighbours.md
- docs/plan/snmp-discovery/16-topology-links-stored.md
- docs/plan/snmp-discovery/17-failures-as-complete-lists.md

## Mode

unattended —
- a test decides each criterion;
- the scope is the core's run and the wiring, and a wrong result costs one revert;
- it calls the secrets port but changes no credential code, and it fits under the cap of two;
- a wrong run shows in the end-to-end tests, which prove it right;
- stop: past three failing attempts at one criterion, the session writes its state here and hands
  off.
