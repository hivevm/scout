# Glossary — Scout Discovery

> The **vocabulary** of this project: the terms everyone, humans and agents alike, uses in code,
> comments, documentation, and ADRs. What an entry holds, and who adds it when, is
> [NUC-documents-are-fixed §5](adr/NUC-documents-are-fixed.md).

One term per concept, only terms specific to this domain.

List each synonym under _Avoid:_ as one to three words, without prose around them. A synonym
inside a longer term of this glossary, such as "shape" in **Node shape**, is no synonym there.

- **Adapter** — the part that translates between one technology and the core.
- **Aggregate** — several ports of a device bundled into one logical port toward one partner,
  known by the interface of the aggregate. Some vendors call an aggregate a trunk. A trunk of this
  glossary is another thing. _Avoid:_ port channel.
- **Alias** — the identifier the inventory gave a device that was later merged into another. A
  query by it finds the merged device. A split by hand hands it back to the side whose evidence
  it came with.
- **Bridge port** — a port of a device's bridge, by the number its bridge tables name it with. It
  maps to an interface where the device names one.
- **Collector** — the program near a network segment that queries devices and delivers
  observations, and nothing more.
  _Avoid:_ poller.
- **Complete list** — an observation of a table read in full. Only a complete list may mark
  entries as gone.
- **Core** — the domain logic, which names no protocol, vendor, or product.
- **Credential** — a secret by which a collector reads a device.
- **Device** — one physical or virtual unit that the system recognizes by its identifiers. A stack
  of several units is one device.
  _Avoid:_ node.
- **Domain module** — a replaceable part of the core that derives results from observations, such
  as the topology.
- **Endpoint** — a device seen at a switch port, without access of its own. The inventory knows
  it by its learned MAC address, also where no switch port names it.
- **Enrolment** — admitting a collector to the server with a certificate of its own.
- **Evidence** — the observations a derived result rests on.
- **Forwarding entry** — one row of a device's forwarding table: a MAC address, the port it was
  learned at, its VLAN, and its status.
- **Hop limit** — how many neighbour steps a run follows from its starting addresses.
- **Host** — a device that runs an operating system with software, such as a server or a
  workstation.
- **Identifier** — one way to recognize a device, rated strong (vendor with serial number, SNMP
  engine ID), medium (LLDP chassis ID, base MAC), or weak (IP address in a scope, name).
  _Avoid:_ fingerprint.
- **Job** — the order to one collector to query one target in a run.
- **Last answer** — the time of the last batch that holds an observation of a subject that shows
  an answer. _Avoid:_ last seen, for a subject.
- **Learned MAC address** — a MAC address a forwarding or a resolution entry names. It is a weak
  identifier of the device it names, not that device's own MAC address.
- **Link** — a connection between two ends, each a device and a port, with its evidence and
  its state: confirmed, one-sided, conflict, stale, set by hand, or derived. A derived link is any
  link the topology derives, of reports or of forwarding entries. A link of forwarding entries
  rests on forwarding entries alone: it is a link in the state derived, or a stale one at a silent
  device, and its end at an endpoint names no port.
  _Avoid:_ edge, cable.
- **Location** — where a link of forwarding entries places an endpoint: a port of a forwarding
  device, its VLAN where known, the addresses resolved to it, and when it was first seen there.
  Its latest location stays after it left, marked left.
- **Loop hint** — the record that a device reports itself as its neighbour, with the two ports of
  that link. It points at a loop and proves none.
- **Move** — the record that an endpoint's location differs from its latest location in its port,
  in its VLAN where both are known, or in an address the latest location did not hold, with its
  time and its evidence.
- **Native VLAN** — the VLAN a bridge port gives the untagged frames it receives: its PVID, as
  the bridge's tables name it.
- **Network device** — a device that forwards or filters traffic, such as a switch, a router, a
  firewall, or a wireless controller, as opposed to a host or an endpoint.
- **Observation** — one fact a source reports about a subject at a time: its source, time, scope,
  subject, kind, completeness, and payload.
- **Observation kind** — the named, versioned type of an observation, such as
  `topology.neighbor/1`.
- **Passive source** — a source that observes traffic without querying, such as Zeek or a flow
  export.
- **Placeholder** — a device known only from a neighbour's report, or named as the end of a
  link set by hand. It becomes a queried device once the system reaches it.
- **Port hint** — the record that a report names a port of a link's end that resolves to no
  interface of that device, while another report of the link names the interface. The link
  stands at that interface; the hint keeps the name that did not resolve.
- **Reachability** — the answer whether a source may reach a destination on a service: allowed,
  denied, or unknown, with the path.
- **Resolution entry** — one row of a device's resolution table, ARP in IPv4 and Neighbor
  Discovery in IPv6: an IP address, the MAC address it resolves to, the interface, and its type.
- **Routing address** — the address of an OSPF or BGP neighbour that a router reports: the
  neighbour's interface address on the shared link, or the address its BGP session runs to. It is
  never a router ID.
- **Rule** — one entry that allows or denies communication: a firewall rule, NAT, an ACL, a host
  firewall rule, a virtual network rule, or a Kubernetes NetworkPolicy.
- **Run** — one pass of discovery over a scope.
  _Avoid:_ sweep.
- **Scope** — a named part of the network: its allowed ranges, exclusions, credentials, and
  options such as OT probing.
  _Avoid:_ network area.
- **Server** — the central program that stores observations, derives results, and offers the API.
- **Shared port** — a port of a device behind which more than one neighbour sits that the system
  tells apart, each a device or a placeholder, such as one that leads to an unmanaged switch.
- **Sighting** — the observations of one subject in one run, read together as one look at a
  device. The identity rules assign sightings, not single observations, to devices.
- **Source** — what delivers observations: an adapter of a collector, a passive source, or a
  correction by hand. Every observation names its source.
- **Spanning tree** — the tree a bridge computes to keep its forwarding free of loops: its root
  and the state of each bridge port in it. The core names none of its protocols.
- **Stale** — the state of a link or entry that a later run did not confirm. A stale entry is kept,
  not deleted, until the subject that reported it ends, one retention after its last answer.
- **Start range** — a range of addresses a run sweeps. A run's start ranges lie within the allowed
  ranges of its scope and default to them.
- **Subject** — the identifiers by which an observation names the device it is about.
- **Target** — an address a job queries. Only an address in the allowed ranges of a scope becomes
  a target, and only while no address of its device lies in an exclusion.
- **Trunk** — a bridge port that is a tagged member of at least one VLAN. Its untagged frames
  belong to its native VLAN.
- **Uplink** — a port of a device whose forwarding table holds entries, at which a neighbour report
  of the device is in force, at which the device learned the MAC address of another such device,
  or that a neighbour report in force of another device names as the port of its neighbour where
  that port resolves to an interface of the device. A port that is no uplink is an access port.
