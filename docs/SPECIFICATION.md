# Specification — Scout Discovery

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

The goals below are the core. The later themes of the vision (passive sources, flows, the
comparison of observed with allowed communication, monitoring, snapshots, and extensions such as
wireless, telephony, and virtualization) become goals when their feature spec is planned.

1. **G-1** — When a run starts for a scope, the system shall query every address in the run's
   start ranges, which lie within the scope's allowed ranges and default to them, and never a
   device with an address in an exclusion.
2. **G-2** — When a device reports a neighbour whose management or routing address lies in an
   allowed range, the system shall query that neighbour in the same run, once, within the
   configured hop limit; a neighbour outside the ranges shall be recorded but not queried.
3. **G-3** — When a device answers, the system shall determine its vendor, model, and device type.
4. **G-4** — When a network device is queried, the system shall record its modules, serial
   numbers, firmware, and interfaces.
5. **G-5** — When observations carry the same strong identifier, the system shall attribute them
   to one device; weak identifiers alone shall never merge two devices, and every merge shall name
   its evidence and be reversible.
6. **G-6** — When a host is inventoried, by an agent or remotely over SSH or WinRM, the system
   shall record its hardware, software, and operating system, on Linux, Windows, macOS, BSD, AIX,
   and Solaris.
7. **G-7** — When an endpoint appears at another switch port, in another VLAN than that of its
   latest location where both are known, or at another address, the system shall record the move
   with its time.
8. **G-8** — When devices report neighbours by LLDP, CDP, FDP, or EDP, the system shall form one
   link per pair of ends it can tell apart, with every report as evidence. A link is confirmed
   if both ends report it, in conflict if an end reports something else at that port, stale if
   an end did not answer, and one-sided otherwise.
9. **G-9** — When the MAC tables of the switches are read, the system shall derive the links that
   no neighbour protocol reports, where the tables leave no doubt about them.
10. **G-10** — When ARP or IPv6 neighbour tables are read, the system shall link each MAC address
    to its IP addresses.
11. **G-11** — When a device is queried, the system shall record its VLANs, trunks, aggregates,
    and STP states.
12. **G-12** — When a router is queried, the system shall record its OSPF and BGP neighbours.
13. **G-13** — When a human sets a link, a merge, or a split by hand, the system shall keep it over
    every later discovery.
14. **G-14** — When a firewall, router, host, hypervisor, or cluster is read, the system shall
    record its rules: firewall rules, NAT, ACLs and their bindings, host firewalls, virtual network
    rules, and NetworkPolicies.
15. **G-15** — When asked whether a source may reach a destination on a service, the system shall
    answer allowed, denied, or unknown, with the path; it shall answer unknown whenever a device on
    the path or its rules are missing.
16. **G-16** — The system shall offer every datum but a credential (Q-1) and every action through
    an API.
17. **G-17** — When a list was read incompletely or a device did not answer, the system shall
    remove nothing of a subject until that subject has not answered for the retention of the
    observations. It shall mark as stale each link at a device that did not answer.

## Quality Goals

The few properties that drive decisions, in priority order. Every ADR weighs its *Consequences*
against them. Each has a measure concrete enough to settle a disagreement and starts with a bold
`Q-n`, cited like a goal. Security goals, what the system must never do, belong here, derived
from the threats below.

- **Q-1** — Credential security: security teams hand the system credentials for every device,
  so a leak hurts more than any missing feature. The system stores credentials encrypted at rest.
  It never returns a credential through the API and never writes one to a log. It uses a
  credential only for the scopes the credential is assigned to. Measured by tests that no API
  response and no log line holds a stored secret, and that a job outside a credential's scope
  never receives it.
- **Q-7** — Authenticated access: the server accepts observations only from enrolled collectors
  over mutual TLS. It serves an API request only with a valid token whose role allows the action.
  The roles are read, operate, and administer. Measured by tests that refuse an unenrolled
  collector, a request without a token, and a request whose role does not allow the action.
- **Q-8** — Robustness against hostile input: every parser of data from a device or a passive
  source rejects malformed input without a crash, without a hang, and within bounded memory.
  Measured by fuzz tests of each parser that run without a crash for a set time, in CI or in a
  scheduled job.
