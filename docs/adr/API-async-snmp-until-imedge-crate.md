# API-async-snmp-until-imedge-crate: The SNMP adapter alone uses async-snmp 0.18.1 from a vendored copy with the DES and 3DES padding change of IMEdge, until the SNMP crate of IMEdge is on crates.io

- **Status:** 🟡 proposed
- **Date:** 2026-12-22
- **Deciders:** Markus Brigl (maintainer)
- **Applies to:** crates/adapter-snmp/, vendor/, the `[patch.crates-io]` and `exclude` entries of Cargo.toml, the async-snmp entry of Cargo.lock, deny.toml, NOTICE, the architecture test in crates/app/tests/, every crate that adds async-snmp

## Context

The feature spec of snmp-discovery decides the library in its section *SNMP*. The SNMP crate
being split out of the Rust port of IMEdge is the library of record. Until it is published, the
adapter uses async-snmp with the DES and 3DES padding change that IMEdge carries, taken over with
its origin, and no other code of IMEdge. The library stays inside the SNMP adapter, so the switch
touches the adapter alone. The maintainer confirmed on 2026-12-22 async-snmp 0.18 with that
change. This ADR records the choice, the copy, and how the build takes it.

The forces:

- **Q-2** (non-intrusiveness): the adapter only reads, with Get, GetNext, and GetBulk.
  async-snmp offers Set as well, so the adapter, not the library, keeps to reading.
- **Q-3** (trustworthy results): a dropped answer turns into a `collect.failure/1` for a target
  that answered. The defect below drops such answers.
- **Q-6** (offline testability): the spec tests the adapter against the SNMP agent of async-snmp
  in the test process. That agent comes with the feature `agent` of the crate.
- [ARC-ports-and-adapters §2](ARC-ports-and-adapters.md) puts one technology into one adapter
  crate. [ARC-ports-and-adapters §7](ARC-ports-and-adapters.md) keeps every crate outside the
  allowlist away from the core.
- [ARC-synchronous-core §3](ARC-synchronous-core.md) makes tokio the only runtime. async-snmp
  runs on tokio.
- [OPS-rust-toolchain §8](OPS-rust-toolchain.md) holds `deny.toml` to licenses compatible with
  Apache-2.0. [OPS-rust-toolchain §9](OPS-rust-toolchain.md) holds it to crates.io as the only
  source.
- The specification's *Clean room* constraint lets code under MIT, such as IMEdge, be taken over
  with its copyright notice and license text. Its *Provenance* constraint asks every source to
  name its origin.

The defect. async-snmp 0.18.1 accepts at most seven octets after a decrypted scoped PDU for DES
and 3DES. An agent that always pads with `8 - len % 8` octets adds a whole block of eight when the
scoped PDU is aligned already. RFC 3414, section 8.1.1.2, pads "as necessary" and leaves the pad
value open, and the scoped PDU's BER length marks its end. So such an answer is valid. async-snmp
drops it as trailing data, and the request times out. IMEdge found it with pysnmp and snmpsim, and
its draft of the upstream issue puts the loss at about one DES or 3DES answer in eight.

The change IMEdge carries, in its copy of async-snmp 0.18.1 under `vendor/async-snmp/`, raises
that limit from seven to eight octets. It updates the comment of the decoder and widens one unit
test, and it adds a unit test that covers every padding from one to eight octets. IMEdge's copy
carries two more changes: a socket the caller binds for the receiver of notifications, and client
sockets bound without `SO_REUSEADDR`. Each serves an ADR of IMEdge's own. The spec takes over the
padding change alone.

IMEdge is under MIT. Its `LICENSE` names "Maintainer" as the copyright holder, a placeholder.

What changed upstream since the maintainer's choice. async-snmp 0.20.0 was published on
crates.io on 2026-12-22. By default it accepts eight octets after an aligned DES scoped PDU. It
still refuses them after 3DES: `accepts_nonstandard_padding` returns `false` for `Des3`. 0.19.1
keeps the limit of 0.18.1. The upstream fix thus covers DES and not 3DES.

The SNMP crate of IMEdge does not exist yet. IMEdge's tree, at the commit read for this ADR, holds
an SNMP adapter on its own patched async-snmp 0.18.1 and no crate split out of it.

## Decision

We will build the SNMP adapter alone on a vendored async-snmp 0.18.1 with IMEdge's padding change,
until IMEdge's SNMP crate is on crates.io.

1. Only the crate `adapter-snmp` may depend on async-snmp, as a normal, dev, or build dependency.
   - Another crate that needs an SNMP agent, such as an end-to-end test or a simulator, must
     reach it through `adapter-snmp`.
   - The public items of `adapter-snmp` must not name a type of async-snmp.
2. `adapter-snmp` must require async-snmp as `=0.18.1`.
3. `Cargo.toml` must replace the release through `[patch.crates-io]` with the path
   `vendor/async-snmp`. Its `[workspace]` must exclude `vendor`.
