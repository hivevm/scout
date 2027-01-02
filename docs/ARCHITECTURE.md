# Architecture — Scout Discovery

> The system **as it stands today**: the parts it is built from, what each is responsible for, and
> how they fit together. It holds no rule and no decision. It names the ADR behind each structural
> choice; where it disagrees with an accepted ADR, the ADR is right and this document is stale. It
> is updated in the same change as the structure it describes
> ([NUC-documents-are-fixed](adr/NUC-documents-are-fixed.md)).
>
> **Last design revision:** 2026-12-28, due after 150 changes. The number is this project's to
> set ([NUC-design-is-revised §4](adr/NUC-design-is-revised.md)).

## Context

What sits outside the system and what crosses its boundary. A diagram earns its place here more
than anywhere else, and none beats one that has stopped being true.

The host crosses the boundary through its adapter alone: what the host reads and the scripts
that call it, on GitHub under `.github/`, the project's own checks among them. The core of the
template, the git hooks and the skills, and in a project its own scripts under `scripts/` with
the library under `scripts/lib/` they source, needs git and bash alone
([NUC-host-is-an-adapter](adr/NUC-host-is-an-adapter.md)). Its hooks hand their work to `nuc`
where it is installed ([NUC-hooks-and-index-run-nuc](adr/NUC-hooks-and-index-run-nuc.md)).
`nuc` runs the checks and sensors of the list it carries for the template release the tree
names, and beside them the checks `nuc.toml` declares as `[[check]]` tables
([NUC-checks-run-by-nuc](adr/NUC-checks-run-by-nuc.md)).

The system is one server process, `scout serve`. Across its boundary:

- operators and their tools call the REST API with a bearer token, over TLS, or on a loopback
  address without it;
- the server queries the SNMP agents of the devices in the allowed ranges of a scope, and only
  reads them;
- the server keeps its state on its own disk: the SQLite database, the key file that opens the
  credentials in it, the state directory of the SNMP adapter, and the configuration file `serve`
  reads, with the certificate and its key where it serves TLS.

## Building blocks

The parts the system is made of, each with one responsibility, named in the vocabulary of
[`GLOSSARY.md`](GLOSSARY.md). One level deep, deeper only where the size of a part earns it. The
golden path and the test pattern an agent copies from are named here.

The crates follow [ARC-ports-and-adapters](adr/ARC-ports-and-adapters.md); the arrows of their
dependencies point inward only, which the architecture test in `crates/app/tests/` holds. It
gives each crate a role: core (`core-model`, `core-app`, `mod-*`), adapter (`adapter-*`), wiring
(`app`), or collector (`collector`, between the core and the protocol adapters,
[ARC-collector-between-core-and-protocols](adr/ARC-collector-between-core-and-protocols.md)); a
crate of none of them, such as `fuzz`, has the role other, which no role rule binds.

- **`core-model`** — the envelope of an observation, the observation kinds the core knows, the
  devices derived from them and the one lookup of a device among them by its identifiers, the
  topology derived from the neighbours they report, the scopes discovery is bound to and the
  `Name` that keeps the rule of their names, the ranges of a scope, which hold each address in its
  canonical form, so that an IPv4-mapped address counts as its IPv4 address, the jobs of a run,
  and the credentials a collector reads a device with, which the scan dispatch takes beside a job
  and whose secrets show themselves to no formatter and zero their memory on drop. A range never
  holds the IPv4-mapped block, and a range of IPv6 with exactly one end in it is refused. The
  crate's one function of the lists in force, by the order stored, serves every domain module, as
  does its reading of the run and the kind of an observation
  ([API-subject-data-ends-after-absence](adr/API-subject-data-ends-after-absence.md)). Its one parse
  of the
  enterprise number of an object identifier serves the adapter that names a vendor by it and the
  inventory that keeps it. Its one rule of what names no device, and of what a device's own list
  of addresses leaves out, serves the topology, discovery, and the inventory, and its one check of
  a virtual MAC address of VRRP or HSRP, which names no device either, serves the topology and the
  inventory
  ([API-neighbours-end-at-their-endpoint](adr/API-neighbours-end-at-their-endpoint.md)).
  It names the kind `topology.forwarding/1`, one entry of a device's forwarding table, and the weak
  identifier `learned-mac`, a MAC address such an entry names. Its one rule of the MAC addresses
  that name no device, the empty, the all-zero, a group address, and a virtual router's, serves
  the inventory
  ([API-endpoints-joined-by-one-device](adr/API-endpoints-joined-by-one-device.md)). Its
  one
  lookup by a MAC address, `MacLookup`, beside the lookup of a device by its identifiers, names the
  device that holds a MAC address as its own, as its base MAC address or chassis ID, as the MAC
  address of an interface, or by a forwarding entry of the status `self` of its lists in force,
  where exactly one device does, and none where several do. It serves the inventory. A device
  lists, apart from the addresses it holds, the addresses that resolution entries resolve to its
  MAC addresses, each with that MAC address and its evidence.
  Its rule of what names no device and its canonical form of an address read an IPv6 address
  without its zone. Its one writing of the identifier of a placeholder, `placeholder_id`, serves
  the topology and the inquiry of the links alike. Its types are generated from the Protobuf
  files under `schema/`
  ([ARC-protobuf-schemas](adr/ARC-protobuf-schemas.md)); a payload stays the bytes its source sent.
