# Ticket: The link filter reads a placeholder in canonical form

<!-- Cut from docs/plan/neighbours-meet-their-device/spec.md on 2026-12-26. Made from the backlog
     entry "The link filter by a placeholder compares as written", under docs/backlog/ by the slug
     of that title, which the commit that files this ticket deletes. The maintainer answered Q6
     (a) of step 2.1 on 2026-12-26. Step 2.1 found that the reason the spec mapped-addresses gave
     for leaving the filter out was one of its ticket's scope, not of a decision. Every value here
     is a documentation value. -->

## What to build

An operator who filters the links by a placeholder of the kind address finds the links of that
placeholder however the address is written: `address:::ffff:198.51.100.1` finds the links of the
placeholder `address:198.51.100.1`, and `address:2001:db8::10%eth0` those of
`address:2001:db8::10`.

- The function that writes a placeholder's text, `placeholder_id` of
  `crates/mod-topology/src/lib.rs`, moves to `crates/core-model/src/topology.rs` as a public
  function of the same name. `mod-topology` and its ends set by hand call it there.
- `links` of the `Inquiry` of `Core` in `crates/core-app/src/core.rs` writes the placeholder of the
  filter's end through that function before it asks the repository. A value of the kind address
  is written in canonical form. A value without `:`, and a value of another kind, stay as written.
- Neither store changes, since each placeholder end of the kind address that a store holds is
  already canonical. The REST adapter keeps the query as typed.
- The entry of `core-app` in `docs/ARCHITECTURE.md` says "the filter of the links reads a
  placeholder of the kind address in canonical form", on one line from "filter" to
  "placeholder".

## Acceptance criteria

- [ ] Given a scope whose one report names a neighbour known only by `198.51.100.1`, which the
      topology lists as the placeholder `address:198.51.100.1`, when `GET
      /api/v1/links?placeholder=address:::ffff:198.51.100.1` runs, then it lists the same links as
      `placeholder=address:198.51.100.1`, one. The test
      `a_filter_of_links_by_a_placeholder_reads_its_address_in_canonical_form` of
      `crates/app/tests/rest.rs` decides it, and fails before the change.
- [ ] Given a scope whose one report names a neighbour known only by `2001:db8::10`, when the
      filter is `placeholder=address:2001:db8::10%25eth0`, the zone `%eth0` encoded in the query,
      then it lists the same links as `placeholder=address:2001:db8::10`, one. The same test
      decides it.
- [ ] Given a scope whose one report names a neighbour by the chassis ID
      `::ffff:198.51.100.1` alone, which the topology lists as the placeholder
      `chassis-id:::ffff:198.51.100.1`, when the filter is
      `placeholder=chassis-id:::ffff:198.51.100.1`, then it lists one link, and
      `placeholder=chassis-id:198.51.100.1` lists none: a value of another kind stays as
      written. The same test decides it. This part passes before the change. Given a link set by
      hand to the placeholder end `patch-panel`, which holds no `:`, the filter
      `placeholder=patch-panel` lists it: a value without `:` stays as written. This part
      passes before the change too.
- [ ] Given the new test, when `git grep -n -B2
      a_filter_of_links_by_a_placeholder_reads_its_address_in_canonical_form
      crates/app/tests/rest.rs` runs, then the line `// Verifies: API-rest-on-axum-with-tokens`
      stands above it, as above
      `a_filter_of_links_by_an_end_without_a_scope_matches_in_every_scope`.
- [ ] Given the change, when `git grep -n "fn placeholder_id(" crates/` runs, then it finds
      one line, in `crates/core-model/src/topology.rs`.
- [ ] Given the change, when `git diff origin/main...HEAD -- crates/app/tests/
      crates/mod-topology/tests/ | grep -c '^-[^-]'` runs, then it counts 0: no existing test
      changes, among them `a_filter_of_links_by_an_end_without_a_scope_matches_in_every_scope` and
      those of the topology in `crates/app/tests/topology.rs`.
- [ ] Given the change, when `git grep -n "filter of the links reads a placeholder"
      docs/ARCHITECTURE.md` runs, then it finds one line, in the entry of `core-app`.
- [ ] Given the change, when `git diff --stat origin/main...HEAD -- docs/adr/ docs/SPECIFICATION.md
      crates/adapter-sqlite/ crates/adapter-memory/ crates/adapter-rest/src/
      crates/core-model/src/credential.rs` runs, then it shows nothing.
- [ ] Given the change, when `scripts/check-docs.sh` and `scripts/check-all.sh` run, then they
      pass.

## Read first

- Touches: `crates/core-model/src/topology.rs`, `crates/mod-topology/src/lib.rs` (`placeholder_id`
  and its callers), `crates/mod-topology/src/by_hand.rs` (its call of `placeholder_id`),
  `crates/core-app/src/core.rs` (`links` of the `Inquiry`), `crates/app/tests/rest.rs`,
  `docs/ARCHITECTURE.md` (the entry of `core-app`).
- `docs/adr/ARC-topology-derives-after-the-inventory.md`, clause 4;
  `docs/adr/ARC-hand-set-links-are-corrections.md`, clauses 4 and 7;
  `docs/adr/ARC-ports-and-adapters.md`, for why no adapter may depend on a `mod-*` crate.
- `LinkFilter` in `crates/core-app/src/ports.rs`; `canonical` in `crates/core-model/src/kinds.rs`.
- Glossary: placeholder, link, identifier.
- `docs/CONVENTIONS.md`: "A rule changes everywhere it is stated".
- The golden path: `a_filter_of_links_by_an_end_without_a_scope_matches_in_every_scope` of
  `crates/app/tests/rest.rs`, with its helper `switch`.
- The seam: the REST API through `crates/app/tests/rest.rs`.

## Blocked by

- docs/plan/neighbours-meet-their-device/03-a-report-finds-the-placeholder-it-stands-for.md

## Mode

unattended. The conditions of NUC-large-work-is-planned §10, DEV-agent-harness-of-three §1, and
DEV-agent-harness-of-three §11, each answered:

- A test decides criteria 1 to 3, a search criteria 4 to 8, and the checks criterion 9.
- The scope is one function moved into `core-model`, one call in the core, a REST test, and one
  sentence of docs. No schema, store, or adapter changes. A wrong result costs one revert. It
  waits for ticket 03, since both touch `crates/mod-topology/src/lib.rs` and
  `crates/core-model/src/topology.rs`, and the filter must find the id that ticket 03 gives a
  placeholder.
- It changes no ADR, proposed or accepted, and not the specification. So it keeps nothing from the
  maintainer that DEV-agent-harness-of-three §1 keeps with the maintainer. It stores, encrypts,
  decrypts, assigns, and hands out no credential (DEV-agent-harness-of-three §11), and
  `crates/adapter-sqlite/src/` stays unchanged. It counts as one ticket under the cap of three
  (DEV-agent-harness-of-three §9).
- A wrong result shows as a filter that finds another set of links than the list, or as a
  placeholder listed in another form, which the new test, the REST test of the filter, the tests
  of the topology in `app`, and the tests of the links catch. The revert of the merge undoes it.
  Criteria 1 and 2, seen to fail before the change, prove it right.
- Stop: the session writes what it found into this ticket and hands off in any of these cases:
  - a criterion needs a store, the REST adapter, an ADR, or the specification changed;
  - an existing test has to change an assertion;
  - a placeholder end of the kind address in a store turns out not to be canonical;
  - `scripts/check-all.sh` is still red after three attempts at one cause.
