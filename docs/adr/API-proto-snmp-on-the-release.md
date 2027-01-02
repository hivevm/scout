# API-proto-snmp-on-the-release: The SNMP adapter alone uses proto-snmp of IMEdge, a git dependency pinned to a commit, built on the async-snmp release from crates.io with no patch

- **Status:** 🟢 accepted
- **Date:** 2027-01-01
- **Deciders:** Markus Brigl (maintainer)
- **Applies to:** `crates/adapter-snmp/`, the `[patch]` tables of `Cargo.toml`, the proto-snmp and async-snmp entries of `Cargo.lock`, `deny.toml`, `NOTICE`, the architecture test in `crates/app/tests/`, every crate that adds proto-snmp or async-snmp
- **Supersedes:** [API-snmp-through-proto-snmp](API-snmp-through-proto-snmp.md)

## Context

[API-snmp-through-proto-snmp](API-snmp-through-proto-snmp.md) built the SNMP adapter on `proto-snmp`
of IMEdge. That crate needed IMEdge's copy of async-snmp 0.18.1 with three changes, the first of
them the reading of a DES or 3DES answer padded with a whole block. Cargo honours a `[patch]` only
in the root manifest of the workspace that builds, so the root `Cargo.toml` named the copy as the
patch of async-snmp (its clause 3). The adapter's test agents named `=0.18.1` (its clause 4). Its
clause 8 asks for a superseding ADR for a build of `proto-snmp` without that copy. This ADR is that
one.

IMEdge has moved on. Its pull request #77 builds `proto-snmp` on the async-snmp 0.20.2 release
from crates.io and removes the copy from IMEdge's tree. It was merged on 2026-12-30, in the merge
commit `5f64ce7955f460b03948bf7b50f28ede864bf525`. The workspace still pins commit `163a4ed` of
IMEdge, with the copy as the patch. So no fix of IMEdge reaches the adapter by a raise of the pin
alone, and the workspace carries a patched library that nobody maintains any more.

This is upkeep of a dependency. It advances no goal `G-n` of the
[specification](../SPECIFICATION.md). It keeps what the adapter meets today:

- **Q-3** (trustworthy results): a DES or 3DES answer padded with a whole block is still read,
  and a value out of its range gives an incomplete list with its reason, never a wrong value.
- **Q-2** (non-intrusiveness): the rate per target still holds, with the engine discovery of
  SNMPv3 counted in it. `proto-snmp` still offers no set.
- **Q-5** (scale): a run over 50,000 devices still completes within four hours. A load test
  measures it again after the switch.
- **Q-6** (offline testability): the adapter's tests still run against SNMP agents of
  async-snmp in the test process.
- **Q-8**, lightly: the release bounds the values it decodes.

What IMEdge holds at the head of its `main`, commit `7c7c62a78bce723f27b6debb0495f6bc2384ea23`,
read with `gh` on 2027-01-01:

- `crates/proto-snmp/Cargo.toml`: MIT, `publish = false`. It depends on async-snmp `0.20.2`
  from crates.io with `crypto-rustcrypto` alone, on tokio, and, on Linux, on nix 0.31. It has no
  dev-dependency.
- `crates/proto-snmp/README.md`, *Using it from another workspace*: a consumer names the crate
  by a git dependency pinned to one commit, and needs no patch entry.
- `crates/proto-snmp/LICENSE`: MIT, `Copyright (c) 2026 Markus Brigl`. The placeholder holder of
  the old pin is gone.
- `crates/proto-snmp/NOTICE.md`: async-snmp 0.20.2 from crates.io under MIT or Apache-2.0, with
  no copy and no patch; tokio under MIT; nix under MIT, on Linux alone.
- `crates/proto-snmp/src/lib.rs`: `Client`, `Settings`, `Credential`, `Target`, and `Operation`
  as the adapter uses them. The engine cache is built with the capacity `Settings::clients`,
  whose default is 100,000. Between `163a4ed` and this commit, the public items the adapter names
  did not change. Only the module `testing` behind the feature of that name changed, and the
  adapter uses neither.
