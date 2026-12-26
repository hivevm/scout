# Ticket: A hand-set end at a mapped address joins its reports

<!-- Cut from docs/plan/mapped-addresses/spec.md on 2026-12-26. Made from the backlog entry
     "A hand-set end at a mapped address no device holds joins no derived link", under
     docs/backlog/ by the slug of that title, which the commit that files this ticket deletes. The
     maintainer answered Q3 (a), alone, on 2026-12-26. The entry said that the two links stand
     side by side. The verification of 2026-12-26 corrected that: where the correction sits at the
     reporter's port, the derived link is not listed (ARC-hand-set-links-are-corrections §5), and
     what breaks is the evidence and the placeholder list. -->

## What to build

A link set by hand whose end names a placeholder of the kind `address` that no device holds
counts that end in the address's canonical form. So a correction to `address:::ffff:192.0.2.10`
takes in the reports of a neighbour announcing `::ffff:192.0.2.10` or `192.0.2.10`, and names the
placeholder `address:192.0.2.10` that the placeholder list holds.

- `end` in `crates/mod-topology/src/by_hand.rs` keeps a placeholder end of the kind `address`
  that no device holds as `EndDevice::Placeholder` of the address in its canonical form, both as
  its key and as the end it lists.
- `device_of` stays as it is: it looks the address up as written, then in its canonical form.
- A placeholder end of another kind, and an address end already in canonical form, stay as named.
- Stored corrections are covered, since nothing is rewritten. The REST adapter keeps the end as
  typed at intake.
- `docs/ARCHITECTURE.md`, the entry of `mod-topology`, changes its sentence on such an end: "else
  stays as named" becomes "else stays as the placeholder of its canonical form".

That reads clause 4 of the accepted ARC-hand-set-links-are-corrections: "An end that no device
holds must stay as named."

### The question for the maintainer

The session puts this question to the maintainer before any code, and stops until the answer is
in this ticket:

- Does "as named" in ARC-hand-set-links-are-corrections §4 mean the identifier the end names,
  which clause 21 of the proposed API-devices-merge-by-identifier-strength reads in canonical
  form?
  - **Yes:** no ADR is needed. The change implements within clause 4 of
    ARC-hand-set-links-are-corrections and clause 21 of the proposed ADR
    (NUC-decisions-are-proposed-then-accepted §2). Ticket 07 of the revision of 2026-12-25 took
    the same reading for the device of such an end, without an ADR. The session then works the
    criteria below with the maintainer.
  - **No, it means the text as written:** an amending ADR is not possible, since nobody rewrites
    an accepted project ADR outside a normalization (NUC-decisions-are-proposed-then-accepted §6).
    A superseding ADR of ARC-hand-set-links-are-corrections is needed. The session proposes it
    through `propose-adr`, in commits of ADRs only, and hands it to the maintainer before anything
    is implemented against it (NUC-decisions-are-proposed-then-accepted §3). Only the maintainer
    changes the status of either ADR.
- The recommendation is yes, since an end that lists another spelling of the placeholder the list
  holds names a placeholder that is not listed.
- The session also names to the maintainer that the REST filter of links by an end compares as
  written. A filter by `address:::ffff:192.0.2.10` then finds no link whose end is listed as
  `address:192.0.2.10`. That stays out of this ticket (spec, *Out of scope*). The maintainer
  decides whether it goes to the backlog.

Out of scope: writing the end in canonical form at the REST intake (Q3 c), which extends
ARC-hand-set-links-are-corrections §7, and the REST filter of links by an end.

## Acceptance criteria

- [ ] Given a link set by hand from A `ge1` to the placeholder `address:::ffff:192.0.2.10` at
      its port `ge1`, no device that holds `192.0.2.10` in either form, and a report from A at
      `ge1` of a neighbour that announces `::ffff:192.0.2.10` and its port `ge1`, when the
      topology is derived, then one link is listed at A `ge1`, its state is `ByHand`, its end is
      the placeholder `address:192.0.2.10`, and its evidence holds the correction and the
      report. A test of
      `crates/mod-topology/tests/links.rs` decides it.
