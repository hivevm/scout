# Ticket: Q-8 names the parsers the project writes, and a new ADR supersedes the toolchain ADR

<!-- Filed on 2027-01-02 by the design revision of proto-snmp-on-the-async-snmp-release, a drafted
     change of the specification (design-revision step 4), whose Mode is "with the human"
     (NUC-documents-are-fixed §2). Evidence: API-proto-snmp-on-the-release, *Context*, "The fuzz
     targets", leaves OPS-rust-toolchain-gated-by-nuc untouched, as the maintainer decided on
     2027-01-01, and takes its stale seventh item to the next design revision; the architecture
     overview says that Q-8 is not measured for the BER decoding of an SNMP answer. On 2027-01-02
     the maintainer chose A and made this ticket of the backlog entry on that item,
     the-fuzzing-adr-fixes-a-crash-of-the-ber-decoding-in-imedge-s-copy.md, which is deleted
     (NUC-large-work-is-planned §8). -->

## What to build

Q-8 says that every parser of data from a device rejects malformed input, measured by fuzz tests
of each parser. The tests decide less. The fuzz targets of `crates/fuzz` reach the decoding that
`adapter-snmp` owns, from the values of an answer to its observations. The BER decoding of the
answer by async-snmp has no target, here or in IMEdge, since the maintainer left it to IMEdge on
2026-12-24. The specification of this plan left fuzzing it out of scope, and so does
API-proto-snmp-on-the-release.

So the criterion does not say what the tests decide. Clause 10 of OPS-rust-toolchain-gated-by-nuc
asks for "one cargo-fuzz target per parser of device data", and the BER decoder has none; item 7
of that ADR's *Context* leaves it to IMEdge where async-snmp offers no decoding from bytes. That
item, "What the targets reach", also says that a crash in that decoding "is fixed in IMEdge's
copy". Since ticket 02 of proto-snmp-on-the-async-snmp-release the reader builds on the
async-snmp 0.20.2 release from crates.io, and IMEdge holds no copy either, so the item names a
place that is gone. The ADR rejected, under *Alternatives considered*, "Targets that reach only
the decoding `adapter-snmp` owns", because Q-8 names the BER decoder. That is now the state of
the system.

The maintainer chose on 2027-01-02 that Q-8 names what the project fuzzes. The session drafts
this text of the specification, in place of the first two sentences of Q-8:

> **Q-8** — Robustness against hostile input: every parser of data from a device or a passive
> source that the project writes rejects malformed input without a crash, without a hang, and
> within bounded memory. A library the project builds on decodes its protocol under the
> robustness its maintainers give it, and a crash found there goes to them. Measured by fuzz
> tests of each parser the project writes that run without a crash for a set time, in CI or in
> a scheduled job.

The specification cites Q-8 a second time, under *Threats & Forbidden Actions*: the system shall
never "crash, hang, or exhaust memory on a malformed or hostile answer of a device or a passive
source (Q-8)". The draft leaves that passage as it reads: the duty stays, and Q-8 narrows its
measure alone. The maintainer decided on 2027-01-02 that it stays as it reads.

The change moves the basis of OPS-rust-toolchain-gated-by-nuc: its *Context* on Q-8, the seventh
item of "The choices this ADR carries over", and the rejected alternative above. A new ADR
supersedes it, through the skill `propose-adr` and its `supersede.md`, without the stale seventh
item. The specification change and the ADR land in one change, by the maintainer. The ADR is
proposed in that change. Its acceptance, which flips the old ADR and moves each citation of it
([`supersede.md`, *The acceptance*](../../../.agents/skills/propose-adr/supersede.md)), is a
change of its own by the maintainer, and is no part of this ticket.

The diff passes the limit of 400 lines. The superseding ADR restates the 338 lines of
OPS-rust-toolchain-gated-by-nuc, and the specification change lands with it in one change
(NUC-documents-are-fixed §2), so the ticket cannot be cut below.

## Acceptance criteria

- [ ] Given the drafted change, when the session hands off, then the hand-off names every accepted
      ADR whose basis it moves, with the clause or the passage of each
      (NUC-documents-are-fixed §2), and says why each other ADR that cites Q-8 stays.
- [ ] Given the change, when it is staged, then `docs/SPECIFICATION.md` changes in Q-8, and in the
      passage of *Threats & Forbidden Actions* that cites Q-8 only where the maintainer asked for
      it, a superseding ADR of OPS-rust-toolchain-gated-by-nuc is proposed in the same change, and
      `nuc check` passes.
- [ ] Given the superseding ADR, when it is read, then its *Context* no longer names IMEdge's copy
      of the BER decoding.
- [ ] Given the change, when `docs/ARCHITECTURE.md` is read, then the entry of `fuzz` says what
      the change decided, and no longer names the stale item as open.
- [ ] Given the branch, when `nuc gate` runs, then it passes, and the maintainer lands the
      specification change.

## Read first

- Touches: `docs/SPECIFICATION.md` (drafted, landed by the maintainer), `docs/adr/`,
  `docs/ARCHITECTURE.md`.
- `docs/SPECIFICATION.md`, Q-8 and *Threats & Forbidden Actions*; OPS-rust-toolchain-gated-by-nuc
  in full; API-proto-snmp-on-the-release, its *Context*, "The fuzz targets", and its
  *Out of scope*; the ADRs that cite Q-8, by `git grep -n 'Q-8' docs/adr/`.
- NUC-documents-are-fixed §2; NUC-decisions-are-proposed-then-accepted §3 and §6; the skill
  `propose-adr` and its `supersede.md`.

## Blocked by

- None (can start immediately)

## Mode

with the human. The specification is the maintainer's, and only the maintainer lands its change
and accepts the ADR that supersedes (NUC-documents-are-fixed §2). Stop: where the drafted change
moves the basis of an accepted ADR other than OPS-rust-toolchain-gated-by-nuc, the session hands
off with that ADR and its clause before it drafts more, since the maintainer decided on one
supersession.
