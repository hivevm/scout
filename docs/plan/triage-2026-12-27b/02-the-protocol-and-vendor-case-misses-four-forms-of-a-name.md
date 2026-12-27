# Ticket: The protocol and vendor case misses two forms of a name

<!-- Filed on 2026-12-27 from the backlog entry
     the-protocol-and-vendor-case-misses-four-forms-of-a-name, by the maintainer's second triage
     of that day, without a spec. The review and hand-off of ticket 05 of triage-2026-12-27 left
     four gaps. By the maintainer's decision this ticket takes points 1 and 2 of the entry. Points
     3 and 4, the first literal of a line of VENDORS and protobuf's single-quoted strings, stay in
     the backlog entry, shortened to them. -->

## What to build

The case `the_core_names_no_protocol_or_vendor` of the architecture test cites Q-4 for "no
protocol or vendor name appears in the code of the core". Ticket 05 of triage-2026-12-27 taught
it to read glued names. Two forms of a name still pass it. None hides a use in the core today.
The session closes both:

- **A vendor name of several words written as one lower case word.** `names` matches a name of
  several words as a run of word parts, so `DLink`, `TPLink`, and `ExtremeNetworks` are found.
  `dlink`, `tplink`, `Dlink`, and `extremenetworks` are one word part each and are not found. A
  crate or module name such as `tplink` is a likely form. The case finds them, for example by
  matching the name's parts joined as one word part.
- **A short name with a version letter behind it.** `words` splits `cdpv2` into `cdpv` and `2`,
  `CDPv2` into `cd`, `pv`, and `2`, and `HPv2` into `h`, `pv`, and `2`, so none of the three is
  found. A short name with a digit directly behind it, such as `cdp2`, is found. The case finds
  the short name followed by `v` and a digit, in any case.

A plain substring match on the joined name is too wide: `ScopedLink`, a type of `core-app`,
holds `dlink`. The core itself does not change.

## Acceptance criteria

- [ ] Given the lines `mod tplink;`, `let dlink = 1;`, `struct Dlink;`, and
  `const extremenetworks: u8 = 0;` outside comments, when `name_violations` reads them, then it
  names TP-Link, D-Link, D-Link, and Extreme Networks on their lines.
- [ ] Given the lines `let v = cdpv2;`, `const V: &str = CDPv2;`, and `struct HPv2;` outside
  comments, when `name_violations` reads them, then it names cdp, cdp, and HP on their lines.
- [ ] Given the lines `pub struct ScopedLink;` and `fn links() -> Vec<ScopedLink>`, when
  `name_violations` reads them, then it names nothing.
- [ ] Given the cases of `name_violations` that ticket 05 of triage-2026-12-27 added, among them
  `LldpReport`, `snmpv3`, `SNMPv2c`, `lldp_port`, `D-Link`, `cdp2`, `TpLink`, and the word
  `savedpath` that names nothing, when the architecture test runs, then each passes unchanged.
- [ ] Given the tree, when `the_core_names_no_protocol_or_vendor` runs, then it passes.
- [ ] Given the change, when `git diff --stat <base>` runs, then it lists
  `crates/app/tests/architecture.rs` and the deletion of this file, and nothing else.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass.

## Read first

- Touches: `crates/app/tests/architecture.rs`: `words` (`:449`) and `names` (`:481`), and the
  unit cases on `name_violations` (`:493`).
- Read only: `ADAPTER_NAMES` (`:421`) in the same file, and `ScopedLink` in
  `crates/core-app/src/ports.rs`, the word the stricter match must not find.
- The ADRs that bind the path, by `nuc sense binding-adrs --sections --path
  crates/app/tests/architecture.rs`. ARC-ports-and-adapters names the architecture test, and
  API-snmp-through-proto-snmp names it with `crates/adapter-snmp/`.
- `docs/SPECIFICATION.md`, Q-4, read only: the sentence the case cites.
- The golden path: the cases of the glued forms and of the short and several-word names that
  ticket 05 of triage-2026-12-27 added to the same file, among them
  `a_short_or_several_word_name_in_the_code_of_the_core_is_found_by_its_word_parts`.
- The seam: the architecture test, its unit cases on `name_violations` and the case on the tree.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- The tests decide criteria 1 to 5: the new and kept cases of the architecture test on lines,
  and the case on the tree. `git diff --stat` decides criterion 6, and the gate criterion 7.
- The scope is one test file. A wrong result costs one revert.
- It touches nothing DEV-agent-harness-of-three keeps with the maintainer: no ADR and no
  `docs/SPECIFICATION.md` (DEV-agent-harness-of-three §1), and no code that stores, encrypts,
  decrypts, assigns, or hands out credentials (DEV-agent-harness-of-three §11). It counts as one
  ticket under the cap of three (DEV-agent-harness-of-three §9).
- A wrong result shows as a red architecture test, a form of the seven that is not found, a word
  such as `ScopedLink` that is, or a line outside the test file. The revert undoes it. The cases
  on the seven forms and on `ScopedLink` prove it right.
- Stop: the session writes what it found here and hands off where the stricter case finds a name
  in the code of the core or in `schema/`, a real use or a word that only holds the letters,
  since the core and the schemas do not change here; where either gap the backlog entry keeps, the
  first literal of a line of `VENDORS` or protobuf's single-quoted strings, would have to change
  with it; where a clause of an ADR would have to change; or where the checks stay red after
  three attempts.
