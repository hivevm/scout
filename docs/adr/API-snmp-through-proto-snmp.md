# API-snmp-through-proto-snmp: The SNMP adapter alone uses proto-snmp of IMEdge, a git dependency pinned to a commit, with IMEdge's patched async-snmp named in the workspace's patch section

- **Status:** ⚪ superseded by API-proto-snmp-on-the-release
- **Date:** 2026-12-22
- **Deciders:** Markus Brigl (maintainer)
- **Applies to:** `crates/adapter-snmp/`, the `[patch.crates-io]` entry of `Cargo.toml`, the proto-snmp and async-snmp entries of `Cargo.lock`, `deny.toml`, `NOTICE`, the architecture test in `crates/app/tests/`, every crate that adds proto-snmp or async-snmp

## Context

The SNMP adapter needs a library for Get, GetNext, and GetBulk over SNMP v2c and v3. The Rust port
of IMEdge extracts its SNMP code into the protocol crate `proto-snmp`, in pull request #43 of
<https://github.com/mbrigl/imedge> (branch `feat/protocol-crates-extraction`). The maintainer
decided on 2026-12-22 that the adapter uses this crate from the start. There is no interim
library and no later switch. This ADR records that choice and how the build takes it.

What `proto-snmp` is, at the head of pull request #43:

- MIT, with `publish = false`. It depends on async-snmp 0.18.1 and tokio alone.
- A client of many targets: get, getNext, getBulk, and walk, for v1, v2c, and v3. It offers no
  set. `Client::query` blocks its caller and drives the requests on a tokio runtime of its own.
- A scan of address ranges with SNMPv2c gets (`Sweep`), and a receiver of traps and informs.
- Types of its own: `Credential`, `Secret`, `Target`, `Oid`, `Value`, and `Error`. A `Secret`
  shows itself to no formatter.
- It keeps the boots epoch of DES and 3DES in a file under a state directory its caller names.

The crate needs the copy of async-snmp 0.18.1 under `vendor/async-snmp` of IMEdge. That copy
differs from the release by three changes:

1. it accepts a whole block of DES and 3DES padding after the scoped PDU;
2. its notification receiver takes a socket the caller bound;
3. it binds client sockets without `SO_REUSEADDR`.

Cargo honours a `[patch]` only in the root manifest of the workspace that builds. So IMEdge's
proposed ADR `OPS-consumers-name-async-snmp-patch` asks each consumer to name the patch itself,
pinned to the same commit as the crate. Without the patch, `proto-snmp` does not build, since the
release lacks `NotificationReceiverBuilder::socket`.

The defect behind change 1. async-snmp 0.18.1 accepts at most seven octets after a decrypted
scoped PDU for DES and 3DES. An agent that always pads with `8 - len % 8` octets, as pysnmp does,
adds a whole block of eight when the scoped PDU is aligned already. RFC 3414, section 8.1.1.2,
pads "as necessary" and leaves the pad value open, and the BER length of the scoped PDU marks its
end. So such an answer is valid. The release drops it, and the request times out. async-snmp
0.20.0 accepts the whole block after DES by default but still refuses it after 3DES.

The forces:

- **Q-2** (non-intrusiveness): the adapter only reads. `proto-snmp` offers no set.
- **Q-3** (trustworthy results): a dropped answer turns into a false `collect.failure/1`.
- **Q-6** (offline testability): the spec tests the adapter against an SNMP agent in the test
  process. async-snmp offers one with its feature `agent`.
- [ARC-ports-and-adapters §2](ARC-ports-and-adapters.md) puts one technology into one adapter
  crate. Its *Out of scope* leaves open where the SNMP crate shared with IMEdge lives.
- [ARC-synchronous-core §2](ARC-synchronous-core.md) makes a port a trait of synchronous methods,
  and [ARC-synchronous-core §3](ARC-synchronous-core.md) makes tokio the only runtime. Both fit
  `Client::query`.
- [OPS-rust-toolchain §8](OPS-rust-toolchain.md) holds `deny.toml` to licenses compatible with
  Apache-2.0. MIT is on the list.
- [OPS-rust-toolchain §9](OPS-rust-toolchain.md) lets a git source join only by name.
- The specification's *Clean room* constraint lets code under MIT, such as IMEdge, be taken over
  with its copyright notice and license text. Its *Provenance* constraint asks every source to
  name its origin.

Two preconditions lie in IMEdge, outside this workspace:

- Pull request #43 is open. The pin waits for its merge, so that it names a commit of IMEdge's
  `main` and not of a branch that may be rewritten.
- IMEdge's `LICENSE` and the `LICENSE` of `proto-snmp` name "Maintainer" as the copyright holder, a
  placeholder. The maintainer corrects it to Markus Brigl in IMEdge.

## Decision

We will build the SNMP adapter alone on `proto-snmp` of IMEdge, pinned to one commit of IMEdge's
`main`, with IMEdge's copy of async-snmp as the patch.

1. Only the crate `adapter-snmp` may depend on `proto-snmp` or on async-snmp, in any kind.
   - Another crate that needs an SNMP agent, such as an end-to-end test or a simulator, must reach
     it through `adapter-snmp`.
   - The public items of `adapter-snmp` must not name a type of `proto-snmp` or of async-snmp.