- `crates/proto-snmp/tests/des_padding.rs`: the test
  `des_and_3des_answers_with_a_whole_padding_block_are_read`, on the public interface of
  async-snmp 0.20.2.
- `docs/adr/OPS-async-snmp-released-unpatched.md` of IMEdge: `proto-snmp` depends on the release
  at 0.20.2 or later, no `[patch]` table holds async-snmp, and `proto-snmp` must decode SNMPv3
  answers with a configuration that accepts a whole padding block. It must not turn the strict
  configuration on. Its *Consequences* say that 0.18 truncated an INTEGER or an Unsigned32 out
  of its range. IMEdge's normalization of 2027-01-01 gave this ADR its name. Before it, the
  planning of this change read it as `OPS-async-snmp-from-its-release` at commit `dc432e28`.
  Between `dc432e28` and `7c7c62a7`, the files of `crates/proto-snmp/` changed in comments alone.

What async-snmp holds at its tag `v0.20.2`, commit `49026fb6cbdc3df7d66ae0c765aba67f98894b23`,
read with `gh` on 2027-01-01:

- `src/v3/engine.rs`: `DEFAULT_ENGINE_CACHE_TTL` is 300 seconds, counted from `refreshed_at`.
  - `check_and_update_timeliness_at` sets `refreshed_at` at the stage
    `TimelinessStage::AcceptedResponse` for a timely message. It restores a mapping that expired
    or was evicted.
  - `store_target` sets it for a discovery it stores. At the capacity it evicts the entry with
    the oldest `refreshed_at`.
  - `get_at` removes an expired entry and refreshes nothing.
- `src/client/v3.rs`: the client passes that stage for each accepted, correlated message at an
  authenticated level, a Response or a Report. `ensure_engine_discovered` returns at once for a
  client that holds its engine, and reads the cache only otherwise.
- `src/compatibility.rs`: `DecodeConfig::DEFAULT` sets `scoped_pdu_nonstandard_padding`, and
  `DecodeConfig::STRICT` clears it.
- `src/ber/decode.rs`: `read_integer_in_range` fails with `IntegerOutOfRange`, and
  `read_unsigned32_value` fails with `UnsignedIntegerOutOfRange`. Neither range check reads
  the configuration.
- `src/client/mod.rs`: `get_bulk` checks its two parameters and returns the bindings received,
  with no check of their number, order, or values.
- `Cargo.toml`: version 0.20.2, MIT or Apache-2.0.

What follows for this workspace:

- **The v3 pace.** The adapter counts an engine as known for 240 seconds from the last
  authenticated answer, and keeps at most 50,000 engines. The library keeps an engine 300 seconds
  from its last refresh, and each authenticated answer refreshes it, whichever client of the
  shared cache sent the request. A lookup refreshes nothing, as under 0.18.1. So the 240 seconds
  stay below the library's 300, and the 50,000 engines stay below its 100,000. The pace and its
  bounds stay as they are.
- **The padding.** `proto-snmp` sets no decode configuration of its own for the client. So the
  default applies, and it accepts the whole padding block after DES and 3DES.
- **The stricter decoding.** The release refuses an INTEGER or an Unsigned32 out of its range,
  which 0.18.1 cut to a wrong value. The adapter then records the list as incomplete, with its
  reason. The maintainer accepted this on 2027-01-01. The text of a failure's reason may also
  read differently, since it comes from the library's errors.
- **GetBulk.** The release checks a GetBulk answer for its decoding alone. The adapter's own
  checks of a column stay what decides an incomplete list.
- **The padding test.** `cargo test --workspace` does not run the tests of `proto-snmp`, and
  [OPS-rust-toolchain-gated-by-nuc §4](OPS-rust-toolchain-gated-by-nuc.md) fixes the commands of
  `scripts/check-build.sh`. So IMEdge's padding test still does not run here. The adapter's own
  responder stays, rewritten against async-snmp 0.20.2.