- **Q-2** — Non-intrusiveness: discovery must never disturb the network it observes. The
  system only reads and never writes a device's configuration. It never contacts an excluded
  address. It keeps to a configurable rate per collector and per target. Measured by tests that
  no adapter issues a write operation, that no packet reaches an excluded address, and that a
  simulated run holds the configured rate, but for the one request a library repeats after a
  device's agent restarted, and for a request a library sends together with one of its own at
  a rate of one per second.
- **Q-3** — Trustworthy results: a security team acts on what the system says, so the system must
  never overstate. Every derived link, merge, and reachability answer names its evidence. Missing
  data yields "unknown", never "allowed". A failed query is no proof that a device is gone. Of a
  subject that has not answered for longer than the retention of the observations, the system
  keeps only what the data protection constraint allows.
  Measured by tests that every derived record of the test corpus carries evidence, that a subject
  silent past the retention leaves no list in force, and that a reachability question with a
  missing hop answers "unknown".
- **Q-4** — Evolvability: new sources, protocols, and vendors join as adapters. The core and the
  domain modules depend on no adapter. No protocol or vendor name appears in the core. A new
  scanner for existing observation kinds changes no part of the core. Measured by a dependency
  check in every build.
- **Q-5** — Scalability: the networks in view hold a few thousand devices, and 50,000 is the
  design target. A full run over 50,000 simulated devices completes within 4 hours, about 3.5
  devices per second. Measured by a load test.
- **Q-6** — Offline testability: all domain logic is tested from recorded or generated
  observations. Measured by the domain test suite passing with networking disabled.

## Non-Goals

What this project explicitly does not try to do.

- **Vulnerability detection:** the system detects no vulnerabilities, imports no Nessus results,
  and tracks no vendor end of support.
- **Cloud inventory:** the system does not inventory cloud services. The rules of virtual networks
  still count as rules (G-14).
- **Kubernetes objects:** the system does not inventory Kubernetes objects. NetworkPolicies still
  count as rules (G-14).
- **Compliance:** the system offers no compliance rules and no compliance reports.
- **Integrations:** the system does not connect to directory services, endpoint protection, or a
  CMDB.
- **Software distribution:** the system distributes no software and sends no Wake-on-LAN; neither
  is discovery.
- **Replacing Zeek:** Zeek stays and is connected as a source.
- **Configuration changes:** the system never changes a device's configuration, not even to
  enable SNMP or LLDP (Q-2).
- **Active OT probing by default:** the system does not actively probe OT and IoT protocols such
  as Modbus unless an operator enables it for a scope.

## Constraints

What the solution has to live with regardless of the better choice: platforms, standards,
systems to interoperate with, limits of time, budget, and team. A constraint not written here is
rediscovered as a rejected alternative in an ADR.

- **Language:** the system is written in a memory-safe language.
- **Platform:** the server and the collectors run on Linux. Host inventory, by agent or remotely,
  covers the host platforms below.
- **License:** the project is released under Apache-2.0. Its dependencies must be compatible with
  Apache-2.0 and are checked before they are added.
- **Clean room:**
  - Nobody copies or translates code or files from GPL sources (NeDi, GLPI Agent) or from sources
    without a license.
  - For those sources, a concept in our own words comes first: purpose, inputs, rules, edge cases,
    and test cases, without code excerpts, foreign function names, or foreign structure.
  - Whoever implements from that concept, a person or an agent session, does not have the foreign
    source in front of them.
  - Code under MIT (IMEdge) may be taken over, with its copyright notice and license text.
  - NeDi and Netdisco serve only to compare results.
- **Provenance:**
  - Device data and OIDs come from vendor documentation, from MIBs within their terms of use, and
    from our own devices.
  - Test data is recorded by us.
  - Data of our own devices enters the repository only with every value made up that could name
    a device, its network, or its site: addresses, MAC addresses and the engine IDs that hold
    them, names, descriptions, locations, contacts, and serial numbers. The shape of an answer
    may stay: its ports and indexes, the MIBs it lacks, and the form of each value. This holds
    for every tracked file and every commit message, not only for the recordings.
  - Every rule and every data source names its origin.
