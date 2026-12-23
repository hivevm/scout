# ARC-protobuf-schemas: Observations and jobs are Protobuf messages generated into core-model, and a stored payload keeps its bytes

- **Status:** 🟢 accepted
- **Date:** 2026-12-22
- **Deciders:** Markus Brigl (maintainer)
- **Applies to:** `schema/`, `crates/core-model/`, the allowlist of the architecture test, every new observation kind and its version

## Context

Jobs and observations are messages between the core and the collectors. The concept makes them
serializable, so that a collector in the server's process and one on a remote host speak the
same contract. Every observation carries a kind with a version, such as `topology.neighbor/1`.
The concept sets two rules for the schemas: a schema only grows, and a break gets a new version.
It also asks that the core store a kind it does not know unchanged.

The quality goals this serves:

- **Q-4** (evolvability): a new scanner for an existing kind changes no core code, and a new kind
  needs only a schema and, if anything is derived from it, a domain module.
- **Q-6** (offline testability): recorded observations are replayed in tests, so their encoding
  must stay readable across versions.
- **Q-3** (trustworthy results): a stored observation is the evidence of a merge or a link; it
  must not change when a later version of the server reads and stores it again.

ARC-ports-and-adapters leaves the serialization format open. Its allowlist admits only crates
without I/O, a clock, an async runtime, or randomness into a core crate.

The concept proposes Protobuf. The maintainer chose prost, with protox to compile the schemas in
pure Rust, the way opamp-fleet builds its Protobuf code without a system `protoc`. The maintainer
chose to generate the types into `core-model` rather than translate between hand-written types
and an adapter's.

prost drops the fields it does not know when it decodes a message. A server that decodes a
payload of a newer version and stores it again would lose what the newer collector sent. So the
envelope carries its payload as bytes, the repository stores those bytes unchanged, and only a
domain module decodes them, to derive.

## Decision

We will define observations and jobs in Protobuf, generate their types into `core-model`, and
store each payload as its source sent it.

1. The schemas must live as `.proto` files under `schema/`, one package per observation kind and
   version, such as `scout.topology.neighbor.v1`.
2. `core-model` must generate its types from those files at build time, with prost-build and
   protox. No system `protoc` may be needed.
3. The envelope must carry the kind as a name and a version, and the payload as bytes.
4. The repository must store and return the payload bytes unchanged. A payload of an unknown kind
   or version must be stored and listed like any other.
5. Only a domain module may decode a payload, and only to derive.
6. Within one version of a kind, a schema may only add fields. Renaming a field keeps its number.
   Removing a field reserves its number and name. Any other change is a new version of the kind.
7. Each version of each kind must have recorded bytes under `schema/` that a test decodes. A
   change that breaks the decoding of recorded bytes fails that test.
8. prost and its runtime crate `bytes` stand on the allowlist of the architecture test, each with
   its reason. prost-build and protox are build dependencies of `core-model` only.
9. A generated module of `core-model` must be named for the domain, such as `schema`, not for the
   format.

**Out of scope:**

- the transport between a remote collector and the server, which comes with the separate
  collector;
- the encoding of the REST API, which comes with the API;
- how the repository lays out its tables.

## Latitude

- The Rust names of the generated types, their derives, and whether the generated code gets
  helper functions. None needs an ADR.
- The form of the recorded bytes under `schema/`, binary or text. It needs no ADR.

## Alternatives considered

- **prost with the generated code committed** — no code generation in the build, but more files
  and a check that the committed code matches the schemas.
- **rust-protobuf 3** — it keeps unknown fields by itself, so the payload could be decoded and
  stored again. It is less maintained than prost and differs from opamp-fleet.
- **Hand-written types in `core-model` and an adapter that translates to Protobuf** — the core
  would be free of Protobuf, but every kind would be defined twice and translated both ways.
- **serde with JSON or CBOR** — no schema file, so neither the rule that a schema only grows nor
  a collector in another language would have a contract to read.
- **Decoding the payload into typed fields of the envelope** — simpler to read, but prost would
  then drop the unknown fields of a newer version when the server stores it again.

## Sources / Prior art

- prost 0.14.6, Apache-2.0 — <https://crates.io/crates/prost>. Support for unknown fields is still
  open: <https://github.com/tokio-rs/prost/issues/2> and the pull request
  <https://github.com/tokio-rs/prost/pull/1340>, both open on 2026-12-22.
- protox 0.10.0, MIT OR Apache-2.0 — <https://crates.io/crates/protox>: a Protobuf compiler in
  pure Rust that feeds prost-build.
- Protocol Buffers, *Updating A Message Type* —
  <https://protobuf.dev/programming-guides/proto3/#updating>: the rules for compatible changes, and
  *Unknown Fields* on the same page.
- opamp-fleet's workspace manifest, which builds its Protobuf code with prost, prost-build, and
  protox without a system `protoc` (read under `.scratch/ext/`, not copied).
- The maintainer's concept document, its sections on the envelope, the data model, and the rules
  that protect the core.

## Consequences

- Positive: a collector in another language can read the same schemas, which serves the later
  separate collector.
- Positive: a stored observation never changes, so evidence stays as the source sent it (Q-3).
- Positive: no `protoc` in the Dev Container or the CI job.
- Negative / trade-offs: a domain module decodes payloads on each derivation, which costs time.
  The load test shows whether it matters.
- Negative / trade-offs: the core depends on prost, a technology crate. The allowlist names it,
  and the core uses it only for its own types.
- Negative / trade-offs: the build of `core-model` runs code generation, which costs build time.
- Follow-ups: whether a check compares each schema with its version on `main`, once a breaking
  change slips past the recorded bytes.

## Enforcement

- A test of `core-model` decodes the recorded bytes of each version of each kind under `schema/`
  and cites this ADR with `Verifies: ARC-protobuf-schemas`. It decides clause 7, and through it
  the part of clause 6 that breaks old bytes.
- A test of the repository port stores a payload of an unknown kind and one with a field its
  schema lacks. It reads both back unchanged, cites this ADR and decides clauses 3 and 4.
- The architecture test of ARC-ports-and-adapters fails on a core crate that depends on a crate
  off the allowlist. It decides clause 8.

**Not mechanically decidable:** two clauses, because no test reads the intent of a change.
Whether a change within one version only adds fields (clause 6) is held by review where the
recorded bytes still decode. Whether only a domain module decodes a payload (clause 5) is held by
review.