4. The copy must be the package async-snmp 0.18.1 as crates.io publishes it, with its license
   files.
   - It may leave out files that no build of the workspace reads.
   - `vendor/NOTICE.md` must name each file left out.
5. The copy must differ from that package only by the padding change of IMEdge:
   - the limit of `decode_scoped_pdu` in `src/message/v3.rs` for DES and 3DES, raised from seven
     to eight octets;
   - the comments of that limit;
   - the unit tests of that limit.
6. The change must not bring any other code of IMEdge into the workspace.
7. Each changed place in the copy must carry a comment that names IMEdge as the origin and
   this project's reason.
8. The origin must stand in two files.
   - `NOTICE` must name async-snmp 0.18.1 with its repository and its licenses.
   - `NOTICE` must name the padding change with the repository and commit of IMEdge. It must
     carry the copyright notice of IMEdge as it stands.
   - `vendor/NOTICE.md` must say what the copy is, where it comes from, and what differs from the
     package. `vendor/` must carry the MIT license text of IMEdge beside it.
9. `deny.toml` must keep crates.io as the only source. The copy is a path, so it needs no entry
   under `[sources]`.
10. A change of the copy beyond clause 5, or a move to another version of async-snmp, must come
    with a superseding ADR.
11. Once the SNMP crate of IMEdge is published on crates.io, a superseding ADR must move the
    adapter to it. That change must remove the copy, the patch entry, and their entries in
    `NOTICE`.

**Out of scope:**

- the adapter's queries, its rate, and its observations, which the ticket and Q-2 decide;
- the upstream report of the defect, which the maintainer decides;
- the two other changes of IMEdge's copy;
- where the SNMP crate of IMEdge lives, which ARC-ports-and-adapters leaves open.

## Latitude

- How `adapter-snmp` offers the in-process agent to the end-to-end tests and the simulator, such
  as a feature or a module for tests. No ADR, as long as clause 1 holds.
- Which features of async-snmp the adapter enables beyond `agent` in its tests. No ADR.
- Whether the copy keeps its `CHANGELOG.md`, whose lines may exceed the width the documentation
  checks allow. Clause 4 permits leaving it out.

## Alternatives considered

- **async-snmp 0.20.0, published on 2026-12-22, without a copy** — it accepts a whole block after
  DES by default and so fixes the defect for DES. It still refuses it after 3DES. 3DES would keep
  the defect, or 0.20.0 would need a copy of its own. It came out on the day of this ADR, after
  the maintainer's choice, and it brings a migration from 0.18 whose effect on the adapter nobody
  has weighed yet. This is the strongest alternative, and the maintainer weighs it at acceptance.
- **async-snmp 0.18.1 from crates.io, unpatched** — answers of agents that pad a whole block get
  lost, about one DES or 3DES answer in eight against pysnmp. Each turns into a false
  `collect.failure/1`, against Q-3.
- **A git dependency on a fork of async-snmp** — `deny.toml` denies unknown git sources, so the
  fork needs an entry under [OPS-rust-toolchain §9](OPS-rust-toolchain.md). It also needs an
  account and a remote that somebody keeps.
- **IMEdge's copy as it stands, with all three changes** — the socket of the receiver of
  notifications serves traps, which this spec does not receive. The client sockets without
  `SO_REUSEADDR` serve an ADR of IMEdge that nobody has weighed for this collector. The spec takes
  over the padding change alone.
- **The padding change written anew, without IMEdge as origin** — the change is one limit and its
  tests. A second wording of it would differ in provenance alone. The maintainer chose to take it
  over with its origin.
- **Wait for the SNMP crate of IMEdge** — it does not exist yet, so the ticket would stop.
- **Accept any number of octets after the scoped PDU** — wider than the defect asks. The limit of
  one block keeps the rest of the library's check of trailing data.
- **Another SNMP crate of crates.io** — the spec decides on async-snmp until IMEdge's crate. This
  ADR did not evaluate other crates.

## Sources / Prior art

- async-snmp on crates.io, read through its API on 2026-12-22 —
  <https://crates.io/crates/async-snmp>. Versions 0.18.1 (2026-08-19), 0.19.1 (2026-12-01), and
  0.20.0 (2026-12-22). Each is under `MIT OR Apache-2.0` with `rust-version` 1.88. None is yanked.
- The packages async-snmp 0.18.1, 0.19.1, and 0.20.0 from crates.io, read for this ADR.
  - 0.18.1, from <https://github.com/lukeod/async-snmp> at commit
    `170eacabe83015f09f6e18e4e5cd26bdf2296d0b`, by its `.cargo_vcs_info.json`.
  - 0.18.1, `src/message/v3.rs`: the limit of seven octets for DES and 3DES. 0.19.1 keeps it.
  - 0.18.1, `src/v3/crypto/rustcrypto.rs`: its own encryption pads only to the next block
    boundary. So its agent never sends a whole block of padding.
  - 0.18.1, `Cargo.toml`: the features `agent`, `crypto-rustcrypto` (the default), and
    `crypto-fips`.
  - 0.20.0, `src/message/v3.rs`, `accepts_nonstandard_padding`, `src/compatibility.rs`, and its
    `CHANGELOG.md` under 0.20.0: eight octets after DES by default, none after 3DES.