- **`core-app`** — the ports and the flows behind them. Inbound: the observation intake, the
  inquiry, where the filter of the links reads a placeholder of the kind address in canonical
  form, and the definition of scopes, which refuses allowed ranges of more than 65,536
  addresses and a hop limit over 16; a scope's name, like a token's, is a `Name` of `core-model`,
  whose constructor alone keeps the rule of a name.
  Outbound: the repository, which takes a batch alone as one unit of work and marks the scopes it
  stored in, and the derivation of one marked scope as another, which removes its mark
  ([API-subject-data-ends-after-absence](adr/API-subject-data-ends-after-absence.md)), keeps the
  scopes by name, lists the latest locations and the moves by a scope, a device, and a page, and
  stamps a latest location from the `Clock` its caller supplies when a derivation first stores it
  as left, keeps the stamp while it stays left, and drops it when it is stored as placed, by the
  rule `stamp` that every adapter shares
  ([ARC-moves-kept-by-the-topology](adr/ARC-moves-kept-by-the-topology.md)); the token port,
  which keeps each token of the API by the SHA-256 hash of its secret, with its `Name` and its one
  role, takes a `Name` to revoke or delete one, and refuses,
  in the transaction of its write, to revoke or delete the last unrevoked administrator token;
  the credential store, which keeps each credential
  sealed under its unique name with its scope, its kind, and its user name in clear, and the check
  value of the key; the Sealer, which seals and opens a value bound to its associated data; and the
  scan dispatch, which queries the target of a job with the credentials of its scope, returns the
  observations of the query, and discards on request every credential and key it keeps. The
  `Keyring` seals a credential whole, behind a byte of its format and bound to its name and scope,
  before the store keeps it; it refuses a key that does not open the check value; it hands a job
  of a scope only the credentials of that scope, each opened under it, and names one that does not
  open; and it writes each replacement or deletion with the `Gate` of the runs closed, and has it
  discard before it opens again
  ([SEC-credentials-sealed-in-sqlite](adr/SEC-credentials-sealed-in-sqlite.md)).
  The `Runner` offers the steps of a run, which `app` drives in threads of its own
  ([ARC-synchronous-core](adr/ARC-synchronous-core.md)): it begins a run over a defined scope from
  start ranges within the scope's allowed ranges, of 65,536 addresses at most, its hop limit
  bounded by 16; asks its `Planner` for
  the jobs not yet dispatched and for the failures of what a job returned, since it decodes no
  payload; runs a job by opening the credentials of its scope anew and dispatching it through the
  `Gate`, which a job holds from opening its credentials until its dispatch returns, and which a
  change of a credential closes, so no job dispatches between its commit and the discard; hands
  what came back to the intake of the runs, which stores it and marks its scope without a
  derivation, unless a failure of it is the server's, such as the step `client`, which it does not
  store; derives the run's scope where it is marked at the end of each wave, before it plans the
  next, and names a derivation that failed as a failure of the server; and keeps each run's
  targets done, open, and failed, and the credentials that did not open, in memory, and of a
  finished run its status alone.
  The `Core` takes a batch from outside a run in, stores what changed, and derives each marked
  scope of the batch before it returns; a derivation has every domain module derive the whole
  scope anew, from its observations and the module's own earlier results there
  ([API-subject-data-ends-after-absence](adr/API-subject-data-ends-after-absence.md)).
  The modules derive in the order `app` wires them, each with the devices the modules before it
  derived for the scope in the same unit of work, so the topology derives after the inventory
  ([ARC-topology-derives-after-the-inventory](adr/ARC-topology-derives-after-the-inventory.md)).
  The repository lists the derived devices and the derived links, each by a filter and a page, each
  link with its scope.
  Every port is synchronous
  ([ARC-synchronous-core](adr/ARC-synchronous-core.md)). Its feature `contract` holds the tests
  every adapter of the repository passes, for the adapters' dev-dependencies alone.
- **`mod-inventory`** — a domain module: derives devices from observations by their identifiers.
  It reads the observations of a scope into sightings, one per subject and run, in the order
  they were seen, and assigns them to devices by its identity rules
  ([API-neighbours-end-at-their-endpoint](adr/API-neighbours-end-at-their-endpoint.md)):
  strong and medium identifiers merge unless a strong one contradicts, a weak one never merges two
  devices, and a correction by hand wins. The sides of a correction name identifiers, or devices
  by the identifiers the inventory gave them. Each device names the merges and conflicts it rests
  on. A device keeps the identifier it got when it was first seen: it continues each identifier and
  alias of the earlier devices whose evidence it shares. A device merged into it leaves its
  identifier as an alias with the evidence it came with, which a split by hand hands back to that
  side. Each device holds the time it was first seen, which decides which identifier a merge
  keeps. A sighting is recognized as the device that holds an address it was asked at in the scope
  now, where the sighting or that device is known by weak identifiers alone and their sysObjectIDs
  agree or one is unknown. So a device known by its address keeps its identifier when it answers
  with a strong or medium identifier. Failing that, a sighting with weak identifiers alone is
  recognized as the device founded last of those known by weak identifiers alone that were asked at
  an address it was asked at. A virtual MAC address of VRRP or HSRP counts as no identifier. A new
  device takes its identifier from its scope and its best strong or medium identifier, or, known by
  weak identifiers alone, from the first address it was asked at, or else the first identifier of
  its subject, and its sysObjectID where known. Nothing random enters it, and one handed out before
  is told apart by a suffix. A split keeps the identifier on the side seen first, and a side without
  an alias of its own gets a new one. A side of a correction named by a device outlasts the device's
  move to another address. A known limit: where nothing but a split by hand tells two devices with
  the same serial number apart, a sighting of that serial number at a new address goes to the device
  founded first, whichever of the two moved. The operator may then see the move on the wrong device,
  while the other device keeps its old address and state. A second known limit: one correction
  undoes a merge whose side joined a device before that side was ever seen alone. It names the side
  by its identifiers, splits it off, and gives it an identifier. Where the two sides differ in
  nothing but their addresses, such as one serial number at two addresses, that split lasts only
  while each device stays at its address. A second correction that names both devices then makes the
  split outlast a move. The operator writes both, and both stay in force. A merge by hand that names
  devices records no sides. The operator undoes it by a split of the same devices under the same
  subject. A device's components, interfaces, VLANs, bridge ports, aggregate ports, spanning tree,
  and listed addresses are those of its lists in
  force, each list keyed by subject and kind within the device and ranked by the order stored: a
  complete list replaces the lists stored before it, an incomplete one only adds, and a device
  lists those of all its subjects together
  ([API-subject-data-ends-after-absence](adr/API-subject-data-ends-after-absence.md)). Its VLANs
  and its bridge ports are listed by number, and `core-model` decides a trunk, a bridge port that
  is a tagged member of a VLAN, with its PVID as its native VLAN
  ([API-bridge-and-resolution-entries](adr/API-bridge-and-resolution-entries.md)). Its aggregates
  are listed by the aggregate's interface index, each with its member ports and the partner
  systems they name; a port attached to the aggregate 0 belongs to none. Its spanning tree is the
  one entry in force of its spanning tree lists, and each bridge port carries its spanning tree
  state.
  So a stack renumbered from one address to another lists the units of both subjects, a unit that
  left among them, until the subject of the old address ends, one retention after its last answer;
  then it lists those of the new address alone and keeps its identifier. A device leaves the
  devices at the first derivation without a stored observation that reads into a sighting of it,
  as once its subjects ended, and its identifiers, aliases, and time first seen go with it. Back
  again, it takes its identifier as a new device does, with the time first seen of its return and
  no alias. So it gets the identifier it had where it comes back with the identifier it was named
  by and that is still its best one. A device named by a serial number that comes back with an
  engine ID is named by the engine ID. A correction by hand that names a device no longer held
  waits. A side that names identifiers applies in the first derivation in which a device holds them
  again. A merge by hand whose side names a device applies at the latest in the derivation after
  the one in which a device takes that identifier again
  ([API-subject-data-ends-after-absence §37, §38](adr/API-subject-data-ends-after-absence.md)).
  Known limits: a merge by hand that names devices does not join a side that left while its merged
  device stayed, and a split by hand that names devices does not keep apart a side that left; a
  correction that names identifiers does both. A device lists no unspecified or loopback address of
  its own, but keeps each address it was asked at. It reads the learned entries of the forwarding
  lists in force and the dynamic and static entries of the resolution lists in force too, and
  makes one sighting per MAC address and run of those whose MAC address names a device, known by
  its `learned-mac` and asked at no address. Such a sighting joins the device that holds its
  `learned-mac`, where exactly one does, and else founds an endpoint, named by its scope and its
  `learned-mac`. The sighting of a later run continues the
  identifier of the earlier endpoint that holds its `learned-mac`, also once the list it was founded
  on is no longer in force. A MAC address that a device holds as its own names that device, by the
  lookup of `core-model`: such a sighting founds and joins nothing, where a sighting seen before it
  or of the same run holds the MAC address. A sighting holds a MAC address of its interfaces or of
  its `self` entries from the time it read it, for as long as a list in force of its subject still
  lists it, so a later query of the device does not take it away. The times within one run do not
  say which device came first. A sighting of a query that no rule above joins, and whose interface
  lists the `learned-mac` of exactly one device, joins that endpoint, while it is known by weak
  identifiers alone, no split by hand keeps the two apart, and no sighting of a query has joined
  it yet, in the order seen. A merge by hand comes after every sighting, so it counts as no such
  join. The endpoint keeps its identifier,
  within the limits below, and the join names the `learned-mac` and what does not move of the query,
  its strong and medium identifiers or else its addresses, as its sides
  ([API-endpoints-joined-by-one-device](adr/API-endpoints-joined-by-one-device.md)). Each
  device lists the
  addresses that the resolution entries in force resolve to its MAC addresses, each with its MAC
  address and those entries as evidence. Its MAC addresses are those it holds as its own, where no
  other device does, and its `learned-mac`, where no device holds that MAC address as its own and
  no other device holds it as its `learned-mac`. It lists them apart from the addresses it holds,
  so they recognize no device, and lists one outside the allowed ranges too; a run queries none of
  them. An address a router resolves goes from the devices once the router's subjects end, with its
  resolution lists. A sighting of a query also continues the identifier of the earlier device whose
  `learned-mac` one of its interfaces lists, where exactly one earlier device holds such a
  `learned-mac`, that device is known by weak identifiers alone, the device of the sighting
  continues no other earlier device, and no split by hand keeps the device of the sighting and that
  device apart.
  Of several such devices, the one whose sighting was seen first continues it. So the endpoint
  keeps its identifier also where the switch that learned it is read again in the run of the
  device's first query
  ([API-endpoints-joined-by-one-device](adr/API-endpoints-joined-by-one-device.md)).
  Known limits:
  - A device known from an earlier derivation before it lists the MAC address of an endpoint does
    not continue the endpoint, nor does one that a split by hand keeps apart from it or whose
    interfaces name a second earlier endpoint. While the list the endpoint was founded on is in
    force, the two stay apart until a merge by hand. Once a list of a later run replaces it, the
    device keeps an identifier of its own, and the endpoint's identifier ends. Nor is an endpoint
    continued that no list in force named at a derivation before its device answered: it left the
    earlier results.
  - The joined device holds the `learned-mac` and names the merge only while the forwarding or
    resolution list the endpoint was founded on stays in force. After that it keeps the identifier
    alone.
  - An endpoint that a queried device shows to be itself by a serial number, where the endpoint
    already joined another device or the device lists no interface of that MAC address, stays a
    second device until a merge by hand. So does a second queried device that lists the MAC
    address of an endpoint that a first joined, whether the joined device is known by a strong or
    medium identifier or by weak identifiers alone. Where a clock that runs behind stamps the
    second device's sighting before every sighting of the first, the second joins the endpoint and
    the first founds a device of its own.