- **The test requirement.** The adapter's agents and its responder need async-snmp as a
  dev-dependency. Cargo unifies it with the async-snmp of `proto-snmp`. An exact requirement,
  equal to the one async-snmp of `Cargo.lock`, makes a second version in the lock file a failure
  and a silent move of the version impossible. Today that requirement reads `=0.20.2`, and
  `Cargo.lock` holds async-snmp 0.20.2. The clause names the rule and not the number, so that a
  raise of `proto-snmp` that asks for a newer async-snmp needs no new ADR.
- **nix.** nix enters as a new transitive dependency, under MIT (nix 0.31.4 names `MIT`). It
  serves the trap receiver of `proto-snmp`, which the adapter does not use.
  [OPS-rust-toolchain-gated-by-nuc §8](OPS-rust-toolchain-gated-by-nuc.md) holds `deny.toml` to
  licenses compatible with Apache-2.0, and MIT is on the list.
- **The fuzz targets.** The *Context* of
  [OPS-rust-toolchain-gated-by-nuc](OPS-rust-toolchain-gated-by-nuc.md) lists the choices that
  ADR carries over. The seventh, *What the targets reach*, says that a crash in the BER
  decoding of async-snmp is fixed in IMEdge's copy. With this ADR
  that copy is gone, and the item turns stale. This ADR leaves that ADR untouched, as the
  maintainer decided on 2027-01-01. A backlog entry takes the item to the next design revision.

The forces of the superseded ADR that still hold:

- [ARC-ports-and-adapters §2](ARC-ports-and-adapters.md) puts one technology into one adapter
  crate.
- [ARC-synchronous-core §2](ARC-synchronous-core.md) makes a port a trait of synchronous
  methods, and [ARC-synchronous-core §3](ARC-synchronous-core.md) makes tokio the only runtime.
  Both fit `Client::query`.
- [OPS-rust-toolchain-gated-by-nuc §9](OPS-rust-toolchain-gated-by-nuc.md) lets a git source
  join only by name.
- The specification's *Clean room* constraint lets code under MIT, such as IMEdge, be taken over
  with its copyright notice and license text. Its *Provenance* constraint asks every source to
  name its origin.

The order of the work. This ADR stays proposed while the switch of the build, the test against
the Zyxel GS1915-26HPv2, and the load test of Q-5 land, as tickets 02 to 04 of the plan
`proto-snmp-on-the-async-snmp-release`. Its acceptance is ticket 05 of that plan, together with
the change of the specification's assumption that the SNMP part depends on a locally changed
async-snmp. Only the maintainer lands that change. A finding of the device or the load test
revises this ADR before that acceptance. From the merge of the switch until then, `main` departs
from clauses 3 and 4 of API-snmp-through-proto-snmp, which ask for the patch and for `=0.18.1`.
The maintainer took that departure with the order on 2027-01-01.

## Decision

We will build the SNMP adapter alone on a pinned commit of `proto-snmp` of IMEdge, on the
async-snmp release from crates.io.

1. Only the crate `adapter-snmp` may depend on `proto-snmp` or on async-snmp, in any kind.
   - Another crate that needs an SNMP agent, such as an end-to-end test or a simulator, must reach
     it through `adapter-snmp`.
   - The public items of `adapter-snmp` must not name a type of `proto-snmp` or of async-snmp.
2. `adapter-snmp` must take `proto-snmp` as a git dependency on `https://github.com/mbrigl/imedge`
   with `rev` set to one full commit hash.
   - That commit must be on IMEdge's `main`.
   - That commit must contain the merge of IMEdge's pull request #77, commit
     `5f64ce7955f460b03948bf7b50f28ede864bf525`.
