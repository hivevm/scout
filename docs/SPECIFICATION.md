# Specification — <Project Name>

> The **specification** of this project: the problem it solves, where it is going, and what has to
> be true for it to have succeeded, written in the vocabulary of [`GLOSSARY.md`](GLOSSARY.md). It
> is the **constitution**: every Architecture Decision Record in [`adr/`](adr/) derives from it and
> must not contradict it
> ([NUC-decisions-are-proposed-then-accepted §7](adr/NUC-decisions-are-proposed-then-accepted.md)).

## Problem

Security teams need to know what is in their network, how it is connected, and which
communication it allows. Discovery and inventory matter more every year, because what is not
known cannot be protected. Today that knowledge is spread over several tools:

- **NeDi** discovers network devices and derives the topology from neighbour protocols and MAC
  tables.
- **GLPI Agent** inventories hosts: hardware, software, and operating system.
- **IMEdge** (PHP) polls devices by SNMP for monitoring.

Each keeps its own data and its own notion of a device, so the team correlates them by hand.
None of them answers the question a security team asks first: *may host A reach host B on this
service, and through which path?* Firewall rules, ACLs, and VLAN separation are read, if at all,
by people. Passive sources such as Zeek see traffic the active tools miss, but nothing sets what
is observed against what is allowed.

The tools themselves are part of the risk. They run with credentials for every device in the
network, yet they are written in languages without memory safety, and each is one more system to
patch and operate. Building on them is not an option either: NeDi and GLPI Agent are
GPL-licensed, which rules out an Apache-2.0 product that others may use commercially.

Worth solving now because discovery and inventory are becoming a baseline of security work, and
one solution on a memory-safe language replaces several tools with one that a security team can
trust with its credentials. The networks in view hold a few thousand devices today; the solution
must scale beyond that without a redesign.

## Mission

Replace scattered discovery, inventory, and topology tools with one memory-safe solution that
tells security teams what they have and what may talk to what.

## Vision

A security team asks one system what is in the network, how it is connected, which communication
the rules allow, and which communication actually happens, and gets an answer that names its
evidence. Where the system lacks a rule or a device on the path, it says "unknown", never
"allowed". It grows from network devices to hosts, firewalls, passive sources, and monitoring
without rebuilding its core.

## Strategy

1. A core of plain domain logic, with no protocol or vendor names in it. Every source is an
   adapter that delivers observations, and topology and reachability are derived from them.
2. Build in slices: first SNMP discovery, the network-device inventory, and links from LLDP and
   CDP behind an API. Then the MAC-table topology, firewall rules and reachability, host
   inventory, Zeek, and monitoring.
3. Take over the knowledge of the old tools, not their code: rules are written from standards,
   MIBs, and our own recorded devices, and checked against NeDi in the same network.
4. Reuse our own permissively licensed crates (IMEdge, opamp-fleet), and test an existing engine
   such as Batfish before building reachability ourselves.

## Goals / Success Criteria

Acceptance criteria a test can decide, where it helps in the form *When <trigger>, the system
shall <response>*. Each starts with a bold `G-n`, which a test cites with `Verifies: G-n`. Until
that test exists the criterion is pending work, and the traceability check lists it
([NUC-decisions-cite-tests §5](adr/NUC-decisions-cite-tests.md)). Identifiers are never reused.
Only a normalization renumbers them
([NUC-decisions-cite-tests §1](adr/NUC-decisions-cite-tests.md)).

1. **G-1** — …
2. **G-2** — …

## Quality Goals

The few properties that drive decisions, in priority order. Every ADR weighs its *Consequences*
against them. Each has a measure concrete enough to settle a disagreement and starts with a bold
`Q-n`, cited like a goal. Security goals, what the system must never do, belong here, derived
from the threats below.

- **Q-1** — <Quality, e.g. Performance>: why it matters, and how it is measured (e.g. "p95 response
  under 200 ms at 100 requests per second").
- **Q-2** — <Quality, e.g. Security, Availability, Portability, Accessibility>: …

## Non-Goals

What this project explicitly does not try to do.

- …

## Constraints

What the solution has to live with regardless of the better choice: platforms, standards,
systems to interoperate with, limits of time, budget, and team. A constraint not written here is
rediscovered as a rejected alternative in an ADR.

- …

## Threats & Forbidden Actions

The assets, the actors who threaten them, and the trust boundaries between the parts. Then what
the system must never do, regardless of what a task asks. A prohibition not written here does not
exist for an agent. One a test can decide is restated as a `Q-n`, so that it is verified.

- **Assets:** …
- **Actors and trust boundaries:** …
- The system shall never …

## Assumptions

What is believed true today and would invalidate the decisions above if it turned out false:
expected scale, the shape of the data, who operates the result, which dependency stays
maintained.

- …