- **`mod-discovery`** — a domain module: decides the targets of a run. From a scope, the ranges
  the run starts from, and the observations and jobs of the run so far, it yields the jobs not yet
  dispatched: each starting address in an allowed range, then each neighbour a target reported in
  the allowed ranges, within the hop limit. Reports that share an address name one device; it
  gets one job per run, and none while any of its addresses lies in an exclusion. An address that
  names no device joins no two reports, and an IPv4-mapped address counts as its IPv4 address, in
  a report and in an allowed range, an exclusion, or a starting range. It names each neighbour it
  does not follow, with the reason. It is the `Planner` of a run, which `app` wires, and reads
  the `collect.failure/1` of a job for it: the step `client` is the server's fault.
- **`mod-topology`** — a domain module: derives links from the `topology.neighbor/1` reports of a
  scope and the devices of the inventory. Its lists in force of a device's neighbours by one
  protocol count, by the order stored: a complete list replaces the lists stored before it; an
  incomplete list only adds. Each end is a device or a placeholder, with its port resolved to an
  interface by the type of its identifier. It finds the device of a report among the inventory's
  devices by the lookup of `core-model`, since a `mod-*` crate depends on no other
  ([ARC-ports-and-adapters](adr/ARC-ports-and-adapters.md)). A chassis ID or a management address
  that names no device is no identifier of a neighbour, nor is a chassis ID that is a virtual MAC
  address, and a neighbour left with none gives no link and no placeholder. Such a report still
  names its reporter's port, with its description, and adds no neighbour to it, so it alone makes no
  port shared. A report of a neighbour that no device holds ends at the endpoint that holds its
  chassis ID as its `learned-mac`, where exactly one device holds it so, that device is known by
  weak identifiers alone, and no sighting of a query has joined it, and founds no placeholder
  ([API-neighbours-end-at-their-endpoint §23](adr/API-neighbours-end-at-their-endpoint.md)). The
  topology reads the last two from what the inventory lists: the endpoint holds no identifier but
  its `learned-mac`, and was asked at no address. A sighting of a query whose subject names no
  address and no identifier that recognizes a device, such as a virtual router MAC address alone,
  leaves neither, so a report still ends at an endpoint that such a sighting joined. The collector
  names each subject by the address asked, so no run sends one. So a neighbour that no run
  queries, whose MAC address a switch learned, shows once; a report of it that names no chassis
  ID, such as one by CDP, still founds a placeholder beside the endpoint. Any other report of a
  neighbour that no device holds finds its placeholder by its strongest
  identifier that names exactly one placeholder, unless the two contradict, else joins the one
  founded first of those its identifiers name and it does not contradict, else founds one. A chassis
  ID both hold decides whether they contradict; else names that one protocol reported do, and names
  of two protocols never contradict. Once all reports are read, each placeholder in the order
  founded takes the first of its identifiers no earlier one took, a chassis ID, then an address,
  then a name, and within one kind the value that sorts first as text. One whose every identifier is
  taken joins the one founded first that holds its first identifier, and no id takes a suffix, all
  by
  [API-neighbours-end-at-their-endpoint §22](adr/API-neighbours-end-at-their-endpoint.md). A
  management address counts in its canonical form, so an IPv4-mapped address names the device or the
  placeholder at its IPv4 address. A device is silent where the failure list in force of each of its
  subjects, keyed by the whole subject the list names, says the target did not answer
  ([API-subject-data-ends-after-absence](adr/API-subject-data-ends-after-absence.md)). An address no
  longer asked
  keeps the last failure list of its subject in force, so it keeps its device from turning silent
  until that subject ends, one retention after its last answer
  ([API-subject-data-ends-after-absence §27, §34](adr/API-subject-data-ends-after-absence.md)).
  A link is confirmed,
  one-sided, in conflict, stale, set by hand, or derived, and names its evidence; only a port that
  resolves to an interface contradicts, and a port name that does not resolve is kept as a port
  hint. Two reports that name each other's port by names that resolve to no interface confirm a link
  only where each names the other's port as the other names its own. It also yields the ports
  reported, the shared ones marked, and a hint at each loop. A link set by hand, a
  `topology.correction/1`, wins at its ports: a derived link with the same two ends joins its
  reports to it, and another derived link at either port is not listed
  ([ARC-hand-set-links-are-corrections](adr/ARC-hand-set-links-are-corrections.md)). An end of such
  a link that names the placeholder of an address ends at the device that holds the address as
  written, else at the device of its canonical form, else stays as the placeholder of its canonical
  form. It derives a link in the state derived from each endpoint that a forwarding device learned
  at a port that is no uplink, from the `topology.forwarding/1` lists in force of each device, read
  by the same rule of lists. A device is a forwarding device where its lists in force set a MAC
  address; a port is an uplink where a neighbour report of the device is in force at it, where a
  report in force of another device names it as the port of its neighbour and it resolves to an
  interface of the device, or where the device learned another forwarding device there. Only an
  entry of the status `learned` at an interface of its reporter places a device, which its MAC
  address names by the lookup of `core-model`, else as the endpoint that holds it as its
  `learned-mac`. An endpoint learned at two such ports, or also at an interface its reporter does
  not have, gets no link, a link set by hand wins at its port, and no link in the state derived
  stands beside a link that reports give between the same two devices. The link's evidence is its
  entries, its end at the endpoint names no port, the endpoint counts as a neighbour of the port,
  and at a silent device it is stale
  ([ARC-forwarding-links-only-beyond-doubt](adr/ARC-forwarding-links-only-beyond-doubt.md)). It
  derives a link in the state derived between two forwarding devices too, at facing ports that no
  neighbour report makes an uplink, from either side, where each learned the other there, the
  forwarding devices each learned there are disjoint, and together they hold every other forwarding
  device of the scope; a port that this rule would link to more than one port gives no such link,
  and a device that learned another forwarding device at an interface it does not have gets none,
  since that entry leaves its sets in doubt. Its evidence is the entries of both ports that name the
  other device, each device counts as a neighbour of the other's port, and a link set by hand, a
  link of reports between the two, and silence act on it as on the link of an endpoint. Known
  limits: two managed switches with an unmanaged one between them look adjacent; a scope that spans
  a router finds no switch link, since no MAC address crosses it; a port to another switch that no
  neighbour report names, from either side, and with no MAC address of a forwarding device in its
  table is an access port, so an endpoint behind it is linked there and the port is shared, and an
  endpoint of a queried switch also learned there gets no link, no location, and no move; an
  endpoint that moved away from a silent switch has no link, since that switch keeps its lists in
  force until its subjects end.
  It gives each endpoint that a listed link of forwarding entries places a location: the forwarding
  device and its port, the VLAN the entries name where they name one, the addresses the endpoint
  lists as resolved to it, the time it was first seen there, and the entries as its evidence. From
  its earlier results it keeps each device's latest location, marked placed while a link places the
  device there and left otherwise, also once the inventory no longer holds the device; while the
  forwarding device and the port stay, the latest location keeps each address it held and the time
  first seen. A location that differs from the latest location in its forwarding device or port,
  in its VLAN where both are known, or in an address the latest location did not hold records a
  move. The move's time is the earliest `observed_at_ms` of the observations that show what
  differs, the entries of the new port or VLAN or the resolution entries of the new address, and
  they are its evidence. A device without a location now records no move, and the topology drops
  no move ([ARC-moves-kept-by-the-topology](adr/ARC-moves-kept-by-the-topology.md)). An endpoint
  last learned at a switch that stays silent or is no longer asked keeps its stale link and its
  latest location, placed, until the switch's subjects end, one retention after its last answer.
  The derivation after that prune finds no list of the switch: the switch and the endpoint leave
  the devices, the link goes, and the latest location turns left, stamped by that derivation, so
  it goes one retention later
  ([API-subject-data-ends-after-absence §39](adr/API-subject-data-ends-after-absence.md)). Known
  limit: an endpoint that the inventory gives a new
  identifier, in the cases the continuation of `mod-inventory` leaves out, keeps the latest
  location of its old identifier, left, and gets one of its new identifier without a move, so a
  move across that change is lost.
  It is the `Deriver` `topology`, and reads the devices of the inventory and its own earlier
  results from its derive input.
