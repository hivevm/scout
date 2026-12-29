# Spec: Endpoints, their links, and their moves from the MAC and ARP tables

<!-- Planned on 2026-12-27 on a branch from main. The plan lands on main by its own PR; every ticket
     starts from the spec's feat/ branch, cut from main after that. The maintainer answered points 1
     to 6 and 8 of the questions asked ahead of the work on 2026-12-27. The session of step 2.1
     listed questions 1 to 15 that those points leave open, each with its options and a
     recommendation. After round 1 of the review, the maintainer answered all of them on 2026-12-27,
     points 9 to 16: question 14 by a change of the specification (point 9), the others as named
     below. After round 2, the maintainer answered its questions A to D on 2026-12-27, points 23 to
     26, of which 23 and 24 replace 20 and 21. Every value below is a documentation value: RFC 5737
     and RFC 3849 addresses and RFC 7042 MAC addresses. -->

## Problem

A security team reads the system to learn what is in the network and where it sits. Today it sees
only the devices that answer SNMP and the links their neighbour protocols report.

- Printers, phones, cameras, and workstations answer no query and speak no neighbour protocol.
  The switches know them, by the MAC addresses they learned at their ports, and the routers know
  their IP addresses. The system reads neither table, so those devices are missing.
- Where two switches speak no neighbour protocol, or one of them is configured not to, the link
  between them is missing too.
- When a device shows up at another port, in another VLAN, or at another address, nobody learns
  of it. That is the first sign of a device someone moved, or of one that pretends to be another.

## Solution

- Each run reads the forwarding table of every switch and the resolution table of every router
  and host it queries, by the standard MIBs.
- Each MAC address that those tables name and that no queried device holds becomes an endpoint: a
  device of the inventory, known by that MAC address as a weak identifier. A MAC address a queried
  device holds as its own names that device. The operator finds the endpoint in the one list of
  devices, with the IP addresses the routers resolve to its MAC address.
- Where no neighbour protocol reports, the topology derives a link from an endpoint to the switch
  port it was learned at, and from one switch to another over facing ports that leave no doubt.
  Each such link is marked derived, never confirmed, and names its forwarding entries. In doubt,
  there is no link.
- Each endpoint has a latest location: its switch port, its VLAN, and its addresses. When the
  endpoint appears at another port, in another VLAN where the VLAN before and the VLAN now are
  known, or at a new address, the system records the move with its time. Moves are kept for a
  configurable time, default 90 days. The latest location stays for the retention of the
  observations after its device left it. The MAC addresses, resolved addresses, locations, and moves
  of endpoints can be personal data, as the specification's data protection constraint says.

## Existing behaviour

- The SNMP reader reads the system group, the engine ID, ENTITY-MIB, IF-MIB, IP-MIB's address
  table, and the neighbour tables of LLDP-MIB and CISCO-CDP-MIB. It reads no forwarding table and
  no resolution table. Its tests against the agents of the simulator pin each reading, and they
  stay. The new readings add steps after the neighbour tables. No existing observation changes.
- The inventory merges sightings by the rules of API-devices-merge-by-identifier-strength, pinned
  by the tests of the identity rules by name. They stay, and no assertion of them changes. The
  kind `mac` stays the base MAC address of a device, a medium identifier. An endpoint gets a kind
  of its own, `learned-mac`, which that ADR's clause 1 already rates weak.
- A device lists the addresses it was asked at and those its own answer lists. That stays, and
  the addresses of resolution entries are listed apart, so the recognition by address of that
  ADR's clause 9 reads exactly what it reads today.
- The topology derives links from neighbour reports in five states, pinned by the tests of the
  links, of the topology in `app`, and of the REST lists. They stay. A sixth state, derived, joins
  them. No derived link stands at a port where a neighbour report is in force, so no link of
  today changes. A link set by hand still wins at its ports.
- The stores keep a link's state as a number. The new state is a new number without a schema
  version, as `by-hand` was. The locations and moves need a new schema version of the SQLite store,
  whose migration carries every result of the version before.
- The simulator's agents serve the objects a test gives them, and the simulator's network serves
  the system group, four interfaces, and LLDP neighbours. Both stay, and both learn the new tables.
- The anonymizer of a recording refuses what still looks like real data. It learns the MAC and IP
  addresses of the new kinds before a recording with them can be committed.