- IMEdge, <https://github.com/mbrigl/imedge> at commit
  `ee33bbddfa221f29294db9a0659a82dbf344204d`, under MIT:
  - `vendor/NOTICE.md`, the three changes of its copy;
  - `vendor/async-snmp-upstream-issue.md`, the defect, its reproduction with pysnmp, and the
    patch;
  - its ADR `OPS-async-snmp-patched-locally`, the copy wired through `[patch.crates-io]`;
  - `LICENSE`, with the copyright holder "Maintainer";
  - a diff of its copy against the package 0.18.1, which differs in `src/message/v3.rs`,
    `src/notification/mod.rs`, `src/transport/udp.rs`, and `src/util.rs`.
- pysnmp, `pysnmp/proto/secmod/rfc3414/priv/des.py`, `encrypt_data`, as IMEdge's draft quotes
  it. This ADR did not read pysnmp itself.
- RFC 3414, section 8.1.1.2 — <https://www.rfc-editor.org/rfc/rfc3414#section-8.1.1.2>.
- The Cargo Book, overriding dependencies with `[patch]` —
  <https://doc.rust-lang.org/cargo/reference/overriding-dependencies.html>.
- cargo-deny, the sources check, which names local path dependencies as a source it allows —
  <https://github.com/EmbarkStudios/cargo-deny/blob/main/docs/src/checks/sources/README.md>.
- A trial workspace for this ADR, with this project's `deny.toml` and toolchain:
  - `adapter-snmp` requires async-snmp `=0.18.1` with `agent`, patched to a path under `vendor/`.
  - `cargo deny --locked check licenses advisories bans sources` passes with `deny.toml`
    unchanged. It warns only of duplicate versions of `windows-link`.
  - `Cargo.lock` lists async-snmp without a `source`.
  - Without `exclude = ["vendor"]`, cargo refuses to read the copy on its own: "current package
    believes it's in a workspace when it's not".

## Consequences

- Positive: DES and 3DES answers with a whole block of padding reach the adapter, which serves
  Q-3.
- Positive: one crate names the library. The move to IMEdge's crate changes the adapter, the
  vendor directory, and the manifests, and leaves the core and the other crates alone.
- Positive: `deny.toml` needs no exception.
- Negative / trade-offs: Cargo.lock no longer pins the checksum of async-snmp. Review holds the
  copy to the published package.
- Negative / trade-offs: the advisories check matches crates by their source. With no source in
  Cargo.lock, it likely skips async-snmp itself and checks only its dependencies. IMEdge's ADR
  states this. This ADR did not verify it with an advisory.
- Negative / trade-offs: the unit tests of the copy need its dev-dependencies. They do not run
  with the workspace's tests.
- Negative / trade-offs: the agent of async-snmp in the test process never pads a whole block.
  So the adapter's agent tests cannot show the defect without a responder of their own.
- Negative / trade-offs: the pin to 0.18.1 forgoes the fixes of 0.19 and 0.20.
- Follow-ups: whether to move to 0.20.0, and what that means for 3DES.
- Follow-ups: the copyright holder that `NOTICE` names for the change, while IMEdge's `LICENSE`
  names a placeholder.
- Follow-ups: whether the collector's client sockets need the change of IMEdge without
  `SO_REUSEADDR`.
- Follow-ups: the releases of async-snmp and its advisories, watched by hand while the copy
  stands.

## Enforcement

- The architecture test in `crates/app/tests/architecture.rs` cites this ADR with
  `Verifies: API-async-snmp-until-imedge-crate`. It fails on these:
  - a crate other than `adapter-snmp` that depends on async-snmp, in any kind (clause 1);
  - a requirement of async-snmp other than `=0.18.1` (clause 2);
  - a `Cargo.toml` without the patch entry to `vendor/async-snmp`, or without the exclusion of
    `vendor` (clause 3).
- A test in `crates/adapter-snmp/tests/` cites this ADR. A responder of its own answers a DES and
  a 3DES query with a whole block of padding. The adapter reads both answers into observations.
  The test fails without the change (clause 5).
- The unit test `des_family_accepts_a_whole_padding_block` in the copy tests the limit. It runs
  with `cargo test` inside `vendor/async-snmp/`, not with the workspace's tests.
- `scripts/check-build.sh` runs `cargo deny`, which fails on a source other than crates.io
  (clause 9).

**Not mechanically decidable:** four properties, because no build sees them.

- That the copy equals the published package outside the change (clauses 4 to 6). Cargo.lock
  holds no checksum of a path. Review diffs the copy against the package from crates.io.
- That `NOTICE` and `vendor/NOTICE.md` name the origin (clauses 7 and 8). Review reads them.
- That the public items of `adapter-snmp` name no type of async-snmp (clause 1). Review reads
  them.
- That the move to IMEdge's crate follows its publication (clause 11). The maintainer decides it.