- **`collector`** — runs a job through the reader of one protocol, behind the scan dispatch port.
  It waits before each request until it keeps the rate per collector and the rate per target, 2%
  below each, and counts a request to a target from when it returned. A request the reader's
  library sends together with one of its own, such as an SNMPv3 engine discovery, takes two
  slots. It hands a discard of the scan dispatch to its reader. It stamps what the reader
  observed into observations of the job's run and scope, each
  with an id that names when the collector started. It makes the failures of a query one complete
  list under the asked address, and sends the empty list, of a target that answered, where the
  reader sent no failure; it decodes no payload
  ([API-subject-data-ends-after-absence](adr/API-subject-data-ends-after-absence.md)).
  It has the role collector, between the core and the protocol adapters, neither core nor
  adapter: it implements the port of `core-app`, names no adapter, and no core crate names it;
  each protocol adapter implements its trait `Reader`, not the port, with `core-app` for its tests
  alone
  ([ARC-collector-between-core-and-protocols](adr/ARC-collector-between-core-and-protocols.md)).
  `app` builds it with the SNMP reader and puts it behind the `Gate` of the runs. It runs in the
  server's process. A known limit: the collector part of Q-7, that the server accepts observations
  only from enrolled collectors over mutual TLS, has no test, since no collector runs apart from
  the server and none is enrolled. The traceability check counts Q-7 as tested all the same,
  since the tests of its API part cite it. A spec that runs the collector in a process of its own
  takes the part up, with enrolment.