2. `adapter-snmp` must take `proto-snmp` as a git dependency on `https://github.com/mbrigl/imedge`
   with `rev` set to one full commit hash.
   - That commit must be on IMEdge's `main` and must contain the merge of pull request #43.
   - Until that merge, no commit of this workspace may add the dependency.
3. The root `Cargo.toml` must replace async-snmp under `[patch.crates-io]` by the git source
   `https://github.com/mbrigl/imedge` with the same `rev` as clause 2.
4. `adapter-snmp` may take async-snmp only as a dev-dependency, with the requirement `=0.18.1`, for
   the agents and the responder of its tests.
5. `deny.toml` must list `https://github.com/mbrigl/imedge` under `allow-git` of `[sources]`, with
   its reason beside it. It must list no other git source for this ADR.
6. `NOTICE` must name the origin of both crates.
   - It must name `proto-snmp` with its repository, the pinned commit, and its license MIT.
   - It must carry the copyright notice of IMEdge as its `LICENSE` states it at the pinned commit,
     and the MIT permission notice.
   - It must name async-snmp 0.18.1 with its repository and its licenses, and name IMEdge's copy
     with its three changes.
7. A raise of the pinned commit must move the `rev` of the dependency, the `rev` of the patch
   entry, and the commit that `NOTICE` names in one commit.
8. A move away from `proto-snmp`, or a build of it without IMEdge's patched async-snmp, must come
   with a superseding ADR.

**Out of scope:**

- the adapter's queries, its rate, and its observations, which the ticket and Q-2 decide;
- the scan of address ranges and the trap receiver of `proto-snmp`, which this ADR does not put
  to use;
- the upstream report of the padding defect, and the move to a later async-snmp, which IMEdge
  decides;
- where the crate lives later, for instance on crates.io, which IMEdge decides.

## Latitude

- How the adapter reads a table: by `Operation::Walk`, or by GetBulk steps of its own that keep
  what arrived before a timeout. No ADR, as long as the ticket's criteria hold.
- How `adapter-snmp` offers the in-process agent to the end-to-end tests and the simulator, such
  as a feature or a module for tests. No ADR, as long as clause 1 holds.
- The `Settings` of the client and the state directory of the DES boots file. No ADR.

## Alternatives considered

- **async-snmp 0.18.1 from a vendored copy with IMEdge's padding change, until IMEdge's crate is on
  crates.io** — the proposal this ADR replaces, never merged. It means an adapter on async-snmp
  now and a second migration later. `proto-snmp` is not meant for crates.io (`publish = false`),
  so "later" had no date. The maintainer chose the crate from the start.
- **async-snmp 0.20.0 from crates.io, without IMEdge** — it fixes the defect for DES and not for
  3DES. It is a second SNMP library beside IMEdge's, without its client of many targets, its
  key caches, or its DES boots epoch.
- **async-snmp 0.18.1 from crates.io, unpatched** — answers that pad a whole block get lost, each
  a false `collect.failure/1`, against Q-3. `proto-snmp` would not build on it either.
- **Pin to the head of pull request #43 now** — the branch may be rebased or squashed at the
  merge, so the commit may leave IMEdge's history. The maintainer chose to wait for the merge.
- **A git dependency by branch or tag** — `cargo update` would move it silently, and IMEdge's
  ADR asks a consumer to pin one revision for the crate and the patch.
- **A vendored copy of `proto-snmp` under a path** — `deny.toml` would need no git source. It
  copies code whose origin and updates review alone would keep, and Cargo.lock would hold no
  commit for it.
- **An SNMP crate of crates.io other than async-snmp** — this ADR did not evaluate one. The
  specification reuses IMEdge's crates.

## Sources / Prior art

- IMEdge pull request #43, "feat: extract SNMP, ICMP, and TCP into protocol crates", read with
  `gh` on 2026-12-22 at head `11e9603d03886698a5c0418289a0dea24acbfa07`, open —
  <https://github.com/mbrigl/imedge/pull/43>. At that commit:
  - `crates/proto-snmp/Cargo.toml`: MIT, `publish = false`, async-snmp `0.18.1` with
    `crypto-rustcrypto`, tokio, no dev-dependency;
  - `crates/proto-snmp/README.md`, *Using it from another workspace*: the git dependency and the
    patch entry, pinned to one commit;
  - `crates/proto-snmp/NOTICE.md`: the three changes of IMEdge's copy, all three needed;
  - `crates/proto-snmp/src/lib.rs` and `src/words.rs`: `Client`, `Settings`, `Operation`,
    `Error`, and the own runtime behind `Client::query`;
  - `crates/proto-snmp/tests/des_padding.rs`: a stand-in agent that pads DES and 3DES with a whole
    block, built on the public interface of async-snmp;
  - `crates/proto-snmp/LICENSE` and `LICENSE`: MIT, copyright holder "Maintainer";
  - `docs/adr/OPS-consumers-name-async-snmp-patch.md`, proposed: each consumer names the patch,
    pinned to the crate's revision.