3. The workspace must build async-snmp from its release on crates.io.
   - No `[patch]` table of the root `Cargo.toml` may hold an entry of async-snmp, under its name or
     under another key with `package = "async-snmp"`.
   - The workspace must hold no copy of async-snmp.
   - `Cargo.lock` must hold exactly one package async-snmp.
   - That package must come from crates.io, at the version that the requirement of clause 4 names.
4. `adapter-snmp` may take async-snmp only as a dev-dependency, for the agents and the responder
   of its tests.
   - Its requirement must be exact: `=` and a full version.
   - That version must equal the version of the one async-snmp that `Cargo.lock` holds.
5. `deny.toml` must list `https://github.com/mbrigl/imedge` under `allow-git` of `[sources]`, with
   its reason beside it.
   - The reason must name `proto-snmp` and must not name a patch.
   - `deny.toml` must list no other git source for this ADR.
6. `NOTICE` must name the origin of `proto-snmp`.
   - It must name `proto-snmp` with its repository, the pinned commit, and its license MIT.
   - It must carry the copyright notice of IMEdge as the `LICENSE` of `proto-snmp` states it at
     the pinned commit, and the MIT permission notice.
   - It must not name async-snmp.
7. A raise of the pinned commit must land in one commit.
   - That commit must move the `rev` of clause 2 and the commit that `NOTICE` names.
   - Where the raise changes the async-snmp of `Cargo.lock`, that commit must move the requirement
     of clause 4 to it.
   - A raise needs no new ADR.
8. A build of `proto-snmp` on a changed or copied async-snmp, or a move away from `proto-snmp`,
   must come with a superseding ADR.

**Out of scope:**

- the adapter's queries, its rate, and its observations, which their ADRs and Q-2 decide;
- the scan of address ranges and the trap receiver of `proto-snmp`, which this ADR does not put
  to use;
- the pacing as a feature of `proto-snmp`, which IMEdge names as a candidate;
- the move of IMEdge's protocol crates to another repository, and where the crate lives later,
  which IMEdge decides;
- a lenient decoding of values out of range, by IMEdge or upstream;
- fuzzing the BER decoding of async-snmp here, and the stale item of
  OPS-rust-toolchain-gated-by-nuc on IMEdge's copy, which the next design revision takes up;
- telling a refused SNMPv3 credential apart from a timeout.

## Latitude

- How the adapter reads a table: by `Operation::Walk`, or by GetBulk steps of its own that keep
  what arrived before a timeout. No ADR, as long as the criteria of its ticket hold.
- How `adapter-snmp` offers the in-process agent to the end-to-end tests and the simulator, such
  as a feature or a module for tests. No ADR, as long as clause 1 holds.
- The `Settings` of the client and the state directory of the DES boots file. No ADR.
- When a raise of the pinned commit happens, within clause 7. No ADR.

## Alternatives considered

- **Keep the pin at `163a4ed` with IMEdge's copy as the patch** — the state that
  API-snmp-through-proto-snmp decided. No fix of IMEdge reaches the adapter by a raise of the pin
  alone, since the copy is gone from IMEdge's `main`. The workspace would carry a patched library
  that nobody maintains.
- **The clause names `=0.20.2`** — every raise of `proto-snmp` that asks for a newer async-snmp
  would need a superseding ADR, for a move that changes no decision. The maintainer chose the
  rule on 2027-01-01, with 0.20.2 as the state of today.
- **A caret requirement for the test agents, such as `0.20`** — Cargo would unify it with the
  async-snmp of `proto-snmp` today. But `cargo update` could move the version the agents and the
  responder are written against, with no change in any manifest.
- **No dev-dependency on async-snmp, and IMEdge's padding test in place of the adapter's own** —
  [OPS-rust-toolchain-gated-by-nuc §4](OPS-rust-toolchain-gated-by-nuc.md) fixes the commands of
  `scripts/check-build.sh`, so `cargo test -p proto-snmp` does not run. The adapter's tests also
  need the SNMP agents of async-snmp. The maintainer chose to keep the adapter's responder.