- **`adapter-snmp`** — the SNMP reader of the collector, on `proto-snmp` of IMEdge by git, pinned
  by rev, on the async-snmp release from crates.io, 0.20.2 today, with no patch
  ([API-proto-snmp-on-the-release](adr/API-proto-snmp-on-the-release.md)). With the first credential
  of the job that the target answers, it reads the system group and the engine ID, then the
  ENTITY-MIB, IF-MIB, and IP-MIB tables, then the neighbour tables of LLDP-MIB and CISCO-CDP-MIB,
  then the forwarding table `dot1qTpFdbTable` of Q-BRIDGE-MIB, or `dot1dTpFdbTable` of BRIDGE-MIB
  where the first has no row, column by column with GetBulk; it sends no Set. It sends each
  forwarding entry as one `topology.forwarding/1`, whatever its status, mgmt as `static`, its
  bridge port mapped to its interface by `dot1dBasePortIfIndex`. An entry of Q-BRIDGE-MIB carries
  the VLAN of its filtering database where `dot1qVlanFdbId` of `dot1qVlanCurrentTable` maps
  exactly one VLAN to it, a VLAN counted once across its time marks, and 0 otherwise, every entry
  0 where the map was cut off. An entry of BRIDGE-MIB carries VLAN 0
  ([API-bridge-and-resolution-entries](adr/API-bridge-and-resolution-entries.md)). Beside
  the forwarding table it reads `dot1qVlanStaticName` of `dot1qVlanStaticTable` and
  `dot1dStpPortState` of `dot1dStpPortTable` of BRIDGE-MIB on every device. It reads the map of
  the bridge ports and `dot1qVlanCurrentTable`, its filtering databases and `dot1qVlanStatus`,
  only where a table of the bridge has a row: either forwarding table, the static VLAN table, or
  the spanning tree port table. It sends each VLAN of both tables once as one
  `inventory.vlan/1`, with its name from the static table, and its status permanent(2) as
  `permanent`, dynamicGvrp(3) as `dynamic`, every other value as `other`, and `inactive` where the
  current table lacks it
  ([API-bridge-and-resolution-entries](adr/API-bridge-and-resolution-entries.md)). The
  VLANs are complete where both tables were read to their end; a cut of the static table is a
  failure of the step `vlans`, and a cut of the current table is a failure of `vlans` too, and
  also of the forwarding table where that table read it for its VLANs: each list a cut leaves
  incomplete sends a failure of its own step. Where a VLAN table was cut off, it sends only the
  VLANs whose row of that table it read, so that an incomplete list states no status and no name
  it did not read. Where a table of the bridge has a row, it also reads the port lists
  `dot1qVlanCurrentEgressPorts` and `dot1qVlanCurrentUntaggedPorts` of the current table, where
  its filtering databases and statuses were read to their end, the port lists
  `dot1qVlanStaticEgressPorts` and `dot1qVlanStaticUntaggedPorts` of the static table, where its
  names were read to their end, and `dot1qPvid` of `dot1qPortVlanTable`. It sends each bridge port
  that the map, an egress list, the PVIDs, or the spanning tree port table name once as one
  `inventory.bridge-port/1`: its
  interface by the map, 0 where the map names it not, a VLAN's members from the current table, or
  from the static table where the current table gives the VLAN no egress list, a port in the
  egress list alone a tagged member and one in both lists an untagged member, by the bit order of
  a `PortList`, its PVID as its native VLAN, and its `dot1dStpPortState` as its state, disabled(1)
  to broken(6) by their names, every other value as `other`, and empty where the port table lists
  it not. The bridge ports are complete where the map, the PVIDs, both VLAN tables, and the port
  table were read to their end; a cut of any of them is a failure of the step `bridge-ports`. A cut
  of a VLAN table sends no bridge port, and a cut of the map, the PVIDs, or the port table sends
  only the ports whose row of it was read. Where the port table has a row, it reads the group
  `dot1dStp`, its priority, designated root, root cost, and root port, with `dot1dStpVersion` of
  RSTP-MIB in one Get, and sends the bridge's spanning tree as one `inventory.spanning-tree/1`:
  stpCompatible(0) as `compatible`, rstp(2) as `rapid`, every other version as `other`, and none
  as empty; the root's priority and MAC address from a designated root of eight octets, 0 and
  empty from one of another length; and the root port's interface by the map. Where the port table
  has no row, the spanning tree is one complete observation that sets nothing. A failed Get of the
  group, a cut of the port table before its first row, and a cut of the map are each a failure of
  the step `spanning-tree`; the spanning tree is then sent only where the group was read and the
  map's row of its root port, if it has one, too. Then it reads `dot3adAggPortAttachedAggID` of
  `dot3adAggPortTable` of IEEE8023-LAG-MIB on every device, and
  `dot3adAggPortPartnerOperSystemID` where that column has a row and was read to its end, and
  sends each row, whatever its aggregate, as one `inventory.aggregate-port/1`: the port's
  interface, the aggregate's interface, 0 for none, and the partner's system, empty where it has
  not six bytes or each is zero. Where that table has no row, and the interface table gave an
  interface of IANA type `ieee8023adLag(161)`, it reads `ifStackStatus` of `ifStackTable` of
  IF-MIB instead: a row whose higher interface is of that type stacks its lower interface under
  that aggregate, with no partner, and a row whose lower interface is 0 names no port. A cut of
  either table is a failure of the step `aggregates`, and so is a cut of the interface table
  where the aggregate port table has no row, since the types that decide the stack table may not
  all have been read; where the attached column was cut off, it sends no port, and where the
  partner column was cut off, only the ports whose partner it read. Last it reads the resolution
  table `ipNetToPhysicalTable` of IP-MIB, IPv4 and IPv6, and also the
  deprecated `ipNetToMediaTable` where the first holds no IPv4 row, and sends each entry as one
  `net.resolution/1`, whatever its type, a local(5) as `local` in both tables. An entry's MAC
  address of another length than six bytes is sent empty, an address that is neither IPv4 nor
  IPv6, its index malformed included, is sent empty, and a zoned address without its zone; only a
  row of the physical table whose index holds fewer than three arcs is skipped. A row of the
  physical table counts as an IPv4 row once its address reads as one. A device that
  gives no forwarding and no resolution table costs eight requests for them, one per column read,
  one more for the static VLAN table, one more for the spanning tree port table, one more for the
  aggregate port table, and none for a map, the current VLAN table, the port lists, the PVIDs, the
  group `dot1dStp`, or the stack table. A known
  limit: a switch that gives its forwarding table per VLAN alone, by a community or a v3 context
  per VLAN, gives the reader the table of its default VLAN only, so its endpoints in other VLANs
  stay unknown; the backlog holds that reading. Further known limits: a device that gives its
  VLANs by IEEE8021-Q-BRIDGE-MIB alone, or by a vendor's tables alone, lists no VLAN, since the
  reader reads neither; and a bridge whose forwarding tables and static VLAN table are all empty
  reads no map and no current VLAN table, so it lists no VLAN and no bridge port. A static
  aggregate that neither IEEE8023-LAG-MIB nor the stack table shows, but only a vendor's table,
  stays unknown; the Zyxel switch of the walk of G-11 is such a device, and lists no aggregate.
  A device under MSTP or PVST+ lists the one instance the group `dot1dStp` shows, the common one
  or that of its default VLAN, and its other instances stay unknown; no port role is read; and
  RSTP's discarding state shows as whichever state the device sends for it, since BRIDGE-MIB names
  none. A device that gives no `dot1dStpVersion` lists its spanning tree with the version empty;
  the Zyxel switch of the walk of G-11 is such a device.
  Its system answer names the vendor of an enterprise number in its own short table of the IANA
  registry, and the model where a vendor's devices give it as their description, so that no
  vendor name stands in the core. A table read to its end is a complete list, and its component
  table read with no row is one complete observation of an empty payload, a complete list with no
  entries. A neighbour table read with no row is one
  complete `topology.neighbor/1` that sets its protocol alone, so that it replaces the list of that
  protocol and names no neighbour. The local LLDP port comes from the local port table, with its
  number beside it. A table cut off, or a neighbour table with a row whose index has not the arcs
  of its MIB, is marked incomplete, with a `collect.failure/1` that names the step and says the
  target answered. An answer that the async-snmp release refuses to decode, such as one with an
  INTEGER out of its range, ends its request as a timeout: the request is sent again while retries
  are left, and its list is marked incomplete in the same way, with the reason of a timeout.
  A v3 request whose engine proto-snmp may not know takes two slots of the pace,
  one for the engine discovery. The pair at a rate of one per second and the repeat after an agent
  restarted are the exceptions to the rate per target, in the doc of the `Pacer` of
  `collector`. It must not write the credentials anywhere, log them, or return them, nor name one
  in an observation. It may keep them and the keys derived from them in memory, for later queries
  of the same target, until a discard drops its whole proto-snmp client with its caches of clients
  and keys; the next query opens a new one
  ([SEC-credentials-sealed-in-sqlite](adr/SEC-credentials-sealed-in-sqlite.md)). A query in
  flight ends on the client it began with.
  Its tests query an agent of async-snmp in the test process, a responder of their own that
  pads DES and 3DES with a whole block, and one that answers SNMPv2c with an INTEGER out of its
  range. Its cargo feature `fuzzing` opens a hidden seam, the
  decoding of a query fed with answers a script of bytes makes up, one path per part of the query,
  among them `snmp_forwarding` for BRIDGE-MIB's forwarding table and `snmp_vlan_forwarding` for
  Q-BRIDGE-MIB's with its VLAN map, each with the map of the bridge ports, `snmp_vlans` for the
  VLANs of the static and the current VLAN table, `snmp_bridge_ports` for the bridge ports of the
  map, the port lists, and the PVIDs, `snmp_aggregates` for the aggregate port table of
  IEEE8023-LAG-MIB, `snmp_stacked_aggregates` for the interface types and the stack table read
  where that table has no row, `snmp_spanning_tree_ports` for the states of the spanning tree port
  table with the map, `snmp_spanning_tree` for the group `dot1dStp` and its version, and
  `snmp_resolution`
  and `snmp_media_resolution` for the two resolution tables of IP-MIB;
  `fuzz` enables it, so a build of the workspace compiles it, and a build of `app` alone leaves it
  out. Its cargo feature `simulator` gives other crates SNMPv2c agents on the
  standard library alone, which the end-to-end tests of `app` query, with the objects of a device
  and of the forwarding table of a bridge by BRIDGE-MIB (`Bridge`, with an entry of the bridge's
  own MAC address as `self` by `objects_owning`) or by Q-BRIDGE-MIB with its
  VLAN map (`VlanBridge`), of the VLANs of Q-BRIDGE-MIB (`Vlans`), of their port lists and the
  PVIDs of the bridge ports (`Members`), of the aggregate port table of IEEE8023-LAG-MIB and the
  stack table of IF-MIB with the aggregates' interfaces (`Aggregates`), of the group `dot1dStp`,
  its version, and its port table (`SpanningTree`), and of the two resolution
  tables of IP-MIB (`Resolver`), its function `respond`, which answers a message as such an
  agent does, and `STEPS`, the steps a failure of the reader names, which `simulator record`
  takes to refuse a failure of a step it does not know.
