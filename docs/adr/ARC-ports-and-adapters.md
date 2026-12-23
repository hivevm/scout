# ARC-ports-and-adapters: A pure core of crates that names no technology, with adapters at the edges and every dependency pointing inward

- **Status:** 🟢 accepted
- **Date:** 2026-12-22
- **Deciders:** Markus Brigl (maintainer)
- **Applies to:** `crates/`, `Cargo.toml`, every new crate and every dependency a crate adds

## Context

The specification makes the core the asset. Its strategy puts plain domain logic in a core that
names no protocol or vendor, and every source behind an adapter that delivers observations
([Strategy](../SPECIFICATION.md#strategy), item 1). The quality goals this shape serves:

- **Q-4** (evolvability): the core and the domain modules depend on no adapter, no protocol or
  vendor name appears in the core, and a new scanner for existing observation kinds changes no
  part of the core.
- **Q-6** (offline testability): all domain logic is tested from recorded or generated
  observations, with networking disabled.
- **Q-3** (trustworthy results): the derivation of links, merges, and reachability is the part a
  security team acts on. It must be testable exhaustively against recorded devices.

The maintainer's concept document sets out the parts: the crates `core-model` (the envelope of an
observation, its kinds, identity), `core-app` (ports, flows, jobs, snapshots), the domain modules
`mod-discovery`, `mod-inventory`, `mod-topology`, `mod-reachability`, and `mod-monitoring`, one
`adapter-*` crate per technology, and `app`, which wires them. The topology derivation is a domain
module, not an adapter, because it is domain logic without technology. A port of its own is
warranted only once a foreign engine computes, such as Batfish for reachability. The concept names
four rules that protect the core:

1. No core or domain crate depends on an adapter, and every build checks it.
2. No protocol or vendor name stands in the core.
3. A schema only grows, and a break gets a new version.
4. Every adapter passes the same contract test.

The [catalogue entry](../../.agents/skills/propose-adr/concepts/ports-and-adapters.md) fits: the
domain outlives SNMP, SQLite, and REST; Q-6 asks for verification without infrastructure; and
agents can work tickets on either side of a port. It warns that the split erodes without its
test. Its rule leaves open what counts as a technology. This ADR answers it with an allowlist: a
core crate may use only the crates on the list, so a new technology cannot slip in unnoticed.

The maintainer chose this shape over ports and adapters without the allowlist and over a modular
monolith, and chose a Rust test over the dependency graph to decide it.

## Decision

We will split the system into core crates on an allowlist of pure crates, adapter crates around
them, and one crate that wires both.

1. The core crates must be `core-model`, `core-app`, and every crate named `mod-*`.
2. An adapter crate must be named `adapter-*`, and one adapter crate must carry one technology.
3. The wiring crate must be named `app`. Only `app` may depend on both a port's adapter and the
   core crate that defines the port.
4. A core crate must not depend on an adapter crate or on `app`.
5. A core crate may depend on another core crate in this direction only: `mod-*` on `core-app` and
   `core-model`, and `core-app` on `core-model`.
6. A `mod-*` crate must not depend on another `mod-*` crate.
7. A core crate may have a normal dependency on a crate outside the workspace only if that crate
   stands on the allowlist. The allowlist must hold only crates without I/O, without a clock,
   without an async runtime, and without randomness. Build and dev dependencies never run in the
   core, so the allowlist does not bind them.
8. An addition to the allowlist must name its reason beside the entry.
9. A domain module must derive its results from its input alone, without I/O, a clock, or
   randomness.
10. A protocol name or a vendor name must not stand in an identifier of a core crate. Observation
    kinds such as `topology.neighbor/1` may name the domain concept.
11. The architecture test must read the workspace's dependency graph and must fail on each
    violation of the rules above that the graph shows.

**Out of scope:**

- The shape of each port's signature and whether a port is async. An ADR decides it when the
  first port is built, as the concept asks.
- The serialization format of observations and jobs, and the database.
- The contract test every adapter passes. It comes with the second adapter of one port.
- Where the neutral SNMP, ICMP, and TCP crates shared with IMEdge live. Inside or outside the
  workspace, the core never depends on them.
- A plugin system for adapters of third parties.

## Latitude

- The crates on the allowlist. The list lives beside the architecture test, and an addition is a
  reviewed change without an ADR.
- How the architecture test reads the graph, from `cargo metadata` or a crate that parses it.
  Neither needs an ADR.
- Further `mod-*` and `adapter-*` crates. A new one follows the rules above and needs no ADR.

## Alternatives considered

- **Ports and adapters without the allowlist** — only the direction between workspace crates is
  checked. A technology crate such as a database driver could then enter a core crate unnoticed.
  Q-6 would rest on review alone.
- **A modular monolith along the themes** — one module per theme with its own interface. The
  concept rejects a port per theme, since every new theme would change the core. Themes are kinds
  of observation, not modules.
- **Functional core, imperative shell alone** — pure functions with a thin shell. It names no seam
  for the many technologies of this system: SNMP, SSH, WinRM, REST, SQLite, Zeek, and flows.
- **Layered** — presentation, domain, and data. The domain would lean on the database, against
  Q-6.
- **cargo-deny `bans` with wrappers for the check** — technology crates allowed only for the
  adapters named. It is a denylist, so a technology crate nobody listed passes.
- **A bash check with jq under `scripts/`** — the template's checks are bash. The project's own
  structure is then checked in a second language, apart from its tests and their markers.
- **One module per protocol inside one crate** — fewer manifests. The direction of a dependency
  inside a crate has no verified Rust linter, per the
  [toolchain catalogue](../../.agents/skills/propose-adr/concepts/toolchain.md), so the rule would
  become review.

## Sources / Prior art

- Alistair Cockburn, *Hexagonal Architecture Explained* —
  <https://alistaircockburn.com/code%20hexarch%20book%20v0.9a.pdf>, as the concept cites it.
- The catalogue entry for
  [ports and adapters](../../.agents/skills/propose-adr/concepts/ports-and-adapters.md)
  and the one for
  [functional core, imperative shell](../../.agents/skills/propose-adr/concepts/functional-core.md).
- `cargo metadata` — <https://doc.rust-lang.org/cargo/commands/cargo-metadata.html>: the
  resolved dependency graph of the workspace as JSON.
- Comparable cuts the concept names: the OpenTelemetry Collector
  (<https://opentelemetry.io/docs/collector/architecture>), NetBox Discovery
  (<https://netboxlabs.com/docs/console/netbox-discovery/>), and BMC Discovery
  (<https://docs.bmc.com/docs/discovery/213/en/model-summary-1024739464.html>).
- The concept document of the maintainer, its sections on the hexagonal architecture and on the
  first slice.

## Consequences

- Positive: Q-4 and Q-6 become a test that fails in every build, not a reviewer's memory.
- Positive: domain modules are tested from recorded observations alone, which serves Q-3.
- Positive: a ticket stays on one side of a port, so parallel agents collide less.
- Negative / trade-offs: more crates and manifests than one crate with modules. Rust compiles
  each crate separately, which costs build time.
- Negative / trade-offs: the allowlist needs care. A crate on it that later gains I/O slips past
  the test, so its review stays a duty.
- Negative / trade-offs: an async port signature may need a crate on the allowlist. That is
  decided with the first port.
- Follow-ups: the contract test shared by the adapters of one port.
- Follow-ups: the schema rule, that a schema only grows and a break gets a new version, once the
  serialization format is chosen.
- Follow-ups: `docs/ARCHITECTURE.md` names the crates once the golden path builds them.

## Enforcement

- The architecture test, a test of the workspace run by `cargo test`, cites this ADR with
  `Verifies: ARC-ports-and-adapters`. It fails on each of these:
  - a core crate that depends on an adapter crate or on `app`;
  - a core crate that depends against the order above;
  - a `mod-*` crate that depends on another `mod-*` crate;
  - a core crate that depends on a crate outside the workspace and off the allowlist.
- The ADR flips to accepted with that test, which lands with the golden path.

**Not mechanically decidable:** two properties, because no dependency graph shows them.

- Whether a domain module stays free of I/O, a clock, and randomness through the standard
  library. The allowlist cannot exclude the standard library, so review decides it.
- Whether an identifier of the core names a protocol or a vendor. A list of such names would never
  be complete, so review decides it.