- `simulator record` fails on a kind it does not know. From ticket 01 on, every run stores
  `topology.forwarding/1`, so no run can be recorded between tickets 01 and 10.
- The prune deletes the observations older than the retention and no result
  (API-derive-per-wave §8, superseded by API-subject-data-ends-after-absence), pinned by the
  prune tests of `app`. They stay. Ticket 13 adds two
  deletions of results, the moves older than their retention and the latest locations left longer
  than the retention of the observations, and no other.

Nothing stored is rewritten. A database of the version before opens, migrates, and derives the
new results from the first run that reads the new tables. There is no legacy data to move.

## Goals served

- G-9: the links the MAC tables give where no neighbour protocol reports and they leave no doubt.
- G-10: each MAC address linked to its IP addresses, from the ARP and IPv6 neighbour tables.
- G-7: the move of an endpoint to another switch port, to another VLAN where the VLAN before and
  the VLAN now are known, or to another address, with its time.
- G-5: a learned MAC address is weak and merges no two devices. Every endpoint names its evidence.
- G-17: a table cut off removes nothing, and a derived link at a silent switch is stale.
- Q-3: a derived link is never confirmed, names its entries, and is not derived in doubt.
- Q-8: each new reading is a parser of device data with a fuzz target.
- Q-5 is touched: each entry is an observation, and each queried device costs requests more, eight
  where it serves no table, and two more stored observations. Its maps are not read. A test of
  ticket 06 counts the eight against an agent that serves no table. A table costs one request per
  GetBulk page of each column it reads. The load test measures it again, on the maintainer's
  instruction (ticket 09).
- Q-2 holds: every new request goes through the paced session, so the rate per target stays.

## User stories

1. As a security team, I want every MAC address the switches learned to be a device in the
   inventory, so that I see the printers, phones, and cameras no query reaches.
2. As a security team, I want each endpoint listed with the IP addresses the routers resolve to its
   MAC address, IPv4 and IPv6, so that I can tell which address a device uses.
3. As an operator, I want a MAC address that a queried switch or router holds as its own to name
   that device, so that no device shows twice.
4. As an operator, I want an endpoint that is later queried to keep its identifier and its
   history, so that its moves and evidence stay with it.
5. As an operator, I want a link from each endpoint to the access port it was learned at, so that
   I know which port to shut when it misbehaves.
6. As an operator, I want a link between two switches that speak no neighbour protocol, where
   their tables leave no doubt, so that the topology has no gap there.
7. As a security team, I want every such link marked derived and naming its forwarding entries,
   never confirmed, so that I never take an inference for a fact.
8. As a security team, I want no link where the tables disagree, such as an endpoint at two access
   ports at once, so that the topology never overstates.
9. As an operator, I want a port behind which several endpoints sit marked shared, so that I see
   an unmanaged switch or a hypervisor there.
10. As a security team, I want each move of an endpoint to another port, to another VLAN where
    the VLAN before and the VLAN now are known, or to another address recorded with its time, so
    that I see a device that was moved or that pretends to be another.
11. As an operator, I want to set how long moves are kept, default 90 days, while the latest
    location of each endpoint stays for the retention of the observations after the device left
    it, so that the history stays bounded.
12. As an operator, I want to list the locations and moves through the API by a scope and a
    device, so that my tools read them.
13. As the maintainer, I want the simulator to serve the tables first and a recording of a real
    switch to follow, so that the rules are tested offline and then against real data.

## Implementation decisions

Each question n of step 2.1 named below is the maintainer's decision of 2026-12-27, by its
recommendation a unless the bullet says otherwise.

- **The observations** (API-forwarding-and-resolution-entries). Two new kinds, one forwarding
  entry and one resolution entry per observation, the subject the reporting device, a table read
  to its end a complete list (question 5). The reader reads Q-BRIDGE-MIB's forwarding table, else
  BRIDGE-MIB's, maps each bridge port to its interface, and gives the VLAN where the filtering
  database maps to one (question 12). It reads a map only where its forwarding table has a row. It
  reads `ipNetToPhysicalTable`, and `ipNetToMediaTable` too where the first holds no IPv4 row
  (points 6 and 10). It sends every status and type; the rules read only some (question 1). It
  reads no table per VLAN (point 3; the backlog entry on the forwarding table of a VLAN per
  community or context). Each reading, its maps included, gets a fuzz target. The ADR stays one;
  a vendor table later supersedes its clauses on the MIBs alone (point 15).