- **Standards:** SNMP v2c and v3, LLDP, CDP, FDP, EDP, STP, OSPF, BGP, the standard MIBs, and IPv6
  Neighbor Discovery.
- **Host platforms:** Linux, Windows, macOS, BSD, AIX, and Solaris; not HP-UX, whose standard
  support ended in 2025. Linux and Windows come first.
- **Systems to work with:**
  - Zeek's JSON logs, as a passive source.
  - The Rust port of IMEdge, which is to share the SNMP library.
  - opamp-fleet, for enrolment, PKI, and agent updates.
  - Batfish, to be evaluated for reachability.
  - No connection to Icinga.
- **Data protection:** traffic metadata can be personal data. Its handling is settled before a
  passive source is connected. The MAC addresses, resolved addresses, locations, and moves of
  endpoints can be personal data too. Moves are kept no longer than their retention, the current
  location only while the device is seen. Nothing a subject's observations show, and nothing
  derived from them, is kept longer than twice the retention of the observations after the
  subject last answered, but a move, which is kept its own retention, and a correction by hand
  (G-13).
- **Team and time:** one maintainer, who works with coding agents. No deadline.

## Threats & Forbidden Actions

The assets, the actors who threaten them, and the trust boundaries between the parts. Then what
the system must never do, regardless of what a task asks. A prohibition not written here does not
exist for an agent. One a test can decide is restated as a `Q-n`, so that it is verified.

- **Assets:**
  - the device credentials: SNMP communities and v3 keys, SSH keys and passwords, API tokens, and
    WinRM accounts;
  - the collected picture of the network, its inventory, topology, and rules, which together map
    the paths of an attack;
  - the reachability answers, on which a security team acts;
  - the enrolment keys and certificates of the collectors;
  - observed traffic metadata, which can be personal data.
- **Actors:**
  - an attacker who has reached a network segment;
  - a hostile or compromised device that sends crafted SNMP, LLDP, or CDP answers;
  - a compromised collector;
  - an API user who acts beyond their role;
  - a compromised dependency.
- **Trust boundaries:**
  - device to collector: every answer of a device is untrusted input;
  - collector to server: only enrolled collectors, over mutual TLS;
  - API client to server: a token, bound to the role read, operate, or administer;
  - Zeek and flow sources to server: untrusted input;
  - server to secret store: credentials are handed out per job and per scope.
- The system shall never:
  - write a device's configuration (Q-2);
  - contact an excluded address (Q-2);
  - return a credential through the API or write one to a log (Q-1);
  - send a credential to a target outside the scope the credential is assigned to, so that a rogue
    device cannot harvest credentials (Q-1);
  - answer "allowed" when a device or a rule on the path is missing (Q-3);
  - accept observations from a collector that is not enrolled, or serve an API request without a
    valid token and role (Q-7);
  - crash, hang, or exhaust memory on a malformed or hostile answer of a device or a passive
    source (Q-8);
  - present observed data from a passive source as confirmed.

## Assumptions

What is believed true today and would invalidate the decisions above if it turned out false:
expected scale, the shape of the data, who operates the result, which dependency stays
maintained.

- **Scale:** the networks in view hold a few thousand devices. 50,000 is a design target, not
  today's load.
- **Operators:** a security team operates one installation: one server, and several collectors
  placed near the network segments.
- **Access:** most managed network devices answer SNMP v2c or v3 and speak LLDP or CDP. Read-only
  credentials can be obtained for them.
- **Rules:** firewalls and routers expose their rules through an API or SSH. SNMP alone does not
  deliver them completely.
- **Reused crates:**
  - The Rust port of IMEdge and the hivevm crates of opamp-fleet stay maintained.
  - Their SNMP, ICMP, and TCP parts can be extracted as neutral crates.
  - The SNMP part depends on a locally changed async-snmp (DES padding).
- **IMEdge license:** the IMEdge repositories may be reused under MIT. Some of them carry no
  license file yet, so this holds only once a license file or a written confirmation exists.
- **Batfish:** whether Batfish supports the vendors in view is untested.
- **Vendors:** which vendors come first is open. The only recorded device so far is a Zyxel
  GS1915-26HPv2.
- **Zeek:** Zeek's standard logs carry no LLDP or CDP. Whether an add-on package closes that gap
  is untested.