- **`simulator`** — the binary of the load test of Q-5 and of the recordings of real devices, of
  the role other. The last run of the load test over 50,000 simulated devices, ten endpoints
  each, took 1641 s, 27 minutes, at 56a4fd92 (2027-01-01), with the bridge tables of G-11 read
  and the reader built on async-snmp 0.20.2, so Q-5 holds on SQLite and no PostgreSQL adapter
  follows.
  `simulator serve` answers SNMPv2c for a network of generated devices on consecutive loopback
  addresses and one UDP port they all use, each on a UDP socket of its own that tokio waits on,
  through `respond` of `adapter-snmp`, so it needs a limit of open files above the devices; a
  seed fixes the data, so two runs see the same. Each device has the system group, four
  interfaces, and four LLDP neighbours, a ring and a chord, each link reported from both ends.
  `--endpoints <k>`, 0 where not given, gives each device `k` access ports from `ge5` on, each
  with one endpoint whose MAC and IPv4 address come from the seed and the device's place; above 0,
  each device serves a forwarding table of BRIDGE-MIB, its own MAC address as `self`, each LLDP
  neighbour's learned at the port that faces it (a neighbour reported at two ports, as in a ring
  of two, at the first alone), and its endpoints at their access ports, and a resolution table of
  IP-MIB of its endpoints' addresses. So each table holds at most four devices and the device's
  endpoints, and the tables grow linearly with the devices. At 0 it serves no table. A run over it
  derives the endpoints, their derived links, and their resolved addresses, which
  `a_run_over_the_network_derives_its_endpoints` in `crates/app/tests/run.rs` holds.
  `scripts/load-test.sh` passes `--endpoints` where `LOAD_TEST_ENDPOINTS` is set.
  `simulator census` counts the observations a database stores, by kind, through
  `SqliteRepository::census`.
  `scripts/load-test.sh` runs both against `scout serve`, on a human's instruction. A known
  limit: its self-test runs it on stubs of both binaries and of curl, so a change to a flag, a
  setting it writes, or a line it reads of `scout` or `simulator` shows only on a real run.
  `simulator record` writes the recording of a real device from a database of `scout serve`,
  through `SqliteRepository::every_observation`, anonymized by its module `recording`, which
  makes up every value that could name the device or its network and refuses what still looks
  like real data. Of a `topology.forwarding/1` and a `net.resolution/1` entry it makes up the
  MAC address and the IP address, the same as those of the interfaces and the addresses, a MAC
  address that names no device as one that names none either, and keeps the port, the interface
  index, the VLAN, the status, and the type. Of the kinds of a bridge it makes up a VLAN's
  name, and the MAC address of a designated root and of a partner system as every MAC address of
  the recording, and keeps every number, status, state, and version. It makes up each value
  within the class its readers ask: a router group's virtual MAC address as a VRRP one, another
  MAC address that names no device as a group one, a link-local address as a link-local one, and
  a loopback address as a loopback one. A recording read back derives the devices, the
  identifiers, and the links of every state of the stored observations, which the tests of
  `crates/app/tests/recording.rs` hold.
  The recordings of the Zyxel GS1915-26HPv2, by SNMPv2c and by SNMPv3, are
  `crates/simulator/recorded/zyxel-gs1915-26hpv2.v2c.hex` and
  `crates/simulator/recorded/zyxel-gs1915-26hpv2.v3.hex`. Each holds the switch's system, its
  interfaces and addresses, its LLDP report of one neighbour that is not queried, its forwarding
  table by Q-BRIDGE-MIB (learned entries in one VLAN), and its resolution table (entries of the
  types `dynamic` and `other`). `recorded_zyxel_forwarding_table_gives_its_endpoints`, in
  `crates/mod-inventory/tests/endpoints.rs` and in `crates/mod-topology/tests/forwarding.rs`,
  pins the endpoints, the resolved addresses, and the links in the state derived they give.
  The recordings of G-11 of the same switch, by SNMPv2c and by SNMPv3, stand beside them as
  `crates/simulator/recorded/zyxel-gs1915-26hpv2.g11.v2c.hex` and
  `crates/simulator/recorded/zyxel-gs1915-26hpv2.g11.v3.hex`. Each holds in addition its two
  VLANs, its 26 bridge ports with one trunk, its spanning tree by BRIDGE-MIB without a version,
  and an empty aggregate list, as the switch holds no aggregate.
  `crates/mod-inventory/tests/recorded.rs` pins what the inventory derives of them, and
  `crates/simulator/tests/recording_g11.rs` that each is what `simulator record` writes.