- async-snmp on crates.io, versions 0.18.1, 0.19.1, and 0.20.0, read through their packages on
  2026-12-22 — <https://crates.io/crates/async-snmp>. 0.18.1 and 0.19.1 limit DES and 3DES to seven
  octets of padding. 0.20.0 accepts eight after DES and none after 3DES
  (`accepts_nonstandard_padding`).
- RFC 3414, section 8.1.1.2 — <https://www.rfc-editor.org/rfc/rfc3414#section-8.1.1.2>.
- The Cargo Book, overriding dependencies with `[patch]` —
  <https://doc.rust-lang.org/cargo/reference/overriding-dependencies.html>.
- The Cargo Book, specifying dependencies from git repositories —
  <https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html>.
- cargo-deny, the sources check and `allow-git` —
  <https://github.com/EmbarkStudios/cargo-deny/blob/main/docs/src/checks/sources/README.md>.
- A trial workspace for this ADR, with this project's toolchain, pinned to the head of pull
  request #43:
  - `adapter-snmp` takes `proto-snmp` by git and `rev`, and async-snmp `=0.18.1` with `agent` as a
    dev-dependency. The root patches async-snmp to the same repository and `rev`.
  - `cargo build` passes. Cargo.lock holds one async-snmp, from the git source, for both.
  - `cargo deny --locked check licenses advisories bans sources` passes with `allow-git` naming
    the repository. Without that entry it fails with `source-not-allowed`.
  - `cargo test -p proto-snmp` passes, `des_and_3des_answers_with_a_whole_padding_block_are_read`
    among its tests.
  - Without the patch entry, `proto-snmp` does not compile: no method `socket` on
    `NotificationReceiverBuilder`.

## Consequences

- Positive: DES and 3DES answers with a whole block of padding reach the adapter, which serves
  Q-3.
- Positive: one SNMP library for this project and IMEdge. A fix in IMEdge reaches the adapter by
  a raise of the pin.
- Positive: Cargo.lock pins the commit of both git entries.
- Negative / trade-offs: ticket 08 cannot add the dependency before IMEdge merges pull request #43.
- Negative / trade-offs: the build fetches from a second host besides crates.io.
- Negative / trade-offs: the workspace carries IMEdge's copy of async-snmp with two changes it
  does not need, the socket of the receiver and the client sockets without `SO_REUSEADDR`.
- Negative / trade-offs: `cargo test --workspace` does not run the tests of `proto-snmp`, and
  [OPS-rust-toolchain §4](OPS-rust-toolchain.md) fixes the commands of `check-build.sh`. So the
  padding test of IMEdge does not run here. A responder in the adapter's own tests takes its
  place.
- Negative / trade-offs: the advisories check of cargo-deny reads the advisories of crates.io
  sources. It likely checks neither git crate itself. This ADR did not verify it with an
  advisory.
- Negative / trade-offs: `Client::query` blocks on a runtime of its own. The adapter must not call
  it from a thread of a tokio runtime. The app calls the blocking port through `spawn_blocking`
  ([ARC-synchronous-core §4](ARC-synchronous-core.md)).
- Negative / trade-offs: `Operation::Walk` returns an error, not the bindings read so far, when a
  table is cut off. An incomplete table needs reads of the adapter's own.
- Follow-ups: the merge of pull request #43 and the corrected copyright line in IMEdge, before the
  pin.
- Follow-ups: the plan's spec of snmp-discovery still names async-snmp as interim library and a
  later switch.
- Follow-ups: IMEdge's move to a later async-snmp, which would change clause 3 and `NOTICE`.

## Enforcement

- The architecture test in `crates/app/tests/architecture.rs` cites this ADR with
  `Verifies: API-snmp-through-proto-snmp`. It fails on these:
  - a crate other than `adapter-snmp` that depends on `proto-snmp` or async-snmp (clause 1);
  - a dependency of `adapter-snmp` on `proto-snmp` that is not a git source of
    `https://github.com/mbrigl/imedge` with a `rev` (clause 2);
  - a root `Cargo.toml` whose patch of async-snmp names another source or another `rev`
    (clause 3);
  - a normal or build dependency of `adapter-snmp` on async-snmp, or a requirement other than
    `=0.18.1` (clause 4).
- A test in `crates/adapter-snmp/tests/` cites this ADR. A responder of its own answers a DES and
  a 3DES query with a whole block of padding. The adapter reads both answers into observations.
  The test fails on an async-snmp without IMEdge's padding change.
- `scripts/check-build.sh` runs `cargo deny`, which fails on a git source that `deny.toml` does
  not name (clause 5).

**Not mechanically decidable:** four properties, because no offline build sees them.

- That the pinned commit lies on IMEdge's `main` after the merge of pull request #43 (clause 2).
  Review checks it with `gh` at each raise.
- That `NOTICE` names the origin and the copyright notice (clause 6). Review reads it.
- That the public items of `adapter-snmp` name no type of `proto-snmp` or async-snmp (clause 1).
  Review reads them.
- That a raise moves `NOTICE` with the pin (clause 7). Review reads the commit.
