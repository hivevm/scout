# Ticket: The port of the inquiry says how the link filter reads a placeholder

<!-- Filed on 2026-12-26 by the second design revision of that day, the revision of the spec
     neighbours-meet-their-device, without a spec. Survey candidate with evidence: review round 1
     of ticket 04 of that spec (PR 105), lesser finding 3, left as a doubt there so that the
     reviewed tree stayed. The convention "A rule changes everywhere it is stated" covers it. -->

## What to build

Since ticket 04 of neighbours-meet-their-device, the inquiry reads a placeholder at the end of a
link filter as the topology writes it: split once at its first `:`, a value of the kind address
in canonical form, and a placeholder without `:` as written. An operator who filters by
`address:::ffff:198.51.100.1` finds the links of `address:198.51.100.1`.

Only the implementation says so: the doc of `links` in the `impl Inquiry for Core` of
`crates/core-app/src/core.rs`, and the entry of `core-app` in `docs/ARCHITECTURE.md`. The port
does not. The doc of `Inquiry::links` in `crates/core-app/src/ports.rs` states what any
implementation of the inquiry must do, and it says nothing of the canonical form. The doc of the
field `end` of `LinkFilter` is not the place: `Repository::links` takes the same filter and
matches its end as written.

The session adds to the doc of `Inquiry::links` that a placeholder at the filter's end matches the
links of the placeholder that `placeholder_id` of `core-model` writes from it, so that a value of
the kind address matches in canonical form. It cites the test that decides it. No code and no
test changes.

## Acceptance criteria

- [ ] Given the tree after the change, when the doc of `Inquiry::links` in
  `crates/core-app/src/ports.rs` is read, then it says that a placeholder of the kind address at
  the filter's end matches in canonical form, and names `placeholder_id`. The docs of
  `LinkFilter` and of `Repository::links` read as before.
- [ ] Given that doc, when `git grep -n
  a_filter_of_links_by_a_placeholder_reads_its_address_in_canonical_form` runs over
  `crates/core-app/src/ports.rs`, then it finds the line that cites the test.
- [ ] Given the diff of the branch against its base, when `git diff --stat` runs, then it lists
  `crates/core-app/src/ports.rs` and the deletion of this file, and nothing else.
- [ ] Given the REST test `a_filter_of_links_by_a_placeholder_reads_its_address_in_canonical_form`
  of `crates/app/tests/rest.rs`, when `nuc gate` runs, then it passes unchanged, and `nuc check`
  and `nuc gate` pass.

## Read first

- Touches: `crates/core-app/src/ports.rs`.
- `links` of `impl Inquiry for Core` in `crates/core-app/src/core.rs`, and `placeholder_id` in
  `crates/core-model/src/topology.rs`. Read only; they do not change.
- `Repository::links` in `crates/core-app/src/ports.rs`, which takes the same `LinkFilter` and
  matches its end as written. Read only; it does not change.
- The ADRs that bind the path, by
  `nuc sense binding-adrs --sections --path crates/core-app/src/ports.rs`. The filter is
  ARC-topology-derives-after-the-inventory §4 and API-rest-on-axum-with-tokens §11.
- `docs/CONVENTIONS.md`: "A rule changes everywhere it is stated".

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- No behaviour changes, so a reading of the doc and a search decide criteria 1 to 3. The existing
  REST test and the checks decide criterion 4.
- The scope is the doc of one port in one file. A wrong result costs one revert.
- It touches nothing DEV-agent-harness-of-three keeps with the maintainer. It changes no ADR,
  proposed or accepted, its status, or `docs/SPECIFICATION.md` (DEV-agent-harness-of-three §1).
  The session changes no line outside the doc of `Inquiry::links`, so it touches no code that
  stores, encrypts, decrypts, assigns, or hands out credentials (DEV-agent-harness-of-three §11).
  It counts as one ticket under the cap of three (DEV-agent-harness-of-three §9). It shares no
  path with ticket 03 of this directory, so both may run at once.
- A wrong result shows in the review as a doc that differs from what `links` of `Core` does, or
  as a changed line in the doc of `LinkFilter` or of `Repository::links`. The revert undoes it. The
  existing REST test proves the behaviour the doc states.
- Stop: the session writes what it found here and hands off where the doc would state more than
  the REST test decides, where a line outside that doc would have to change, where an ADR,
  proposed or accepted, or the specification would have to change, or where the checks stay red
  after three attempts.