- **The endpoint** (API-endpoints-by-learned-mac, now API-endpoints-continued-by-their-device).
  The inventory makes a sighting of each MAC
  address of a learned forwarding entry or a dynamic or static resolution entry, per run, known
  by the weak identifier `learned-mac` (point 1).
  - A MAC address that exactly one device holds as its own names that device, and founds nothing:
    a base MAC address, a chassis ID, an interface's MAC address, or a self entry of the device's
    own table (question 9). It is a lookup in `core-model`, which the topology shares.
  - An empty or all-zero MAC address, one with the group bit set, and a virtual MAC address of
    VRRP or HSRP name no device.
  - A sighting of a MAC address that no device holds as its own joins the device that holds it as
    its `learned-mac`. Where no device holds it either way, it founds an endpoint named by its
    scope and its MAC address.
  - A queried device whose interface lists an endpoint's MAC address continues that endpoint, where
    no other rule joins it and the endpoint is known by weak identifiers alone (question 8). A
    second queried device that lists the same MAC address stays apart.
  - Each device lists the addresses resolved to its MAC addresses, with their MAC address and
    evidence, apart from the addresses it holds. A resolved address recognizes no device. An
    address outside the allowed ranges is listed too (question 10). A resolved address goes with
    its entry: a device lists it only while an entry in force resolves it (point 25).
  - A resolution entry makes no link (question 11). A run queries no resolved address
    (question 7).
  - The ADR adds clauses beside those of API-devices-merge-by-identifier-strength and supersedes
    nothing (question 15).
- **The derived link** (point 2). A link in the new state derived, from learned entries alone,
  never confirmed, stale at a silent switch (question 4, point 14). ADR:
  ARC-links-derived-from-forwarding-tables, superseded by ARC-forwarding-links-only-beyond-doubt.
  - A forwarding device is a device whose forwarding lists in force set a MAC address. The empty
    complete list of a device without a bridge table makes none.
  - A port is an uplink where a neighbour report is in force or where the switch learned another
    switch there.
  - An endpoint gets a link at a port that is no uplink, unless another switch learned it at a port
    that is no uplink too (question 13). Several endpoints at one port are several links, and the
    port is shared (question 3).
  - Two switches get a link where neither facing port has a neighbour report, each learned the
    other there, and the switches each learned there are disjoint and together every other switch
    of the scope (question 2).
  - A link set by hand wins at its ports, and a derived link never stands beside a link of reports
    between the same two devices.
- **The moves** (ARC-moves-kept-by-the-topology, points 4, 11, and 12). The topology keeps each
  endpoint's latest location and its moves as results of its own, carried forward from its
  earlier results (question 6). A latest location keeps an address that left the resolution table
  while its port stays, so an aged entry alone makes no move. A move takes the time of the
  observations that show what differs: the forwarding entries of a new port or VLAN, or the
  resolution entries of a new address. The topology marks a latest location placed or left. The
  repository stamps it when a derivation first stores it as left, by the clock it stamps
  observations with, and drops the stamp when it is placed again. The repository's prune deletes
  a latest location whose stamp is older than the retention of the observations (point 24), and
  a move older than the setting `move_retention_days` of `scout serve`, default 90, by the clock
  it prunes observations with. The SQLite store adds tables in a new schema version. The REST
  adapter lists locations and moves for each role.
- **Data protection** (point 9). The maintainer extended the specification's data protection
  constraint on 2026-12-27: the MAC addresses, resolved addresses, locations, and moves of
  endpoints can be personal data. Moves are kept no longer than their retention, the current
  location only while the device is seen. The plan carries the change in a commit of its own,
  which the maintainer accepts with the plan's pull request. The maintainer read "while the
  device is seen" on 2026-12-27 (point 24, which replaces point 21): a latest location stays for
  the retention, counted from when the device left it. The stamp of the location gives that
  count, so a switch whose table did not change for long does not cut it short. No ticket waits
  for an answer.
