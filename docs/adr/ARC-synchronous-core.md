# ARC-synchronous-core: The ports of the core are synchronous, and tokio runs only in the adapters and the app

- **Status:** 🟢 accepted
- **Date:** 2026-12-22
- **Deciders:** Markus Brigl (maintainer)
- **Applies to:** `crates/core-model/`, `crates/core-app/`, `crates/mod-*/`, the async adapters, `crates/app/`, every port signature

## Context

The concept names the ports by their signatures and leaves open whether they are async: the
implementation decides it by an ADR. ARC-ports-and-adapters puts that decision off until the
first port is built. Its allowlist bars an async runtime from the core.

The forces:

- The network work is async by nature. The SNMP adapter waits on many devices at once, and the
  REST adapter serves many requests. Both need a runtime.
- The core's work is not. It takes a batch in, derives, and answers queries. SQLite, the store of
  this slice, is synchronous.
- **Q-6** (offline testability) and **Q-3** (trustworthy results): the domain modules and the
  core are tested from recorded observations. Synchronous code runs in a plain test, with no
  executor, the same way every time.
- **Q-4** (evolvability): a later store such as PostgreSQL has async drivers. A synchronous port
  then runs it through a blocking bridge.
- opamp-fleet and the Rust port of IMEdge both run on tokio, the crates the project means to
  reuse.

The maintainer chose synchronous ports in the core, with tokio in the adapters and the app.

## Decision

We will keep every port of the core synchronous and run tokio only in the adapters and the app.

1. A core crate must not declare an `async fn`, an `async` block, or a function that returns a
   `Future`.
2. A port of the core is a trait of synchronous methods. An adapter implements it synchronously,
   or bridges to its own async code.
3. tokio is the only async runtime of the workspace. An adapter that needs one uses tokio, and
   `app` starts it.
4. An async adapter or `app` calls a core function that may block through
   `tokio::task::spawn_blocking` or a thread of its own. It never calls one on a runtime worker
   thread. A store write is such a function.
5. A run is driven by `app`: the core offers the steps of a run as synchronous functions, and
   `app` awaits the jobs between them.

**Out of scope:**

- the async API of a remote collector, which comes with the separate collector;
- the features of tokio each crate enables;
- the bridge for an async store, which comes with that store.

## Latitude

- Whether an adapter uses `spawn_blocking`, a dedicated thread, or a channel to reach the core.
  None needs an ADR.
- The pool sizes of the runtime and of the blocking threads. Configuration, no ADR.

## Alternatives considered

- **Async ports, free of a runtime** — the ports as `async fn` in traits, with the core on no
  runtime and a small executor on the allowlist for the tests. It suits async stores, but brings
  trait objects that need boxed futures, `Send` bounds through the core, and async tests, for a
  core that waits on nothing but its store.
- **Async ports on tokio** — the core on tokio as well. The allowlist of ARC-ports-and-adapters
  bars a runtime from the core, and the tests would need the runtime.
- **async-std or smol as the runtime** — async-std is deprecated in favour of smol on crates.io,
  and the crates to reuse are built on tokio.

## Sources / Prior art

- tokio 1.55.0, MIT — <https://crates.io/crates/tokio>; `spawn_blocking` —
  <https://docs.rs/tokio/latest/tokio/task/fn.spawn_blocking.html>.
- The Rust Reference on `async fn` in traits and their object safety —
  <https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility>.
- Gary Bernhardt, *Boundaries*, on a functional core inside an imperative shell, as the
  [catalogue entry](../../.agents/skills/propose-adr/concepts/functional-core.md) cites it.
- The manifests of opamp-fleet and of the Rust port of IMEdge, both on tokio (read under
  `.scratch/ext/`, not copied).
- The maintainer's concept document, its section on the ports.

## Consequences

- Positive: the core and every domain module test without an executor, the same way every time.
- Positive: port traits stay object safe, so `app` wires them as trait objects.
- Negative / trade-offs: each async adapter carries a bridge to the core, which an agent can get
  wrong. A blocking call on a runtime thread stalls the adapter, not the tests.
- Negative / trade-offs: an async store later runs behind a blocking bridge.
- Follow-ups: a contract for the remote collector, once it leaves the server's process.

## Enforcement

- The architecture test of ARC-ports-and-adapters reads the source of each core crate and fails
  on the keyword `async` and on a `Future` in a signature. It cites this ADR with
  `Verifies: ARC-synchronous-core` and decides clause 1.
- The same test fails on a dependency of the workspace on an async runtime other than tokio. It
  decides clause 3.

**Not mechanically decidable:** clause 4, because whether a call blocks a runtime thread depends
on the call path at run time. Review holds it, and the end-to-end tests show a stall as a timeout.
