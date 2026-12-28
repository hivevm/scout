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
  09).
- **A name with a rule is a type that keeps it** — a value that a rule constrains, such as the name
  of a scope or of a token, is a type whose constructor checks the rule, and a port takes that
  type. A rule that each caller had to remember was missed twice in ticket 06 of `snmp-discovery`:
  for the name of a scope, then for the scope of a correction.
- **An invariant over several rows is decided in the store's transaction** — a rule such as "one
  administrator token stays" is checked inside the write that could break it, never read first and
  written after. A check before the write let two revocations at once both succeed in the review of
  ticket 06 of `snmp-discovery`, 22 of 40 rounds.
- **A sensor of the project's own is `scripts/report-<name>.sh`** — its self-test,
  `scripts/test-report-<name>.sh`, cites NUC-checks-run-by-nuc in its `Verifies:` line by hand,
  since the rule `traceability/sensor-tests` binds only a script `scripts/sensor-<name>.sh`. A
  further sensor takes the same name, so that review holds all of them one way and none falls
  under the rule by its name alone.