- **Known limits**, which the architecture overview states once their tickets land:
  - a switch that gives its forwarding table per VLAN only gives the default VLAN's (point 3);
  - two managed switches with an unmanaged one between them look adjacent;
  - a scope that spans a router finds no switch link at all, since the rule of two switches asks
    for every forwarding device of the scope and no MAC address crosses a router (point 13);
  - a port that leads to another switch is no uplink where no neighbour report is in force there
    and its table holds no MAC address of a forwarding device there, as where the other switch is
    not queried or its own MAC address aged out or was never learned (points 13 and 26):
    - an endpoint that no other switch learned at an access port is linked at that port, the port
      is shared, and an endpoint that ages out at its own switch first records a move to that port
      and back;
    - an endpoint at an access port of a queried switch that is also learned at such a port is at
      two access ports, and gets no link, no location, and no move;
  - a silent switch keeps its lists in force, so an endpoint that moved away from it stays at two
    access ports, with no link and no move, until the switch answers or its subjects end. An
    endpoint last learned at a switch that stays silent or is no longer asked keeps its stale link
    and its latest location, placed, until the switch's subjects end, one retention after its last
    answer. Then the endpoint and its link go, and its latest location is left and goes one
    retention later. The addresses a silent router resolves stay listed until the router's
    subjects end likewise (the plan subject-data-lifetime, clauses 34, 37, and 39 of
    API-subject-data-ends-after-absence);
  - an endpoint that a queried device shows to be itself by a serial number stays a second device
    until a merge by hand;
  - an endpoint leaves the devices, with its MAC address and the time it was first seen, once no
    entry in force names its MAC address; an entry of a switch that stays silent or is no longer
    asked stays in force until the switch's subjects end, one retention after its last answer
    (points 22 and 25, as the plan subject-data-lifetime bounds them; clause 37 of
    API-subject-data-ends-after-absence);
  - an endpoint that goes from address X to Y and back to X records one move, and a latest
    location gathers every address its device held at that port while the port stays;
  - the prune runs after a run alone, so a server that runs nothing keeps a move past its
    retention until the next run;
  - private MAC addresses make an endpoint of each address.
- The glossary gains *Forwarding entry*, *Resolution entry*, *Learned MAC address*, *Uplink*,
  *Location*, and *Move*. *Endpoint* widens to a device known by its learned MAC address. *Link*
  gains the state derived. Each ticket adds the terms it settles.

## Testing decisions

- The readings are tested against the agents of the simulator, beside the tests of the neighbour
  tables, through the reader the collector calls. Each cites API-forwarding-and-resolution-entries.
- The endpoint rules are tested through the inventory's `Deriver` from generated observations,
  beside the tests of the identity rules. Each cites API-endpoints-continued-by-their-device and G-5
  or G-10.
- The derived links and the moves are tested through the topology's `Deriver` from generated
  observations and devices, beside the tests of the links. They cite
  ARC-forwarding-links-only-beyond-doubt with G-9 and Q-3, and ARC-moves-kept-by-the-topology
  with G-7.
- A run end to end over the agents of the simulator, wired by `app` on a SQLite file, lists an
  endpoint, its derived link, and its move through the REST API, as the tests of runs do today.
- The stores pass the contract tests for locations and moves, and the SQLite store's migration
  test.
- The tests named in the *Enforcement* of the four ADRs are the names each ticket writes, so no
  implementing session changes an ADR.
- No existing test changes an assertion. Each ticket's criteria check it by a search of its diff
  against its own base, the head of the branch it starts from.

## Out of scope

- The per-VLAN reading of one vendor's BRIDGE-MIB, by a community or a v3 context per VLAN
  (point 3). It touches the credentials of a job, so it is a backlog entry.
- Vendor MIBs of forwarding or resolution tables.
- Queries of addresses that a resolution table names (question 7).
- The VLANs, trunks, aggregates, and STP states of G-11, beyond the map of a filtering database to
  its VLAN.
- The relaxed forms of the complement criterion, which derive switch links from incomplete tables.
- An alert on a move, and a merge of an endpoint into a device without a correction by hand.
- Credential code, which no ticket touches (DEV-agent-harness-of-three §11).
- Any change of an accepted ADR, or of the status of any ADR but the four flips of point 31, which
  the dispatcher makes (*ADR impact*).