- **A pin to a named commit in the clause** — the pin moves with each raise. The clause names
  what the commit must contain, the merge of pull request #77, and the switch pins the head of
  IMEdge's `main` when it starts.
- **A lenient decoding of values out of range** — neither the release nor `proto-snmp` offers
  one. An incomplete list with its reason serves Q-3 better than a value the device did not send.
  The maintainer accepted the stricter decoding on 2027-01-01.
- **A git dependency by branch or tag** — `cargo update` would move it silently.
- **A vendored copy of `proto-snmp` under a path** — `deny.toml` would need no git source. It
  copies code whose origin and updates review alone would keep, and `Cargo.lock` would hold no
  commit for it.
- **async-snmp alone from crates.io, without IMEdge** — a second SNMP library beside IMEdge's,
  without its client of many targets, its key caches, or its DES boots epoch. The specification
  reuses IMEdge's crates.

## Sources / Prior art

- IMEdge pull request #77, "feat(snmp): proto-snmp builds on async-snmp 0.20.2 from crates.io,
  and the copy is gone", read with `gh` on 2027-01-01: merged on 2026-12-30, merge commit
  `5f64ce7955f460b03948bf7b50f28ede864bf525` — <https://github.com/mbrigl/imedge/pull/77>.
- IMEdge at the head of `main`, commit `7c7c62a78bce723f27b6debb0495f6bc2384ea23`, read with `gh`
  on 2027-01-01 — <https://github.com/mbrigl/imedge>:
  - `crates/proto-snmp/Cargo.toml`, `LICENSE`, `README.md`, `NOTICE.md`, `src/lib.rs`, and
    `tests/des_padding.rs`;
  - `docs/adr/OPS-async-snmp-released-unpatched.md`;
  - the comparisons with `163a4edef8f5f96c8afe34b0567e0be8b697bb89` and with `dc432e28` for the
    files of `crates/proto-snmp/`; `5f64ce79` lies on `main`, 58 commits behind its head.
- async-snmp at the tag `v0.20.2`, commit `49026fb6cbdc3df7d66ae0c765aba67f98894b23`, read with
  `gh` on 2027-01-01: `src/v3/engine.rs`, `src/client/v3.rs`, `src/compatibility.rs`,
  `src/ber/decode.rs`, `src/client/mod.rs`, and `Cargo.toml` —
  <https://github.com/lukeod/async-snmp/tree/v0.20.2>.
- nix at the tag `v0.31.4`, `Cargo.toml`, read with `gh` on 2027-01-01: license `MIT` —
  <https://github.com/nix-rust/nix>.
- RFC 3414, section 8.1.1.2 — <https://www.rfc-editor.org/rfc/rfc3414#section-8.1.1.2>.
- The Cargo Book, overriding dependencies with `[patch]` —
  <https://doc.rust-lang.org/cargo/reference/overriding-dependencies.html>.
- The Cargo Book, specifying dependencies from git repositories —
  <https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html>.
- cargo-deny, the sources check and `allow-git` —
  <https://github.com/EmbarkStudios/cargo-deny/blob/main/docs/src/checks/sources/README.md>.
- The ADR this one supersedes, for its trial workspace and its account of the padding defect —
  [API-snmp-through-proto-snmp](API-snmp-through-proto-snmp.md).
- Not done: a trial workspace on the new pin. The switch of the build is the first build on it.

## Consequences

- Positive: a fix of IMEdge reaches the adapter by a raise of the pin alone.
- Positive: the workspace carries no patched library, and `Cargo.lock` holds async-snmp from
  crates.io, where the advisories check of cargo-deny reads it.
- Positive: an answer with a value out of its range gives an incomplete list with its reason, not
  a wrong value, which serves Q-3.
- Positive: a raise of `proto-snmp` that asks for a newer async-snmp needs no new ADR.
- Negative / trade-offs: the text of a failure's reason may read differently after the switch.
  A reason written before it keeps its text.
