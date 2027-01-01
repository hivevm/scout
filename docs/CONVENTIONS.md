# Conventions — Scout Discovery

> How this project writes code and tests **where no check decides it**: the judgement calls. What
> a module may know, what a test asserts and never does, the shape of an error, how a thing is
> named when the glossary has no word for it. What an entry holds, who adds it when, and where a
> convention belongs instead is [NUC-documents-are-fixed §6](adr/NUC-documents-are-fixed.md).

The why of an entry tells a convention from a habit. What the golden path already shows needs
none. Few entries that hold beat many that are skimmed; which go is
[`AGENTS.md` §5](../AGENTS.md#5-quality-bar--definition-of-done).

- **A rule changes everywhere it is stated** — a change to a rule, a step, a name, or a behaviour
  corrects in the same change every sentence that states it, in the docs and in the doc comments of
  the crates, found by its old wording, by the citations of its anchor, and by the names of the
  functions and the counts it changed. A link check sees the anchor, never a sentence that restates
  it, and a statement a fix left false was the reviews' most frequent finding; it still was in eight
  of the twelve tickets of `endpoints-from-mac-and-arp-tables`, often a doc comment or a count.
- **A test decides by what it sees, never by the clock** — a self-test or a test of the crates
  asserts an output, a file, a value, or a process, and a pace or a timeout in the crates is tested
  on a clock the test passes in. A case timed in seconds breaks on a loaded runner, as a case of
  the template's runner self-test did; a time bound only fails a run that hangs.
- **A test builds its payloads from the generated types** — it encodes a message of `core-model`,
  never writes the bytes by hand. Hand-written bytes stand only in the recorded files under
  `schema/` and where a test needs bytes no schema describes: a field the schema lacks, an unknown
  kind, or a payload that does not decode. Bytes by hand drift from the schema
  without a failing test, while the recorded files are the one place meant to pin the wire. The
  recordings of real devices under `crates/simulator/recorded/` are written by `simulator record`,
  never by hand, so that each holds only made-up values that could name the device, as the
  specification's *Provenance* constraint says.
- **A test's oracle is its own** — an agent, a fixture, or a simulator that a test queries writes
  the identifiers it serves, such as OIDs, as literals of its own, never through the constants of
  the code under test. The simulator of `adapter-snmp` built its objects from the adapter's
  `mib`, so a wrong OID passed end to end (review of ticket 10 of `snmp-discovery`, finding 13).
- **A rule about a device holds for the device, not for one report of it** — a domain module
  decides a rule that names a device, a run, or a list over all of the device's reports together,
  and its test splits the facts across reports, fed in both orders where the rule does not rank by
  the order stored. A rule held per report came back across rounds of review in four tickets of
  `snmp-discovery`. The same holds over time: a rule about what a device keeps, such as a MAC
  address it holds or its identifier, is tested again on the device's next run and next query.
  The tests of ticket 02 of `endpoints-from-mac-and-arp-tables` held it for one run only, which
  two rounds of review found.
- **A test tells apart what its rule tells apart** — the values a test passes for two parameters
  differ, and its fixture holds each class of input the rule treats apart, so that swapping or
  dropping one fails the test. A survivor of the mutants sensor called equivalent names the input
  that cannot tell it apart. Two retentions both of 90 days hid a swap (ticket 13 of
  `endpoints-from-mac-and-arp-tables`), a fixture of unicast MAC addresses alone hid a lost class
  (ticket 10), and two survivors called equivalent or unreachable were neither (tickets 07 and
  09). It still recurs: in ticket 01 of `subject-data-lifetime`, two subjects that ended at one
  prune would have hidden a step that writes the wrong subject, and no fixture stored a link set
  by hand, or a correction under the subject of an answer, so one round found the exemption
  missing for a link and the next found it untested for an answer. In
  `vlans-aggregates-and-spanning-tree` it was a must-fix in tickets 02, 04, and 06: a root port
  and its interface both 3 in a test of `app` and in the recorded bytes, and beside them in a
  contract and the simulator's test, then both 5 in the fixture of the anonymizer, and the one
  port list that crossed an octet removed, so a mutant survived. A check of the recorded bytes is
  filed (`revision-2027-01-01`, ticket 03).
- **A test's example of the unknown is one no plan names** — a test that shows what a rule
  refuses, such as a kind or a step the anonymizer does not know, takes an example no reader sends
  and no spec plans, such as the kind `inventory.rack/1` and the step `racks`. An example taken
  from the next feature breaks when that feature lands: three tests of `simulator record` used
  `inventory.vlan/1` and `vlans`, and ticket 06 of `vlans-aggregates-and-spanning-tree` stopped on
  them for the maintainer.
- **A test of one list asserts the failures of its own step** — a test of a cut or a timeout
  finds the `collect.failure/1` of each step its rule decides, by that step, and asserts it.
  It asserts nothing about the failures of other steps, neither that one is sent nor that
  none is. Only a test of the count of failures itself, such as one of clause 21 of
  API-bridge-and-resolution-entries, asserts every failure of the batch. Tests that asserted
  every failure broke on each list that read a table they cut: in the change before ticket 02
  and in tickets 02 and 03 of `vlans-aggregates-and-spanning-tree` the maintainer approved
  changing twelve of them, in four decisions.
- **A test of a recording pins what its rule decides, not what the file happens to hold** — a
  test that shows a rule on a recording of a real device finds the device or the entry it
  asserts by its identifier, and asserts a count or a position only where its rule decides
  it. What a recording holds as a whole, the count of its observations and the devices and
  links it derives, stands in the tests that pin the recording (`RECORDINGS` of
  `crates/simulator/tests/recording.rs` and
  `recorded_zyxel_forwarding_table_gives_its_endpoints`), which a new recording is expected
  to change. A new recording of the same device adds what the readers learned since: in
  ticket 11 of `endpoints-from-mac-and-arp-tables` the two `r1_` tests of the identity rules
  asked for exactly one derived device and failed on the 17 endpoints, though their rule had
  not changed, and went to the maintainer with the stop.
- **A name with a rule is a type that keeps it** — a value that a rule constrains, such as the name
  of a scope or of a token, is a type whose constructor checks the rule, and a port takes that
  type. A rule that each caller had to remember was missed twice in ticket 06 of `snmp-discovery`:
  for the name of a scope, then for the scope of a correction.
- **An invariant over several rows is decided in the store's transaction** — a rule such as "one
  administrator token stays" is checked inside the write that could break it, never read first and
  written after. A check before the write let two revocations at once both succeed in the review of
  ticket 06 of `snmp-discovery`, 22 of 40 rounds.