- [ ] Given the same, when the topology is derived, then the placeholder list holds
      `address:192.0.2.10` and no `address:::ffff:192.0.2.10`, and every placeholder end of a
      listed link names a listed placeholder. The same test decides it.
- [ ] Given a link set by hand from A `ge1` to the placeholder `chassis-id:::ffff:192.0.2.10`
      and no device that holds it, when the topology is derived, then its end stays
      `chassis-id:::ffff:192.0.2.10`. A test of `links.rs` decides it. It passes before the
      change and pins what must stay.
- [ ] Given the existing tests of `links.rs` whose names begin with
      `a_placeholder_end_at_an_ipv4_mapped_address_`, two of them, and
      `a_device_end_goes_to_the_device_that_holds_it_as_an_alias_and_one_no_device_holds_stays`,
      when the suite runs, then each passes unchanged. They pin that a device that holds the
      address, as written or in canonical form, takes the end first.
- [ ] Given the change, when `git diff --stat origin/main...HEAD --
      docs/adr/ARC-hand-set-links-are-corrections.md docs/SPECIFICATION.md crates/adapter-rest/
      crates/adapter-sqlite/` runs, then it shows nothing.
- [ ] Given the change, when `scripts/check-docs.sh` and `scripts/check-all.sh` run, then they
      pass.

## Read first

- Touches: `crates/mod-topology/src/by_hand.rs`, `crates/mod-topology/tests/links.rs`,
  `docs/ARCHITECTURE.md` (the entry of `mod-topology`).
- `docs/adr/ARC-hand-set-links-are-corrections.md`, clauses 4 and 5 of the *Decision*;
  `docs/adr/API-devices-merge-by-identifier-strength.md`, clause 21;
  `docs/adr/NUC-decisions-are-proposed-then-accepted.md`, clauses 2, 3, and 6.
- `same_ends` and the join of a link set by hand and a derived one in
  `crates/mod-topology/src/lib.rs`, which compare the keys and need no change.
- `docs/CONVENTIONS.md`: "A name with a rule is a type that keeps it" and "A rule changes
  everywhere it is stated".
- The golden path:
  `a_placeholder_end_at_an_ipv4_mapped_address_goes_to_the_device_at_the_ipv4_address` of
  `links.rs`.
- The seam: the topology's `Deriver` through `links.rs`.
- The new tests cite as the tests beside them, `// Verifies: ARC-hand-set-links-are-corrections
  G-8`, as `a_placeholder_end_goes_to_the_device_that_later_holds_its_identifier` does. Citing an
  ADR changes no ADR.

## Blocked by

- docs/plan/mapped-addresses/02-an-address-with-a-zone-counts-without-it.md

## Mode

with the human, because the change reads ARC-hand-set-links-are-corrections §4, an accepted ADR,
and only the maintainer decides that reading and every ADR (DEV-agent-harness-of-three §1). Of the
conditions of NUC-large-work-is-planned §10:

- A test decides each of criteria 1 to 4, a search criterion 5, and the checks criterion 6. That
  condition holds.
- The scope is one function of `mod-topology`, and a wrong result costs one revert. That condition
  holds.
- It touches what DEV-agent-harness-of-three §1 keeps with the maintainer: the reading of an
  accepted ADR, and possibly a superseding ADR. That condition fails, so the ticket is not
  unattended. It touches no code that stores, encrypts, decrypts, assigns, or hands out
  credentials (DEV-agent-harness-of-three §11). It counts as one ticket under the cap of three
  (DEV-agent-harness-of-three §9). It starts only once ticket 02 has closed, since both touch
  `crates/mod-topology/tests/links.rs`.
- A wrong result shows as a failing test of the links, or as an existing assertion that changes,
  which the review reads against this ticket. The revert undoes it. The tests of criteria 1 and 2
  prove it right, and they fail before the change.
- Stop: the session writes the question of *The question for the maintainer* into its hand-off
  and stops before any code, until the maintainer has answered in this ticket. On "no", it stops
  again after the commits of the proposed superseding ADR, until the maintainer has reviewed
  them. It stops as well where an existing assertion would change, where
  `docs/adr/ARC-hand-set-links-are-corrections.md` or its status would have to change, or where
  the checks stay red after three attempts. No session changes that ADR, proposed or accepted,
  unattended.
