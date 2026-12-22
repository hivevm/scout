# Spec: SNMP discovery, network-device inventory, and links from LLDP and CDP

<!-- The first slice of Scout Discovery. Written from the maintainer's concept document, section
     "Umsetzung: erster Durchstich", and the decisions the maintainer took on 2026-12-22. -->

## Problem

A security team cannot yet ask Scout Discovery anything: there is no code. The team still runs
NeDi to learn which network devices exist, what they are made of, and how they are cabled, and it
correlates that by hand with other tools. The first thing it needs from the new system is the
same picture for its managed network devices, from one source it can query, with every link and
every merge of two devices backed by evidence.

## Solution

An operator defines scopes: the allowed address ranges, the exclusions, the SNMP credentials, and
the hop limit. The operator starts a run over a scope through the API. The system sweeps the
ranges by SNMP v2c or v3, follows the LLDP and CDP neighbours that lie in the allowed ranges, and
reads each device's system data, components, interfaces, and addresses. It merges what it reads
into devices by their identifiers, derives links from the neighbour reports, and keeps every
observation with its source and time. The operator then lists devices and links through the API,
each link with its state and evidence, and corrects a link, a merge, or a split by hand.

A run over 50,000 simulated devices completes within four hours, which shows the design holds at
the target scale.

## Existing behaviour

Greenfield: no crate exists. The repository holds the scaffold, the checks, and the founding ADRs.
The first ticket lays the golden path and its test pattern, which every later ticket copies.

## Goals served

- G-1, G-2 — runs over scopes, neighbours followed within the ranges and the hop limit.
- G-3 — vendor, model, and type from what SNMP answers; a knowledge base of device definitions is
  later work.
- G-4 — components, serial numbers, firmware, and interfaces of network devices.
- G-5 — device identity by strong, medium, and weak identifiers.
- G-8 — links from LLDP and CDP; FDP and EDP are later work.
- G-13 — links, merges, and splits set by hand win over discovery.
- G-16 — devices, links, runs, and corrections through the API; credentials only written.
- G-17 — an incomplete list or a silent device removes nothing.
- Q-1 — credentials encrypted at rest, never returned, used only for their scope.
- Q-2 — read only, exclusions never contacted, a rate per collector and per target.
- Q-3 — every derived link and merge names its evidence.
- Q-4, Q-6 — the shape of ARC-ports-and-adapters, the domain tested without a network.
- Q-5 — the load test of 50,000 devices.
- Q-7 — the API part: tokens bound to the roles read, operate, and administer.
- Q-8 — fuzzing of the SNMP decoding the adapter relies on.

## User stories

1. As an operator, I want to define a scope with allowed ranges and exclusions, so that discovery
   stays inside the network I am responsible for.
2. As an operator, I want an excluded address never to be contacted, so that sensitive systems are
   not disturbed.
3. As an operator, I want to assign SNMP v2c and v3 credentials to a scope, so that the system can
   read the devices there.
4. As an operator, I want stored credentials never to be shown back to me or anyone else, so that
   access to the API does not leak them.
5. As an operator, I want to start a run over a scope and see its progress and its failures, so
   that I know what was reached.
6. As an operator, I want a neighbour in the allowed ranges to be queried in the same run, once,
   up to the hop limit, so that I need not list every address.
7. As an operator, I want a neighbour outside the ranges recorded but not queried, so that the map
   shows it without the system reaching beyond its scope.
8. As a security analyst, I want each device with its vendor, model, type, serial numbers,
   firmware, components, interfaces, and addresses, so that I know what is in the network.
9. As a security analyst, I want a device that changes its address to remain one device with an
   address history, so that I can follow it over time.
10. As a security analyst, I want a stack of several units shown as one device with several serial
    numbers, so that the inventory matches the physical reality.
11. As a security analyst, I want each link with its two ends, its state (confirmed, one-sided,
    conflict, stale), and its evidence, so that I can judge how far to trust it.
12. As a security analyst, I want a neighbour that the system cannot query to appear as a
    placeholder, so that the edge of the known network is visible.
13. As a security analyst, I want a silent device or an incompletely read table to leave its links
    as stale, not deleted, so that a failure is not mistaken for a change.
14. As an operator, I want to set a link, a merge, or a split by hand and have it kept over every
    later run, so that I can correct what discovery gets wrong.
15. As an administrator, I want API tokens bound to a role, so that a reader cannot start runs or
    change credentials.
16. As an administrator, I want changes kept for 90 days by default, adjustable, so that the store
    does not grow without bound.
17. As the maintainer, I want a run over 50,000 simulated devices to finish within four hours, so
    that I know the design scales before a real network depends on it.

## Implementation decisions

- **Shape.** The crates follow ARC-ports-and-adapters: `core-model` (the envelope of an
  observation, the observation kinds, identity), `core-app` (the ports, runs, jobs),
  `mod-discovery`, `mod-inventory`, `mod-topology`, the adapters `adapter-snmp`, `adapter-sqlite`,
  and `adapter-rest`, a secret store adapter, and `app`, which wires them.
- **Collector in process.** The collector is its own crate and speaks to the core only through
  serializable jobs and observations, but in this spec it runs in the server's process. A separate
  collector process with enrolment and mutual TLS is a later spec. Until then the collector part
  of Q-7 is open, and the spec that splits them closes it.
- **Observation envelope.** Each observation carries an identifier, its source (collector,
  adapter, run), its time, its scope, its subject (a list of identifiers, each a kind and a
  value), its kind (a name and a version), whether its list is complete, and its payload. Only a
  complete list may mark entries as gone.