- **`fuzz`** — the cargo-fuzz targets of the parsers of device data, one per path of the seam of
  `adapter-snmp`, built and linted on stable with the workspace and run weekly on a pinned nightly
  by `.github/workflows/fuzz.yml`
  ([OPS-rust-toolchain-gated-by-nuc](adr/OPS-rust-toolchain-gated-by-nuc.md)). It alone may
  depend on libfuzzer-sys. Their seeds, and each input a run failed on, live under
  `crates/adapter-snmp/tests/fuzz/<target>/`, where a regular test replays them.
  The BER decoding of an SNMP answer, by the async-snmp release, is not fuzzed here; the
  maintainer left it to IMEdge on 2026-12-24, when IMEdge held the copy. IMEdge held no such
  target at its commit 212aaa4 of 2026-12-24, so Q-8 is not measured for that parser until
  IMEdge has one. Clause 10 of
  [OPS-rust-toolchain-gated-by-nuc](adr/OPS-rust-toolchain-gated-by-nuc.md) asks for one target
  per parser of device data, and the seventh item of the list "The choices this ADR carries over"
  in its *Context*, "What the targets reach", takes the decoder to IMEdge where async-snmp offers
  no decoding from bytes. That item still names IMEdge's copy and is stale since
  [API-proto-snmp-on-the-release](adr/API-proto-snmp-on-the-release.md). The design revision of
  2027-01-02 put the item and the measure of Q-8 to the maintainer (ticket 04 of
  `revision-2027-01-02`).
- **`adapter-secrets-file`** — the Sealer: XChaCha20-Poly1305 of RustCrypto under the key of a key
  file of the server, the one crate that names the cipher
  ([SEC-credentials-sealed-in-sqlite](adr/SEC-credentials-sealed-in-sqlite.md)). A sealed value
  is a nonce of 24 bytes from the random source of the operating system, then the ciphertext and
  its tag. The key file holds the 32 bytes of the key; it creates one of mode 0600 and refuses a
  path that exists, and it refuses to read one on which the group or others have a right. The key
  and every plaintext zero their memory on drop.
- **`adapter-rest`** — the REST API on axum, the one crate that names an HTTP or TLS library
  ([API-rest-on-axum-with-tokens](adr/API-rest-on-axum-with-tokens.md)). It serves over rustls
  with the provider ring, or without a certificate on a loopback address alone. Every request
  carries a bearer token of one role, read, operate, or administer; it finds the token by the hash
  of the secret it received. It lists devices, links, and scopes, and the latest locations and
  the moves by a scope, a device, and a page, each for read, operate, and administer, at
  `GET /api/v1/locations` and `GET /api/v1/moves`, by clause 9 of
  [ARC-moves-kept-by-the-topology](adr/ARC-moves-kept-by-the-topology.md). It defines scopes,
  writes a merge or a split by hand as one `inventory.correction/1` whose subject is the same
  for a merge and a split of the same two sides, writes a link set by hand as one
  `topology.correction/1` whose subject is the same for its two ends in either order, starts a
  run for operate and shows its status for read, and creates, revokes, and deletes tokens. It
  writes, replaces, and deletes credentials for administer, and lists them for operate
  and administer, each by its name, scope, kind, and user name, never a secret; it answers 422 to
  a credential of a scope not defined, and quotes no part of a malformed body. A secret is
  `scout_` and 256 random bits in base64url; only the response that creates
  it shows it, and the token command of `app` makes one through this crate too. It lists the
  tokens as well. It answers 409 where the store refuses to revoke or delete the last
  administrator token, and 422 to a correction that names a scope not defined. It speaks HTTP/1.1
  alone and closes a connection whose request head is not complete in 30 seconds. It calls each
  port through `spawn_blocking` and writes no log.
- **`adapter-memory`** — the repository, the token port, and the credential store in memory, for
  tests and the golden path. It stamps a latest location by the clock of the system, or by the
  `Clock` that `MemoryRepository::with_clock` takes. It has no prune, so it keeps no last answer
  and ends no subject.
- **`adapter-sqlite`** — the repository in one SQLite database file, through rusqlite with SQLite
  bundled. One connection behind a lock carries every read and write; it stamps each stored
  change with the time of its transaction and prunes changes older than the retention. Its prune
  deletes two results as well, by the same clock: each latest location whose stamp is older than
  that retention, and each move older than the move retention it takes beside it. These two
  deletions extend clauses 8, 12, and 15 of API-subject-data-ends-after-absence; it deletes no other
  result. It
  keeps each link, placeholder, port, and loop hint as a row of its own, each end of a
  link a column a filter finds it by. It keeps the scopes and the tokens, each token by the hash of
  its secret, never the secret. A filter of devices or observations names only the fields it
  sets, so it reads by an index of each; schema version 6 adds the index of a device's scope. It
  keeps the credentials sealed, from schema version 7, and the check value of the key, and the
  marks of the scopes not yet derived, from schema version 8. From schema version 9 it keeps the
  latest locations and the moves in tables of their own, each row with its device as a column a
  filter finds it by, a location's stamp and a move's time as columns too; it stamps a latest
  location from the clock it stamps changes with. From schema version 10 it keeps each subject's
  last answer, by the subject and the scope, set by each batch that shows the subject answered,
  also one that stores nothing, and each change's subject and whether it is a correction by hand
  as columns. Its prune first ends each subject whose last answer is older than the retention:
  it deletes the subject's changes, but its corrections by hand, and its last answer, and marks
  the scope ([API-subject-data-ends-after-absence](adr/API-subject-data-ends-after-absence.md)).
  It migrates a database of an earlier schema version as it opens it; the step to version 10
  decodes each stored envelope for its subject and stamps each subject with a change other than a
  correction by hand with the time of the step.
- **`app`** — wires the core, the domain modules, and the adapters; the only crate that names
  both a port's adapter and the core. `app::in_memory` gives a core in memory; `App` opens one on
  a SQLite file from a `Config` of the database, the key file, the retention, and the move
  retention. It reads the key
  file first and refuses to start on one the group or others may use, or on a key that does not
  open the database's check value, and says why; it derives each scope marked in the database
  before it serves, and fails to start where that fails. `App::open` is the one way it opens, with
  the `Parts` beside the `Config`: the collector, which it wires behind a `Gate` that the runs and
  the keyring share, and which the keyring closes while it writes a change; the clock of the
  database; what makes the core's repository of the database, so that a test hands the start
  a derivation that fails; the prune after each run; the log of a prune that failed, of the
  derivation after it that failed, and of how long the prune after a run and the derivation after
  it took, which a test watches or makes fail; and the timer the driver takes those two times by,
  which a test replaces with readings of its own. It passes the prune
  the retention and the move retention of the `Config`, 90 days each by default, so that the prune
  ends the subjects whose last answer is older than the first, deletes the latest locations left
  longer than the first
  and the moves older than the second, which extends clauses 8, 12, and 15 of
  API-subject-data-ends-after-absence. `scout serve` passes the collector of SNMP and keeps the rest
  as
  `Parts::new` makes it. `App::server` binds the REST API
  on it. Its binary `scout` has three commands: `serve --config <path>`, which serves the API
  from a file of `name = value` lines with the collector of SNMP, reads the retention from
  `retention_days` and the move retention from `move_retention_days`, each within 1 and the
  most days whose seconds fit in 64 bits, and refuses to start on another
  listen address than loopback without a certificate, and says why, before it opens anything;
  `token create <role> <name> --database <path>`, which prints the secret of a new token once, the
  way to the first administrator token, and `key create <path>`, which makes the key file.
