# Ticket: Q-8 names the parsers the fuzz targets reach, and the toolchain ADR is reconsidered

<!-- Filed on 2027-01-02 by the design revision of proto-snmp-on-the-async-snmp-release, a drafted
     change of the specification (design-revision step 4), whose Mode is "with the human"
     (NUC-documents-are-fixed §2). Evidence: decision 8 of that spec sent the stale seventh item of
     the Context of OPS-rust-toolchain-gated-by-nuc to the next design revision, and the
     architecture overview says that Q-8 is not measured for the BER decoding of an SNMP answer.
     The backlog entry the-fuzzing-adr-fixes-a-crash-of-the-ber-decoding-in-imedge-s-copy.md holds
     the stale item; only the maintainer decides whether this ticket takes it up
     (NUC-large-work-is-planned §8). -->

## What to build

Q-8 says that every parser of data from a device rejects malformed input, measured by fuzz tests
of each parser. The tests decide less. The fuzz targets of `crates/fuzz` reach the decoding that
`adapter-snmp` owns, from the values of an answer to its observations. The BER decoding of the
answer by async-snmp has no target, here or in IMEdge, since the maintainer left it to IMEdge on
2026-12-24. The specification of this plan left fuzzing it out of scope, and so does
API-proto-snmp-on-the-release.

So the criterion no longer says what the tests decide, and the system departs from clause 10 of
OPS-rust-toolchain-gated-by-nuc ("one cargo-fuzz target per parser of device data") for the BER
decoder. That ADR rejected, under *Alternatives considered*, "Targets that reach only the decoding
`adapter-snmp` owns", because Q-8 names the BER decoder. That is now the state of the system.

The maintainer chooses one of two, and the session drafts it:

- **A. Q-8 names what the project fuzzes** (the recommendation). The drafted text of the
  specification, in place of the first two sentences of Q-8:

  > **Q-8** — Robustness against hostile input: every parser of data from a device or a passive
  > source that the project writes rejects malformed input without a crash, without a hang, and
  > within bounded memory. A library the project builds on decodes its protocol under the
  > robustness its maintainers give it, and a crash found there goes to them. Measured by fuzz
  > tests of each parser the project writes that run without a crash for a set time, in CI or in
  > a scheduled job.

  It moves the basis of OPS-rust-toolchain-gated-by-nuc: its *Context* on Q-8, the seventh item
  of "The choices this ADR carries over", and the rejected alternative above. The maintainer
  reconsiders it in the same review and supersedes it where the change invalidates it, through
  the skill `propose-adr` and its `supersede.md`. The specification change and the ADR land in
  one change, by the maintainer.
- **B. Q-8 stays, and the BER decoding gets a target.** A fuzz target feeds async-snmp's decoding
  of a message from bytes through the seam of `adapter-snmp`, where async-snmp offers one. That
  takes up what API-proto-snmp-on-the-release and the spec of this plan left out of scope, so it
  needs a superseding ADR, and its own plan.

Either way the stale seventh item goes with the supersession, and the backlog entry on it is
deleted in the commit that takes this ticket up, where the maintainer makes this ticket from it.

## Acceptance criteria

- [ ] Given the maintainer's choice, when the session drafts it, then the hand-off names it and
      every accepted ADR whose basis it moves, with the clause or the passage of each
      (NUC-documents-are-fixed §2), and says why each other ADR that cites Q-8 stays.
- [ ] Given choice A, when the change is staged, then `docs/SPECIFICATION.md` changes in Q-8
      alone, a superseding ADR of OPS-rust-toolchain-gated-by-nuc is proposed in the same change,
      and `nuc check` passes.
- [ ] Given choice B, when the session hands off, then the branch holds the drafted plan or the
      proposed ADR alone, and no code.
- [ ] Given either choice, when `docs/ARCHITECTURE.md` is read, then the entry of `fuzz` says
      what the change decided, and no longer names the stale item as open.
- [ ] Given the branch, when `nuc gate` runs, then it passes, and the maintainer lands the
      specification change.

## Read first

- Touches: `docs/SPECIFICATION.md` (drafted, landed by the maintainer), `docs/adr/`,
  `docs/ARCHITECTURE.md`, `docs/backlog/`.
- `docs/SPECIFICATION.md`, Q-8; OPS-rust-toolchain-gated-by-nuc in full; the
  *Out of scope* of API-proto-snmp-on-the-release; the ADRs that cite Q-8, by
  `git grep -n 'Q-8' docs/adr/`.
- NUC-documents-are-fixed §2; NUC-decisions-are-proposed-then-accepted §3 and §6; the skill
  `propose-adr` and its `supersede.md`.
- The backlog entry `the-fuzzing-adr-fixes-a-crash-of-the-ber-decoding-in-imedge-s-copy.md`.

## Blocked by

- None (can start immediately)

## Mode

with the human. The specification is the maintainer's, and only the maintainer lands its change
and decides which ADR it invalidates (NUC-documents-are-fixed §2). Stop: the session drafts
nothing before the maintainer has chosen A or B.