- **Observation kinds of this spec:** `discovery.reachable/1`, `inventory.system/1` (name,
  description, sysObjectID, uptime), `inventory.component/1` (module, model, serial number,
  firmware), `inventory.interface/1` (index, name, type, MAC, speed, admin and operational
  state), `net.address/1` (IP address with its interface), `topology.neighbor/1` (local port,
  neighbour identifiers, neighbour port, protocol), `collect.failure/1` (target, step, reason),
  `inventory.correction/1` (a merge or a split of devices set by hand).
- **Schemas** are Protobuf, versioned per kind, and only grow; a break gets a new version. An ADR
  records the format and its code generation in the first ticket.
- **Ports**, as the concept names them: observation intake and inquiry on the inbound side; scan
  dispatch, repository, change sink, and secrets on the outbound side; the deriver of a domain
  module as an internal interface, no port. Whether the ports are async, and the runtime, is an
  ADR of the first ticket.
- **Device identity.** Strong identifiers (vendor with serial number, SNMP engine ID) merge unless
  another strong identifier contradicts. Medium ones (LLDP chassis ID, base MAC) merge unless a
  strong one contradicts. Weak ones (IP address in a scope, name) never merge two devices alone.
  A device without other identifiers is recognized by the same IP address, scope, and
  sysObjectID. Virtual MAC addresses (VRRP, HSRP) do not count. A merge or a split by hand wins.
  Every merge names its evidence and can be undone. A device gets its identifier when it is first
  seen and keeps it (maintainer, 2026-12-22):
  - A new device takes an identifier from the observations that founded it, without randomness;
    one handed out before is told apart by a suffix.
  - A device keeps its identifier when it gains a stronger identifier, a unit, or an address.
  - A merge keeps the identifier of the device seen first, by the time each was first seen. The
    other identifier becomes an alias, with the evidence it came with, and a query by it finds
    the merged device.
  - A split keeps the identifier on the side seen first. An alias goes back to the side whose
    evidence it came with. A side without one gets a new identifier.
  - A correction by hand names identifiers, or devices by their identifiers or aliases. A side
    named by a device outlasts a move to another address.
  - Which of two devices with the same fixed identifiers a sighting at a new address continues is
    not decided here. The inventory gives it to the device founded first.
- **Links.** A link has two ends, each a device and a port, its evidence, and a state: confirmed,
  one-sided, conflict, or stale. The local LLDP port is resolved through the local port table, not
  taken as an interface index; where that fails, the port name stays without an interface. A
  neighbour not queried is a placeholder that becomes a device once it is.
- **Discovery.** Targets come only from allowed ranges; exclusions win. A neighbour with a
  management address in an allowed range becomes a target in the same run, once, within the hop
  limit. A failed query is no proof that a device is gone.
- **Storage.** SQLite, embedded, behind the repository port, with one writer: changes are written
  in batches, and an unchanged state is not stored again. Changes are kept 90 days, adjustable.
  Should the load test fail, a PostgreSQL adapter follows as its own work.
- **Credentials.** Stored encrypted with an AEAD cipher, the key in a file readable only by the
  service; written and deleted through the API, never read; assigned per scope; handed to a job
  only for a target of their scope.
- **API.** REST, with bearer tokens bound to one of the roles read, operate, and administer.
- **SNMP.** The SNMP crate being split out of the Rust port of IMEdge is the library of record and
  replaces the interim one once published. Until then, the adapter uses async-snmp with the DES and
  3DES padding change IMEdge carries, taken over with its origin; no code of IMEdge is copied. Get,
  GetNext, and GetBulk; v2c and v3. The library stays inside the SNMP adapter: no other crate names
  it, and the adapter's tests assert observations, not library calls, so the switch touches the
  adapter alone.
- **Rate.** The collector keeps a configurable rate per collector and per target.

## Testing decisions

- **Domain modules** are tested from generated and recorded observations through their deriver,
  without a network or a database: the cases D1–D4, I1–I7, and T1–T9 of the concept, and R1–R5
  of the recorded Zyxel GS1915-26HPv2.
- **Adapters** are tested at their port: the SQLite adapter against a temporary database, the SNMP
  adapter against the SNMP agent of async-snmp in the test process, the REST adapter through HTTP
  requests against the wired application.
- **End to end**, a run over a scope of simulated agents in the test process, queried through the
  API, is the test of the whole path.
- **The architecture test** of ARC-ports-and-adapters runs in every build from the first ticket.
- The first ticket's test is the pattern the others copy; it is named in `docs/ARCHITECTURE.md`.

## Out of scope

- A collector in a separate process, enrolment, and mutual TLS.
- Links from MAC tables (G-9), ARP and Neighbor Discovery (G-10), VLANs and STP (G-11), OSPF and
  BGP (G-12), FDP and EDP.
- Host inventory, firewall rules and reachability, passive sources, monitoring, snapshots.
- A knowledge base of device definitions beyond what the standard MIBs answer.
- A user interface and exports.
- The switch to the SNMP crate of IMEdge, once it is published.

## ADR impact

Binding: ARC-ports-and-adapters, OPS-rust-toolchain, OPS-dev-container, SEC-secret-scanning,
SEC-action-references, DEV-agent-harness, and the `NUC-` base.

New ADRs before or within the tickets that first need them:

- the serialization format of observations and jobs (Protobuf) and the async runtime of the ports
  — the first ticket;
- the SQLite crate and the write path — the storage ticket;
- the HTTP framework and the token scheme — the API ticket;
- the cipher and the key file of the credential store — the credential ticket;
- the interim SNMP library with the vendored change, naming the SNMP crate of IMEdge as its
  successor — the first SNMP ticket;
- fuzzing as a scheduled workflow, which supersedes OPS-rust-toolchain — the fuzzing ticket.