- Negative / trade-offs: nix joins the lock file, under MIT, for a receiver the adapter does not
  use.
- Negative / trade-offs: the build still fetches from a second host besides crates.io.
- Negative / trade-offs: IMEdge's padding test still does not run here, so the adapter keeps a
  responder of its own, copied from IMEdge's test.
- Negative / trade-offs: the advisories check of cargo-deny likely checks no git crate. This ADR
  did not verify it with an advisory.
- Negative / trade-offs: `Client::query` blocks on a runtime of its own. The adapter must not call
  it from a thread of a tokio runtime. The app calls the blocking port through `spawn_blocking`
  ([ARC-synchronous-core §4](ARC-synchronous-core.md)).
- Negative / trade-offs: until this ADR's acceptance, `main` departs from clauses 3 and 4 of
  API-snmp-through-proto-snmp, as the order of the work says.
- Negative / trade-offs: a raise to a newer async-snmp needs no ADR, so no decision reads
  again the 300 seconds of its engine cache, on which the 240 seconds of the v3 pace rest.
  Review reads `DEFAULT_ENGINE_CACHE_TTL` at such a raise.
- Follow-ups: the stale item of OPS-rust-toolchain-gated-by-nuc on IMEdge's copy, for the next
  design revision.
- Follow-ups: the specification's assumption on the SNMP part, reworded by the maintainer with
  this ADR's acceptance.
- Follow-ups: whether an answer that fails to decode ends as a request error or as a timeout.
  Either ends as an incomplete list with a reason. The test of the stricter decoding pins which.

## Enforcement

- The architecture test in `crates/app/tests/architecture.rs` cites this ADR with
  `Verifies: API-proto-snmp-on-the-release`. Each rule has a check on the real
  manifests and a test that feeds the check a violation. It fails on these:
  - a crate other than `adapter-snmp` that depends on `proto-snmp` or async-snmp (clause 1);
  - a dependency of `adapter-snmp` on `proto-snmp` that is not a git source of
    `https://github.com/mbrigl/imedge` with a full commit hash as `rev` (clause 2);
  - an entry of async-snmp in a `[patch]` table of the root `Cargo.toml`, under its name or
    under `package = "async-snmp"` (clause 3);
  - a `Cargo.lock` with no async-snmp, with more than one, or with one from another source than
    crates.io (clause 3);
  - a normal or build dependency of `adapter-snmp` on async-snmp (clause 4);
  - a requirement of the dev-dependency that is not exact, or whose version differs from the one
    async-snmp of `Cargo.lock` (clauses 3 and 4).
- A test in `crates/adapter-snmp/tests/` cites this ADR. A responder of its own answers a DES and
  a 3DES query with a whole block of padding. The adapter reads both answers into observations.
  - The test shows that the strict decoding refuses the responder's answer, so it cannot pass on
    an answer that needs no leniency.
  - The test fails on an async-snmp that drops such an answer.
- `scripts/check-build.sh` runs `cargo deny`, which fails on a git source that `deny.toml` does
  not name (clause 5).

**Not mechanically decidable:** six properties, because no offline build sees them or they are
a matter of reading.

- That the pinned commit lies on IMEdge's `main` and contains the merge of pull request #77
  (clause 2). Review checks it with `gh` at each raise.
- That the public items of `adapter-snmp` name no type of `proto-snmp` or async-snmp (clause 1).
  Review reads them.
- That the reason beside the git source names `proto-snmp` and no patch (clause 5). Review reads
  it.
- That `NOTICE` names the origin and the copyright notice, and no async-snmp (clause 6). Review
  reads it.
- That a raise moves `NOTICE` and the requirement with the pin (clause 7). Review reads the
  commit.
- That a build on a changed or copied async-snmp comes with a superseding ADR (clause 8). The
  checks of clause 3 fail on a patch, and review reads the rest.
