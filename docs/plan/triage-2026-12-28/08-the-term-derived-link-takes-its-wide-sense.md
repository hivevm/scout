# Ticket: The term "derived link" names a link of reports and one of forwarding entries

<!-- Filed on 2026-12-28 from the backlog entry
     the-term-derived-link-names-a-link-of-reports-and-one-of-forwarding-entries, by the
     maintainer's triage of that day (point 4, Q3 (a)), without a spec. The whole-branch review of
     endpoints-from-mac-and-arp-tables found it. The line numbers stand here as on c6b5a26. -->

## What to build

One term stands for two things. Since ticket 03 of endpoints-from-mac-and-arp-tables,
`docs/GLOSSARY.md` (*Link*, `:43-46`) says that a derived link rests on forwarding entries alone:
a link in the state derived (ARC-links-derived-from-forwarding-tables). Elsewhere the same term
means any link the topology derives, of reports or of forwarding entries: Q-3 of
`docs/SPECIFICATION.md` (`:145`), clauses 4 and 5 of ARC-hand-set-links-are-corrections,
`docs/ARCHITECTURE.md` (`:132`, `:259-260`, `:547`), the module comment of
`crates/mod-topology/src/lib.rs` on a link set by hand (`:27`) and the comment of `finish`
(`:637-640`, `:685`), and the comment of `links` in `crates/core-app/src/ports.rs` (`:193`).

The maintainer decided on 2026-12-28 (Q3 (a)) that the glossary gives the term its wide sense and
calls the narrow one "a link in the state derived". The session makes the glossary, the paragraphs
of the architecture, the comments and tests of `mod-topology`, and three narrow uses in the tests
of `app` follow:

- **The glossary.** *Link* says that a derived link is any link the topology derives, of reports
  or of forwarding entries, and that a link in the state derived rests on forwarding entries alone,
  its end at an endpoint naming no port. *Location* says that a link in the state derived places an
  endpoint (`:47`).
- **The architecture.** Each sentence of the paragraphs on forwarding entries and on locations of
  `mod-topology` that is false where "derived link" means any link the topology derives says "link
  in the state derived": "no derived link stands beside a link that reports give" (`:272`), and
  "each endpoint that a listed derived link places" (`:289`).
- **The comments of `mod-topology`.** The same holds in the module comment of
  `crates/mod-topology/src/lib.rs` (`:56`, `:59`) and in `crates/mod-topology/src/moves.rs`
  (`:3`, `:158`, `:207`).
- **The tests of `mod-topology`.** The comments of `crates/mod-topology/tests/forwarding.rs` and
  `crates/mod-topology/tests/moves.rs` that mean the narrow sense say it: the module comment
  (`forwarding.rs:3`), the comments at `forwarding.rs:305`, `:315`, and `:788`, and those at
  `moves.rs:508`, `:533`, `:559`, and `:571`. So do the names of the helper `derived_links`
  (`forwarding.rs:316`) and of each test that no ADR names, such as
  `a_port_gains_no_neighbour_where_reports_drop_the_derived_link` (`:685`). A renamed test keeps
  its body and its `// Verifies:` line.
- **The names an ADR names stay.** The *Enforcement* of the accepted
  ARC-links-derived-from-forwarding-tables names seven tests of `forwarding.rs` by a name that holds
  the term, among them `two_devices_linked_by_reports_get_no_derived_link` (`:616`). They keep
  their names, since no ADR changes here; ticket 11 may restate them in its superseding ADR. The
  two tests of `crates/mod-topology/tests/links.rs` on links set by hand (`:2171`, `:2187`) mean
  the wide sense and stay.
- **The narrow uses in the tests of `app`.** Three places outside the decision mean the narrow
  sense, and no ADR names them. The dispatcher took them in by the review of the filing:
  - the comment of `a_run_over_the_network_derives_its_endpoints` in `crates/app/tests/run.rs`
    (`:966-968`), "no derived link between two devices of the ring", which is false in the wide
    sense, since the links LLDP reports are derived links;
  - the test name `a_derived_link_is_listed_as_derived` (`crates/app/tests/rest.rs:1831`);
  - the test name `a_derived_link_stays_derived_after_a_later_batch`
    (`crates/app/tests/topology.rs:737`) and its two callers (`:775`, `:781`).

Unchanged stay: `docs/SPECIFICATION.md`; every ADR, ARC-hand-set-links-are-corrections and
ARC-links-derived-from-forwarding-tables among them, which keep their wording until an ADR
supersedes them or a normalization restates them; the wide uses named above; and each use outside
the named files and places. Of those, `crates/app/tests/recording.rs`,
`crates/core-model/src/topology.rs`, and `docs/ARCHITECTURE.md` (`:400`, `:418`) hold in the wide
sense. `docs/plan/endpoints-from-mac-and-arp-tables/spec.md` (`:60`, `:87`, `:178`) means the
narrow sense and stays, since it goes with its spec. No code changes, and no test changes beyond
its name and comments.

