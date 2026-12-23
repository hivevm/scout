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
  the crates, found by its old wording and by the citations of its anchor. A link check sees the
  anchor, never a sentence that restates it, and a statement a fix left false was the reviews' most
  frequent finding.
- **A self-test asserts what it builds** — it takes its fixtures from the tree it copies or writes
  them itself, never from the template's own ADRs, scripts, or numbers, so it holds in a derived
  project and after a normalization.
- **A check's cases are a table** — a new or changed case goes into the table before the code
  that meets it. A case expects a key, a rule identifier and a reason word that the message ends
  in, such as `[docs/adr-index:twice]`, and the data of the finding, never its wording, so that
  rewording a message breaks no port. That a check has a table and its self-test reads it is the
  rule `docs/check-tables` of `scripts/check-docs.sh`.
- **A test decides by what it sees, never by the clock** — a self-test or a test of the crates
  asserts an output, a file, a value, or a process, and a pace or a timeout in the crates is tested
  on a clock the test passes in. A case timed in seconds breaks on a loaded runner, as one of the
  runner's did (#78); a time bound only fails a run that hangs.
- **A skill points at the runner's sensor line** — a skill reads a sensor from its line in
  `scripts/check-all.sh --verbose`, and names its script only to pass another option, to run it on
  instruction, to read its report apart from the runner's, as the plain-rules sensor is (#104), or
  to read it in a loop where a run of the runner costs many times the sensor's, as the dispatcher
  reads the frontier once per wave.
- **A test builds its payloads from the generated types** — it encodes a message of `core-model`,
  never writes the bytes by hand. Hand-written bytes stand only in the recorded files under
  `schema/` and where a test needs bytes no schema describes: a field the schema lacks, an unknown
  kind, or a payload that does not decode. Bytes by hand drift from the schema
  without a failing test, while the recorded files are the one place meant to pin the wire.
- **A test's oracle is its own** — an agent, a fixture, or a simulator that a test queries writes
  the identifiers it serves, such as OIDs, as literals of its own, never through the constants of
  the code under test. The simulator of `adapter-snmp` built its objects from the adapter's
  `mib`, so a wrong OID passed end to end (review of ticket 10 of `snmp-discovery`, finding 13).
- **A rule about a device holds for the device, not for one report of it** — a domain module
  decides a rule that names a device, a run, or a list over all of the device's reports together,
  and its test splits the facts across reports, fed in both orders where the rule does not rank by
  the order stored. A rule held per report came back across rounds of review in four tickets of
  `snmp-discovery`.
- **A fallback stands only with the test that reaches it** — a default, a guard, or a match arm a
  change adds is reached by a test of that change, or it is not written. An arm nothing reaches
  decides nothing and hides the case it was meant for.
- **A name with a rule is a type that keeps it** — a value that a rule constrains, such as the name
  of a scope or of a token, is a type whose constructor checks the rule, and a port takes that
  type. A rule that each caller had to remember was missed twice in ticket 06 of `snmp-discovery`:
  for the name of a scope, then for the scope of a correction.
- **An invariant over several rows is decided in the store's transaction** — a rule such as "one
  administrator token stays" is checked inside the write that could break it, never read first and
  written after. A check before the write let two revocations at once both succeed in the review of
  ticket 06 of `snmp-discovery`, 22 of 40 rounds.
