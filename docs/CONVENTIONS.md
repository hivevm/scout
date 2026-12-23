# Conventions — Scout Discovery

> How this project writes code and tests **where no check decides it**: the judgement calls. What
> a module may know, what a test asserts and never does, the shape of an error, how a thing is
> named when the glossary has no word for it. What an entry holds, who adds it when, and where a
> convention belongs instead is [NUC-documents-are-fixed §6](adr/NUC-documents-are-fixed.md).

The why of an entry tells a convention from a habit. What the golden path already shows needs
none. Few entries that hold beat many that are skimmed; which go is
[`AGENTS.md` §5](../AGENTS.md#5-quality-bar--definition-of-done).

- **A rule changes everywhere it is stated** — a change to a rule, a step, a name, or a behaviour
  searches the tree for its old wording and for every citation of its anchor, and corrects them in
  the same change. The doc comments of the crates, `docs/ARCHITECTURE.md`, and the glossary state
  behaviour too. A link check sees the anchor, never a sentence that restates it. A doc comment or
  an overview that a fix left false was the most frequent finding of the reviews of the tickets of
  `snmp-discovery` up to 2026-12-23.
- **A self-test asserts what it builds** — it takes its fixtures from the tree it copies or writes
  them itself, never from the template's own ADRs, scripts, or numbers, so it holds in a derived
  project and after a normalization.
- **A check's cases are a table** — a new or changed case goes into the table before the code
  that meets it. A case expects a key, a rule identifier and a reason word that the message ends
  in, such as `[docs/adr-index:twice]`, and the data of the finding, never its wording, so that
  rewording a message breaks no port. That a check has a table and its self-test reads it is the
  rule `docs/check-tables` of `scripts/check-docs.sh`.
- **A test decides by what it sees, never by the clock** — a case of a self-test or a test of the
  crates asserts an output, a file, a value, or a process, since a case timed in seconds breaks on
  a loaded runner, as one of the runner's did (#78). A time bound only fails a run that hangs. A
  pace or a timeout in the crates is tested on a clock the test passes in, as the review of ticket
  08 of `snmp-discovery` asked of a bound in elapsed milliseconds.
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
- **A rule about a device holds for the device, not for one report of it** — a rule of a domain
  module that names a device, a run, or a list, such as an exclusion, one query per run, or a
  complete list, is decided over all that the device's reports say together. Its test splits those
  facts across several reports and feeds them in both orders. A rule held per report, per address,
  or per protocol came back across rounds of review in the tickets 03, 05, 15, and 04 of
  `snmp-discovery`.
- **A fallback stands only with the test that reaches it** — a default, an `unwrap_or`, a guard,
  or a match arm that a change adds is reached by a test of that change, or it is not written. An
  arm that nothing reaches decides nothing and hides the case it was meant for. Reviews of the
  tickets 03, 05, 15, and 04 of `snmp-discovery` deleted such arms after the fact.
