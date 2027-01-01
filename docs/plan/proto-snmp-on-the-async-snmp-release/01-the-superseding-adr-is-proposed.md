# Ticket: The ADR that builds the reader on the async-snmp release is proposed

<!-- Cut from docs/plan/proto-snmp-on-the-async-snmp-release/spec.md on 2027-01-01. The maintainer
     asked for the superseding ADR as a ticket of its own, with the human. The decisions cited by
     number are the maintainer's answers of 2027-01-01 to the planning round and to the plan's
     review, as the spec's header says. -->

## What to build

The proposed ADR `API-snmp-through-proto-snmp-on-the-release`, written by the skill
`propose-adr` in commits of ADRs only, superseding API-snmp-through-proto-snmp, whose clause 8
asks for it. Its *Decision* carries the clauses the spec lists under *Implementation decisions*,
the rules of the build:

- clause 1 of the old ADR, unchanged: only `adapter-snmp` names `proto-snmp` or async-snmp, and
  its public items name none of their types;
- `proto-snmp` by git from `https://github.com/mbrigl/imedge`, `rev` a full commit hash of
  IMEdge's `main` that holds the merge of pull request #77, `5f64ce79` (decision 1);
- no `[patch]` of async-snmp, and `Cargo.lock` holds exactly one async-snmp, from crates.io, at
  the version the dev-dependency names (decision 2);
- async-snmp only as a dev-dependency of `adapter-snmp`, with an exact requirement, equal to the
  one async-snmp that `Cargo.lock` holds, from crates.io; the clause names this rule, not a
  number, and the ADR names `=0.20.2` as the state of today (decisions 2 and 12);
- `allow-git` of `deny.toml` names IMEdge's repository alone, with a reason that no longer names
  the patch;
- `NOTICE` names `proto-snmp` with its repository, the pinned commit, and its license MIT;
  it carries IMEdge's copyright notice as the `LICENSE` of `proto-snmp` states it at that
  commit, and the MIT permission notice; it names no async-snmp (decision 6);
- a raise moves the `rev`, the exact requirement of async-snmp, and the commit in `NOTICE` in one
  commit, with no new ADR (decision 12);
- a build of `proto-snmp` on a changed or copied async-snmp, or a move away from `proto-snmp`,
  comes with a superseding ADR.

Its *Context* records what the planning session read, with these sources:

- async-snmp at the tag `v0.20.2`, commit `49026fb6cbdc3df7d66ae0c765aba67f98894b23`, read with
  `gh` on 2027-01-01:
  - `src/v3/engine.rs`: `DEFAULT_ENGINE_CACHE_TTL` of 300 s from `refreshed_at`;
    `check_and_update_timeliness_at` sets `refreshed_at` at the stage
    `TimelinessStage::AcceptedResponse` for a timely message, and restores an expired or
    evicted mapping; `store_target` sets it for a discovery stored, and evicts the entry with
    the oldest `refreshed_at` at the capacity; `get_at` removes an expired entry and refreshes
    nothing;
  - `src/client/v3.rs`: the client passes that stage for each accepted, correlated message at
    an authenticated level, a Response or a Report; `ensure_engine_discovered` returns at once
    for a client that holds its engine, and reads the cache only otherwise;
  - `src/compatibility.rs`: `DecodeConfig::DEFAULT` sets `scoped_pdu_nonstandard_padding`, and
    `DecodeConfig::STRICT` clears it;
  - `src/ber/decode.rs`: `read_integer_in_range` fails with `IntegerOutOfRange` under both
    configurations;
  - `src/client/mod.rs`: `get_bulk` checks its two parameters and returns the bindings received,
    with no check of their shape.
- IMEdge at the commit the ticket reads with `gh` as the head of `main`: `crates/proto-snmp/`
  (`Cargo.toml`, `LICENSE`, `README.md`, `NOTICE.md`, `src/lib.rs`, `tests/des_padding.rs`) and
  `docs/adr/OPS-async-snmp-from-its-release.md`.
- The planning round of 2027-01-01, `.scratch/snmp-questions.md` of the planning session, is not
  a source a reader can open. The ADR states each fact it needs with the source above it rests on.

Its *Context* or *Consequences* also names:

- the 240 seconds of the v3 pace and the bound of 50,000 engines, which stay below the library's
  300 seconds and 100,000 engines;
- async-snmp 0.20.2 as the version the exact requirement and the lock file hold today, and why
  the clause names the rule instead: a raise of `proto-snmp` that asks for a newer async-snmp
  moves the pin, the requirement, and `NOTICE` together, with no new ADR (decision 12);
- the order of acceptance: the ADR stays proposed through tickets 02 to 04 and is accepted in
  ticket 05, with the specification change of decision 7; from the merge of ticket 02 until
  then, `main` departs from clauses 3 and 4 of the accepted API-snmp-through-proto-snmp
  (decision 13);
- the stricter decoding, accepted: a value out of range gives an incomplete list with its reason
  (decision 4);
- the new transitive dependency `nix` under MIT;
- the clause of OPS-rust-toolchain-gated-by-nuc on IMEdge's copy (its clause 7), which turns
  stale and stays untouched (decision 8);
- that the padding test of IMEdge still does not run here, so the reader's own responder stays
  (decision 5).

The *Enforcement* names the checks ticket 02 writes: each rule of the build in
`crates/app/tests/architecture.rs` with a test that feeds it a violation, the padding test in
`crates/adapter-snmp/tests/`, and `cargo deny` for the git source.

The *Applies to* keeps every path of the old ADR that the new *Decision* still binds. The
`[patch.crates-io]` entry goes; the hand-off names it as the path dropped, with the reason.

## Acceptance criteria

- [ ] Given the branch, when `git diff --name-only <base>...HEAD` runs, then it lists only
      `docs/adr/API-snmp-through-proto-snmp-on-the-release.md` and `docs/adr/README.md`, and each
      commit changes nothing outside `docs/adr/`.
- [ ] Given the new ADR, when `nuc check` and `nuc sense plain-rules --require` run, then both
      pass, and the ADR's status reads proposed, with `Supersedes: API-snmp-through-proto-snmp`.
- [ ] Given the old ADR, when `git diff <base>...HEAD -- docs/adr/API-snmp-through-proto-snmp.md`
      runs, then it prints nothing: its status stays accepted until ticket 05.
- [ ] Given the grep of section 4 of `propose-adr` for `API-snmp-through-proto-snmp` in the new
      ADR, when it runs, then each hit names the old ADR as the one superseded or as history,
      never as a rule in force.
- [ ] Given the *Decision*, when the spec's list of clauses is held against it, then each clause
      of the list stands in it, and the hand-off maps each clause of the old ADR to the new clause
      that carries it or to its removal.
- [ ] Given the hand-off, when the maintainer reviews the proposal, then the hand-off asks for
      the confirmation of the order of decision 13 by name: acceptance in ticket 05, after
      tickets 03 and 04, with the specification change of decision 7. Ticket 02 starts only
      after that confirmation.
- [ ] Given the change, when `nuc gate` runs, then it passes.

`<base>` is the commit this ticket's branch was cut from.

## Read first

- Touches: `docs/adr/API-snmp-through-proto-snmp-on-the-release.md` (new), `docs/adr/README.md`.
- `docs/adr/API-snmp-through-proto-snmp.md`, whole, since the new ADR supersedes it.
- `.agents/skills/propose-adr/SKILL.md`, sections 3 and 4; `docs/adr/template.md`.
- The spec, *Implementation decisions*.
- The backlog entry this plan came from, which the plan's commit deleted, read by
  `git show e3dc54af:<path>` with the path
  `docs/backlog/proto-snmp-builds-on-async-snmp-0-20-and-scout-still-patches-0-18.md`.
- The golden path: the supersession by API-subject-data-ends-after-absence, commit 77d98271.

## Blocked by

- None (can start immediately)

## Mode

with the human. Only the maintainer reviews a proposed ADR before anything is implemented
against it
([NUC-decisions-are-proposed-then-accepted §3](../../adr/NUC-decisions-are-proposed-then-accepted.md)),
and DEV-agent-harness-of-three keeps every ADR with the maintainer. Stop: the session hands the
ADR off and waits for the maintainer's review; a finding of the maintainer returns as a revision,
a commit of ADRs only.
