# Ticket: A run queries a routing neighbour's address in the allowed ranges

<!-- Cut from docs/plan/ospf-and-bgp-neighbours/spec.md on 2027-01-01. Decision 2 of the
     maintainer's answers of 2027-01-01: a run follows the address of an OSPF or BGP neighbour
     within the allowed ranges, as it follows a management address, never a router ID. It waits
     for ticket 09, the wording of G-2 the maintainer lands, since the specification wins over an
     ADR. Every value here is a documentation value. -->

## What to build

A run that queries a router also queries the routers the router names as OSPF or BGP neighbours,
where their addresses lie in the allowed ranges: in the same run, once, within the hop limit. It
names each address outside the ranges and does not query it. It never queries a router ID. This
implements API-routing-neighbours, clause 24:

- Discovery reads the observations of `routing.neighbor/1` of the run's targets beside the
  neighbour reports. Each is a report with the one address `address`, one hop beyond its reporter,
  by the same rules as a management address: the allowed ranges, the exclusions, the hop limit,
  one job per address, and the address that names no device named as not queried. A router is
  queried once per address its neighbours name (the ADR's *Consequences*).
- It reads no other field of the kind, and no protocol name (Q-4).
- The entry of `mod-discovery` in `docs/ARCHITECTURE.md` names the routing neighbour beside the
  reported neighbour.

The size is about 260 lines with this file's deletion.

## Acceptance criteria

- [ ] Given generated observations of a run in which the target 192.0.2.1 reports a routing
      neighbour at 192.0.2.2 with the router ID 192.0.2.12, and a scope whose allowed range holds
      both addresses, when discovery yields the targets, then one job names 192.0.2.2 at hop 1,
      and no job names 192.0.2.12. A test of `crates/mod-discovery/tests/targets.rs` cites
      `Verifies: API-routing-neighbours G-2` and is seen to fail before the change (clause 24).
- [ ] Given a routing neighbour at 203.0.113.2 outside every allowed range, when discovery yields
      the targets, then no job names it, and it is named as not followed, with the reason of a
      neighbour outside the ranges.
- [ ] Given a routing neighbour at a link-local address, or with `address` empty, when discovery
      yields the targets, then no job names it, and it is named as not queried for having no
      address. The one observation of an empty complete list, which sets `protocol` alone, is such
      a neighbour with `address` empty, as the one entry of an empty list of neighbour reports is,
      with no address announced, so that a reporter names it once.
- [ ] Given a hop limit of 0, when discovery yields the targets, then no routing neighbour is
      followed. Given a routing neighbour whose address a neighbour report names too, then one job
      names it.
- [ ] Given two targets that each report the same router as a routing neighbour under another
      address in the allowed ranges, when discovery yields the targets, then one job names each
      address, as for two neighbour reports that share no address. The test is a pin.
- [ ] Given a run over two agents of the simulator, each a router that names the other as an OSPF
      neighbour and neither serving LLDP, when the run starts from the first alone, then both are
      done, and the second is queried once. A test in `crates/app/tests/run.rs` cites the ADR and
      G-2.
- [ ] Given the existing tests of the targets of a run, when they run, then they pass unchanged.
- [ ] Given the change, `git diff --stat <base>...HEAD -- docs/adr/ docs/SPECIFICATION.md` shows
      nothing, `git diff <base>...HEAD -- crates/*/tests/` removes no line, and `nuc gate` passes.

`<base>` is the commit this ticket's branch was cut from.

## Read first

- Touches: `crates/mod-discovery/src/lib.rs`, `crates/mod-discovery/tests/targets.rs`,
  `crates/app/tests/run.rs`, `docs/ARCHITECTURE.md`.
- `docs/SPECIFICATION.md`, G-2, in the wording of ticket 09.
- `docs/adr/API-routing-neighbours.md`: clause 24 and *Enforcement*.
- `docs/adr/API-neighbours-end-at-their-endpoint.md`: clause 21, what names no device.
- The golden path: the reports of `topology.neighbor/1` in `mod-discovery` and their tests.
- The seams: discovery from generated observations; a run end to end, such as
  `a_neighbour_in_the_allowed_ranges_is_queried_in_the_same_run_once`.

## Blocked by

- docs/plan/ospf-and-bgp-neighbours/01-a-router-s-ospf-neighbours-are-sent.md
- docs/plan/ospf-and-bgp-neighbours/09-g-2-names-the-routing-address.md

## Mode

unattended. The conditions of NUC-large-work-is-planned §10, each answered:

- Tests decide criteria 1 to 7, a diff and `nuc gate` the last.
- The scope is the targets of a run in one domain module. A wrong result costs one revert.
- It changes no ADR and not the specification, which ticket 09 has changed before it. A followed
  address takes the credentials of its scope by the existing path, so it touches no credential code
  (DEV-agent-harness-of-three §1 and §11). One open ticket, worked in sequence.
- A wrong result shows as a job a test finds wrong, or as an existing test of the targets that
  fails. Criterion 1, seen to fail before the change, proves it right.
- Stop: the session writes what it found here and hands off where G-2 does not yet hold the
  wording of ticket 09, where the change needs credential code, where an existing test must
  change, or where `nuc gate` is still red after three attempts at one cause.