- Any change of the specification but the data protection constraint of point 9, which the plan
  carries in a commit of its own.

## ADR impact

- Bind the work, as `nuc sense binding-adrs --sections --path` lists them for the paths of the
  tickets: API-devices-merge-by-identifier-strength, API-rest-on-axum-with-tokens,
  API-snmp-through-proto-snmp, API-subject-data-ends-after-absence,
  ARC-collector-between-core-and-protocols, ARC-hand-set-links-are-corrections,
  ARC-ports-and-adapters, ARC-protobuf-schemas, ARC-synchronous-core,
  ARC-topology-derives-after-the-inventory, OPS-rust-toolchain-gated-by-nuc,
  SEC-credentials-sealed-in-sqlite, and SEC-secret-scan-as-declared-check for the recording, and by
  their prose DEV-agent-harness-of-three, NUC-decisions-cite-tests, NUC-documents-are-fixed,
  NUC-large-work-is-planned, and NUC-main-only-via-pr.
- The plan proposes four ADRs, each in a commit of ADRs only before the plan's other commits:
  - API-forwarding-and-resolution-entries: the kinds, the lists, and the MIBs read;
  - API-endpoints-by-learned-mac, superseded by API-endpoints-continued-by-their-device: the
    endpoint as a device, its identifier, its lookup and
    recognition, and its resolved addresses;
  - ARC-links-derived-from-forwarding-tables, superseded by ARC-forwarding-links-only-beyond-doubt:
    the state derived, the uplink, and the two rules of a derived link;
  - ARC-moves-kept-by-the-topology: the location, the move, its retention, its store, and its API.
- Every ticket depends on at least one of them. The maintainer accepted the four on 2026-12-27
  (point 28). Only the maintainer decides an ADR and its status (DEV-agent-harness-of-three §1).
- A ticket implements its ADRs while they are proposed
  (NUC-decisions-are-proposed-then-accepted §4).
- Each ADR flips to accepted with the ticket whose tests first cite it
  (NUC-decisions-are-proposed-then-accepted §5). An accepted ADR that no test cites fails
  `nuc check` (NUC-decisions-cite-tests §3). The flips follow point 31, the dispatcher's
  decision of 2026-12-27 on where each flip lands:
  - API-forwarding-and-resolution-entries with ticket 01, and with it
    API-endpoints-by-learned-mac (superseded by API-endpoints-continued-by-their-device);
  - ARC-links-derived-from-forwarding-tables (superseded by ARC-forwarding-links-only-beyond-doubt)
    with ticket 03;
  - ARC-moves-kept-by-the-topology with ticket 07.
- A flip changes the header line and the index row alone, in a commit of ADRs only on the spec's
  `feat/` branch. The dispatcher makes it on the maintainer's recorded yes. The ticket's session
  does not make it.
- A ticket stops where the maintainer sent one of its ADRs back or superseded it, or where the
  ADR's text changed since the plan landed on `main` other than by its flip to accepted.
  - A change counts only in the clauses the ticket implements or reads. A correction of other
    clauses, in a commit of ADRs only on the `feat/` branch while the ADR is proposed, does not
    stop it; each ticket's stop of this kind reads so.
- No accepted ADR changes.
  API-endpoints-by-learned-mac (superseded by API-endpoints-continued-by-their-device) adds to
  API-devices-merge-by-identifier-strength,
  and ARC-moves-kept-by-the-topology adds a route to clause 7 of API-rest-on-axum-with-tokens, each
  without superseding it.
- ARC-moves-kept-by-the-topology extends clauses 8, 12, and 15 of
  API-derive-per-wave (superseded by API-subject-data-ends-after-absence) for moves
  and latest locations alone: under them pruning deletes no result, an adapter deletes no result,
  and the repository returns the earlier results as last committed (point 23, which replaces
  point 20). The acceptance of that ADR is the maintainer's explicit yes. The record's `Extends:`
  field takes `NUC-` clauses alone, so the ADR names the three clauses in its clause 6. The
  change of the specification moves the basis of the three clauses; its commit names clause 8
  alone and stays as it is, since the branch is not rewritten. The backlog entry on moves and
  latest locations exempt from API-subject-data-ends-after-absence by another ADR folds the two
  ADRs at the next normalization.