## Acceptance criteria

- [ ] Given the change, when `git grep -n 'link in the state derived' -- docs/GLOSSARY.md` runs,
  then it finds the entry *Link*, and *Link* gives "derived link" the wide sense.
- [ ] Given the change, when `git grep -n -i -E 'derived[ _]links?' -- docs/GLOSSARY.md
  docs/ARCHITECTURE.md crates/mod-topology` runs, then each line it prints holds in the wide
  sense or names a test an ADR names: the review reads each, and the wide uses named above are
  among them.
- [ ] Given the change, when `git grep -n -i -E 'derived[ _]links?' -- crates/mod-topology/tests`
  runs, then it prints the names of the tests that an ADR names, the two tests of `links.rs`, and
  nothing else.
- [ ] Given the change, when `git grep -n -i -E 'derived[ _]links?' -- crates/app/tests/run.rs
  crates/app/tests/rest.rs crates/app/tests/topology.rs` runs, then it prints neither "no derived
  link between two devices" nor the two test names named above; and
  `git grep -n 'link in the state derived' -- crates/app/tests/run.rs` prints a line of that
  comment.
- [ ] Given the change, when `git diff --stat <base>` runs, then it lists no file under
  `docs/adr/`, not `docs/SPECIFICATION.md`, and no file outside `docs/GLOSSARY.md`,
  `docs/ARCHITECTURE.md`, `crates/mod-topology/`, `crates/app/tests/run.rs`,
  `crates/app/tests/rest.rs`, `crates/app/tests/topology.rs`, and the deletion of this file.
- [ ] Given the change, when `git diff <base> -- crates/mod-topology crates/app/tests` runs, then
  it changes comments and the names of tests and helpers that no ADR names alone, and the count of
  tests stays.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass.

## Read first

- Touches: `docs/GLOSSARY.md` (*Link*, *Location*); `docs/ARCHITECTURE.md`, the paragraphs of
  `mod-topology` on forwarding entries and on locations (`:255-300`);
  `crates/mod-topology/src/lib.rs` (the module comment); `crates/mod-topology/src/moves.rs`;
  `crates/mod-topology/tests/forwarding.rs` (`:3`, `:305`, `:315-316`, `:788`, and the names of
  tests); `crates/mod-topology/tests/moves.rs`; `crates/app/tests/run.rs` (`:966-968`);
  `crates/app/tests/rest.rs` (`:1831`); `crates/app/tests/topology.rs` (`:737`, `:775`, `:781`).
- Read only: `docs/SPECIFICATION.md`, Q-3; ARC-hand-set-links-are-corrections, clauses 4 and 5;
  ARC-links-derived-from-forwarding-tables, its title and clause 1.
- The ADRs that bind the paths, by `nuc sense binding-adrs --sections` with a `--path` for each.
  The glossary is one of the fixed documents (NUC-documents-are-fixed §5).
- The glossary: *Link*, *Location*, *Uplink*.
- The golden path: none; the term's narrow sense came with ticket 03 of
  endpoints-from-mac-and-arp-tables, whose diff names the lines it added.
- The seam: `git grep` over the named files, and the tests of `mod-topology` and the three tests
  of `app`, which run unchanged but for their names.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- `git grep` decides criteria 1, 3, and 4, and its output read by the review criterion 2.
  `git diff` decides criteria 5 and 6, and the gate criterion 7.
- The scope is wording in the glossary, the architecture, `mod-topology`, and three tests of
  `app`. A wrong result costs one revert.
- It touches nothing DEV-agent-harness-of-three keeps with the maintainer: no ADR and no
  `docs/SPECIFICATION.md` (DEV-agent-harness-of-three §1), since the maintainer chose the option
  that leaves both, and no code that stores, encrypts, decrypts, assigns, or hands out credentials
  (DEV-agent-harness-of-three §11). It counts as one ticket under the cap of three
  (DEV-agent-harness-of-three §9).
- A wrong result shows as a narrow use left where the wide sense makes it false, a wide use
  renamed, a change to an ADR or the specification, or a change of code. The revert undoes it. The
  greps and the green suite prove it right.
- Stop: the session writes what it found here and hands off where a sentence can hold only by a
  change to `docs/SPECIFICATION.md` or an ADR; where a sentence outside the named files and places
  is false in the wide sense, since that is a finding for the backlog; or where the checks stay
  red after three attempts.
