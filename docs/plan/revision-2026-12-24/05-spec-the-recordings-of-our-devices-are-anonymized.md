# Ticket: Draft — the specification says that the recordings of our own devices are anonymized

<!-- Filed by the design revision of 2026-12-24. A drafted change of the specification, which is
     the maintainer's (NUC-documents-are-fixed §2). Evidence: the maintainer decided on 2026-12-24
     that the data of his devices goes into the public repository only anonymized (ticket 13 of
     snmp-discovery, *Where it stands*), and values of his device reached tracked files in #58 and
     #59 all the same. The rule stands in no document a session reads first; the module
     `recording` of `crates/simulator/` and one entry of `docs/CONVENTIONS.md` (recordings are
     written by `simulator record`) carry it in part. The maintainer decided on 2026-12-24 to land
     the item as drafted (question 5 (a) of the revision of 2026-12-24). -->

## What to build

The *Provenance* constraint of `docs/SPECIFICATION.md` reads:

> - **Provenance:**
>   - Device data and OIDs come from vendor documentation, from MIBs within their terms of use,
>     and from our own devices.
>   - Test data is recorded by us.
>   - Every rule and every data source names its origin.

It names our own devices as a source and says nothing of what of their data may be published. The
repository is public, and the *Threats* name the collected picture of the network an asset that
maps the paths of an attack. The change adds one item, as the maintainer decided:

> - **Provenance:**
>   - Device data and OIDs come from vendor documentation, from MIBs within their terms of use,
>     and from our own devices.
>   - Test data is recorded by us.
>   - Data of our own devices enters the repository only with every value made up that could name
>     a device, its network, or its site: addresses, MAC addresses and the engine IDs that hold
>     them, names, descriptions, locations, contacts, and serial numbers. The shape of an answer
>     may stay: its ports and indexes, the MIBs it lacks, and the form of each value. This holds
>     for every tracked file and every commit message, not only for the recordings.
>   - Every rule and every data source names its origin.

The maintainer chose this over a rule of `docs/CONVENTIONS.md` alone. Such a rule binds how code
and tests are written, so it does not reach a ticket, a commit message, or a hand-off, where #58
leaked.

No accepted ADR cites the *Provenance* constraint for what may be published:
API-snmp-through-proto-snmp cites it for the origin of a source. Landing the draft moves no
accepted ADR.

The session drafts the change on its branch and opens its pull request. Only a human lands a
change of `docs/SPECIFICATION.md` (NUC-documents-are-fixed §2), so the maintainer lands it by
merging that pull request.

## Acceptance criteria

- [ ] Given the change, when the maintainer merges its pull request, then the *Provenance*
      constraint holds the item as drafted above, and the header of
      `crates/simulator/src/recording.rs` and the entry of `docs/CONVENTIONS.md` on recordings
      cite it.
- [ ] Given the change, when `scripts/check-all.sh` runs, then it passes, and no line of the
      change holds a value of the maintainer's devices.

## Read first

- Touches: `docs/SPECIFICATION.md` (*Constraints*, *Provenance*),
  `crates/simulator/src/recording.rs` (its header), `docs/CONVENTIONS.md` (the entry "A test
  builds its payloads from the generated types")
- ADRs: API-snmp-through-proto-snmp, SEC-secret-scanning.

## Blocked by

- None (can start immediately)

## Mode

with the human: the specification is the maintainer's. The session drafts the change and opens
its pull request; the maintainer lands it by merging it.