- **The golden path** — a source submits a batch with a `discovery.reachable/1` observation
  through the observation intake, the core stores it through the repository, `mod-inventory`
  derives a device, and the inquiry lists it. It is `crates/app/tests/golden_path.rs`, the
  pattern a new slice copies: a test at the inbound port, wired by `app`. A new adapter of the
  repository runs `core_app::repository_contract!` in its tests, as
  `crates/adapter-sqlite/tests/repository.rs` does; a new store of tokens or of credentials runs
  `core_app::tokens_contract!` or `core_app::credentials_contract!` the same way, and
  `core_app::clock_contract!` with a clock it is given; a new domain
  module is tested through its
  entry point from generated observations, and from the recordings under
  `crates/simulator/recorded/` where a rule names a real device: its deriver, as `mod-inventory`
  and `mod-topology` are,
  or its function where it is not yet a deriver, as `mod-discovery` (`targets`, `failures`) is.
  The REST API is tested by HTTP requests against the application on a SQLite file, in
  `crates/app/tests/rest.rs`. A run end to end is tested the same way, over agents of the
  simulator of `adapter-snmp` in the test process, in `crates/app/tests/run.rs`; the binary in
  `crates/app/tests/serve.rs`; the steps of the core's `Runner` with a planner that records what
  it is asked, in `crates/app/tests/runner.rs`; when a run derives, with a deriver that counts its
  calls, in `crates/app/tests/derive_per_wave.rs`.

## How it runs

The few paths worth following end to end, such as a request, a job, or a build, and where state
lives between them. Only what a newcomer would otherwise reconstruct from code.

An observation travels from a source through `ObservationIntake::submit` into the core. The core
checks that each observation carries an identifier, a scope, a subject, and a kind with a
version, that its scope is a name, and that the scope is defined, and hands the repository the
batch alone. In one unit of work, the repository stores
only what changes the lists in force of the same subject and kind in the same scope, as
`to_store` of `core-app` decides for every adapter: a complete list, the observations of one
subject, kind, and run, it compares as a whole with the last complete list before it and
stores whole or not at all; an incomplete one adds only what no observation in force holds
([API-subject-data-ends-after-absence](adr/API-subject-data-ends-after-absence.md)). The domain
modules select
the lists in force by one function of `core-model`, by the order stored. With what it stored, the
repository marks each scope it stored in, and commits both or neither. A scope is derived where it
is marked: by the `Runner` once at the end of each wave of a run, by `submit` before it returns
for a batch from outside a run, and by `App` as it opens, for what a stopped server left marked.
In the unit of work of that derivation, the core reads the scope's observations and each module's
results committed there before, has each domain module derive from both, and the repository
replaces the results of one module for one scope and removes the mark, both or neither, so a
failed derivation leaves the results and the mark as they were. A query derives nothing; it
reads the results last committed
([API-subject-data-ends-after-absence](adr/API-subject-data-ends-after-absence.md)).
`Inquiry::devices` reads the derived devices from the
repository, also by an identifier or an alias; `Inquiry::links` reads the derived links, by a scope
and an end; `Inquiry::locations` and `Inquiry::moves` read the latest locations and the moves, by
a scope and a device.
A request to the REST API passes its bearer token first, before it is routed and before its body
is read: a layer over the whole router hashes the secret, finds the token through the token port,
and answers 401 for none or a revoked one. A layer of each role's routes answers 403 where the
role of the token does not allow the route, and a body over 64 KiB gets 413. The handler then
calls the port off the runtime's worker threads.
State lives in the repository alone: in SQLite, a database file
whose schema version stands in `PRAGMA user_version`. The results are state as well, since a
later derivation reads them back; they cannot be derived anew from the observations alone.
The credentials stand sealed in the same database, and the key that opens them in the key file
of the server alone, which must be backed up apart from it: a lost key file loses every
credential.
The repository's prune first ends each subject whose last answer is older than the retention. A
subject's last answer is the stamp of the last batch that showed it answer: an observation of
another kind than `collect.failure/1` and not a correction by hand, or a failure beside such an
observation whose subject holds every identifier of the failure's; a subject without one counts
from its oldest change, and one of corrections by hand alone has no end. The end deletes the
subject's changes, but its corrections by hand, and its last answer, and marks the scope. The
prune then deletes the changes older than the retention, keeping the lists in force of each
subject and kind in each scope: its last complete list whole and each incomplete observation
stored after it, or, of a key without a complete list, each of its observations. After them it
deletes each latest location left longer than the retention and each move older than the move
retention, by the same clock, and no other result. Once the prune committed, `app` derives each
marked scope, so the devices and links of a subject that ended go at once; a derivation that
fails there leaves its scope marked and is logged
([API-subject-data-ends-after-absence §34, §35](adr/API-subject-data-ends-after-absence.md)).
The server prunes at the end of each run: its driver prunes once in the run's thread, after the
run's status reads completed, through the repository's one connection, and then derives. One
function of `app` prunes, derives, and logs, for the driver and for `App::prune`, which only
tests call. Once the prune after a run committed and the derivation after it returned, the driver
logs one line with how long each took, by the timer of the parts; `scripts/load-test.sh` reads
that line for its report. `App::prune` logs no such line. A prune that fails is logged to the
standard error by the run and the store's error, derives nothing, and fails nothing of the run.
The derivation after a prune derives every marked scope in the order of their names, also after
one that fails: `derive_every_marked` of the core returns each failure by its scope, and `app` logs
one line for each, by the scope, the run where there is one, and the store's error. A scope that
failed stays marked; a wave of a run of it derives it, as do a batch that holds it and the next
prune. The next start derives every marked scope the same way, then does not start while one of them
failed, and names each that failed. The repository grows only through runs and corrections by hand,
so no timer prunes.

A run starts at `POST /api/v1/runs` with a scope and, where it gives them, start ranges. The
`Runner` of `core-app` begins it, and `app` drives it in a thread of its own, wave by wave: it asks
`mod-discovery` for the jobs not yet dispatched, works them in up to 32 threads, each through
`Runner::run_job`, which opens the credentials of the job's scope, dispatches the job through the
`Gate` to the collector, and hands what came back to the intake of the runs, which stores it and
derives nothing. Once every job of a wave has returned, `Runner::next` derives the inventory and
the topology of the run's scope where it is marked, then plans the next wave from the neighbours
each target reported. A derivation that fails stands in the run's status as a failure of the
server, and the run goes on
([API-subject-data-ends-after-absence §16–§18](adr/API-subject-data-ends-after-absence.md)).
The run completes when `Runner::next` yields no job, so only after the derivation of its last wave
has returned, and its driver then prunes. `GET /api/v1/runs/{id}` shows its targets done, open,
and failed, each failure as the target's or the server's, and the credentials that did not open.
A run's status lives in memory alone and is gone when the server stops; what it observed stays in
the repository.
