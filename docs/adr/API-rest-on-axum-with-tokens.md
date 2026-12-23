# API-rest-on-axum-with-tokens: The REST adapter serves the inquiry and the corrections through axum, over rustls TLS or on loopback alone, to bearer tokens of one role each, stored as SHA-256 hashes

- **Status:** 🟢 accepted
- **Date:** 2026-12-23
- **Deciders:** Markus Brigl (maintainer)
- **Applies to:** `crates/adapter-rest/`, the Inquiry port, the token port, and the `links` of the Repository port of `crates/core-app/`, the stores of tokens and scopes in `crates/adapter-memory/` and `crates/adapter-sqlite/`, the wiring of the server and the token command in `crates/app/`, `Cargo.toml`, `deny.toml`, the architecture test in `crates/app/tests/`, every crate that adds axum, axum-server, hyper, tower, rustls, or tokio-rustls

## Context

Ticket 06 of snmp-discovery gives the inquiry port its REST adapter. An operator lists devices
and links with filters and pages, defines scopes, and sets a merge or a split by hand.
Its *Mode* stops at this ADR before the code. The spec's *ADR impact* names "the HTTP framework
and the token scheme — the API ticket".

The maintainer decided on 2026-12-22, for this ADR to record:

- axum on tokio;
- tokens of 256 random bits, shown once, stored only as their SHA-256 hash, one role each, the
  first administrator token from a command on the server;
- TLS with rustls built in. Without a certificate, the server listens on the loopback address only,
  so that no token crosses the network in clear text.

The forces:

- **Q-7** (authenticated access): the server serves an API request only with a valid token whose
  role allows the action. The roles are read, operate, and administer.
- **Q-1** (credential security) and the threats: an API token is an asset. No response and no log
  line holds a token's secret after its creation (criterion 7 of the ticket).
- **G-16**: every datum but a credential, and every action, through an API. **G-13**: a link, a
  merge, or a split set by hand is kept over every later discovery.
- **G-5** and `inventory.correction/1`: a correction's subject holds the identifiers and devices of
  both sides, and only a split of the same subject undoes a merge.
- **Q-4**: axum, hyper, and rustls are technologies. They stand in an adapter alone
  ([ARC-ports-and-adapters §2](ARC-ports-and-adapters.md)).
- [ARC-synchronous-core §4](ARC-synchronous-core.md): an async adapter calls a core function that
  may block through `spawn_blocking` or a thread of its own.
- [API-sqlite-transaction-per-batch §1](API-sqlite-transaction-per-batch.md): only
  `adapter-sqlite` depends on rusqlite, so the REST adapter cannot keep a table of its own.
- `deny.toml` allows Apache-2.0, MIT, the BSD licenses, ISC, Zlib, Unicode-3.0, and CC0-1.0. It
  does not allow the OpenSSL license.
- `Cargo.lock` holds `sha2` 0.11 and `getrandom` 0.4 already, through the SNMP adapter. No crate
  of the workspace logs yet.

This decision picks a framework, a protocol stack, and a credential scheme, binds the public
interface of the system, and adds ports to the core. Each is costly to reverse.

### What the tree does not have yet

Reading the code against the ticket showed four gaps. Questions 4 to 7 below take them up.

- **Scopes are not stored.** `core_model::Scope` exists, but no port stores or lists one. Ticket 10
  starts a run over a stored scope.
- **Tokens have no store.** A token needs a store that outlives a restart. The REST adapter may not
  hold rusqlite.
- **A link set by hand has no form.** No observation kind carries it, and
  [ARC-topology-derives-after-the-inventory](ARC-topology-derives-after-the-inventory.md) leaves "a
  link set by hand" out of scope. A link derived anew replaces the stored links of its scope, so a
  link set beside the derivation would not survive it.
- **The ticket reaches beyond its *Touches*.** Scopes, tokens, and a link set by hand change
  `core-model`, `schema/`, `mod-topology`, `adapter-memory`, and `adapter-sqlite`. The ticket names
  none of them. Its first criterion also refuses a run, which ticket 10 starts.

### Questions for the maintainer

The maintainer was not in the session that wrote this proposal. Each question names the
alternatives and the recommendation. The *Decision* below follows the recommendations, and the
answers revise it.

1. **How a listed link names its scope** (from the review of ticket 16). A device identifier and a
   placeholder's identifier are unique within a scope only. `Repository::links` returns a `Link`
   without its scope.
   - (a) The port lists each link with its scope, as `Scoped<Link>` or a field `scope` of `Link`.
     The row of `adapter-sqlite` holds the scope already. A filter by an end without a scope stays,
     and each item says which scope its match lies in.
   - (b) A filter of links by an end must name a scope. The API refuses it with 400 otherwise. A
     list of every scope still returns links that do not say their scope.
   - (c) Both.
   - **Recommended: (a).** A device carries its scope, and a link then does as well. It is the
     only form in which a list of several scopes can be read at all. It changes the return type
     of the port and both adapters, but no schema.
2. **The crypto provider of rustls.** rustls 0.23 takes aws-lc-rs by default and ring by a
   feature.
   - (a) ring, with the default features of rustls off. The rustls team keeps ring under security
     maintenance since 2025, and RustSec withdrew its advisory that ring was unmaintained. It lacks
     the post-quantum key exchange.
   - (b) aws-lc-rs, the default. It has the post-quantum key exchange and a FIPS build. It carries
     the OpenSSL license, which `deny.toml` would have to allow, and builds a large C library.
   - (c) A provider of RustCrypto. It is not marked ready for production.
   - **Recommended: (a).** It keeps `deny.toml` as it is and the build light. A move to (b) for
     post-quantum key exchange is one superseding ADR.
3. **How TLS joins axum.**
   - (a) axum-server with its feature `tls-rustls`, MIT. It serves an axum router over rustls and
     reloads a certificate.
   - (b) tokio-rustls with an accept loop of the adapter's own, given to `axum::serve` as a
     listener. One crate fewer, more code of our own that handles a handshake.
   - **Recommended: (a).** The adapter writes no handshake code.
4. **Where tokens are stored.**
   - (a) A port `Tokens` of `core-app`, beside the repository, which `adapter-sqlite` keeps in a
     table of the same database and `adapter-memory` in memory. A new schema version creates the
     table.
   - (b) A file of its own, written by the adapter. A second store to back up and to lock.
   - **Recommended: (a).** One database, one backup, and the contract tests of both adapters.
5. **Where scopes are stored.**
   - (a) The Repository port gains `define_scope` and `scopes`, kept by both adapters in the same
     schema version as the tokens. A scope keeps its name as its key, and a definition replaces the
     earlier one of its name.
   - (b) Scopes as observations of a kind of their own, derived like a device. A scope is
     configuration, not a fact a source reports.
   - (c) Scopes in the configuration file of `app`, read only through the API. The ticket asks an
     operator to define them through the API.
   - **Recommended: (a).** The size limit of a scope, a /16 of IPv4 or a /112 of IPv6, is then
     checked in the core, before the store.
6. **How a link is set by hand.**
   - (a) A new observation kind `topology.correction/1` names two ends, each a device or
     placeholder and a port, of one scope. The API writes it as an observation, and `mod-topology`
     keeps the link it names over what the reports derive, marked as set by hand, with the
     correction as its evidence. The latest correction of the same two ends counts.
   - (b) The store keeps links set by hand beside the derived ones and merges both when it lists
     them. The store would then decide what a link is, against
     [ARC-ports-and-adapters §9](ARC-ports-and-adapters.md).
   - **Recommended: (a).** It is the pattern of `inventory.correction/1`, and a derivation reads it
     as input. Removing a link by hand stays out of this ticket and goes to the backlog.
7. **How the ticket is cut.**
   - (a) Ticket 06 keeps all and names the added paths in its *Touches*.
   - (b) Ticket 06 keeps the adapter, TLS, the tokens, the lists, the scopes, and the merges and
     splits. A new ticket takes the link set by hand: the kind, the rule in `mod-topology`, and its
     endpoint. The refusal of a run over more than 65,536 addresses moves to ticket 10.
   - **Recommended: (b).** Each ticket stays one revert, and the cut follows the gap the tree
     shows. Ticket 06 still lists links, which is what ticket 10 needs.
8. **The form of a token's secret.**
   - (a) A fixed prefix, `scout_`, and the 256 bits in base64url without padding: 49 characters.
     The prefix lets the secret scanning of
     [SEC-secret-scanning](SEC-secret-scanning.md) find a token by a rule of its own.
   - (b) The 256 bits in hexadecimal, 64 characters, without a prefix.
   - **Recommended: (a).** The rule in `.gitleaks.toml` follows with the code.
9. **The first administrator token.** No binary exists yet; ticket 10 brings the one that serves
   from a configuration file.
   - (a) `app` gains its binary now with one command, `token create <role>`, on the database of a
     given path. It prints the secret once to standard output and nothing else. Ticket 10 adds the
     command that serves.
   - (b) A function of `app` alone, which the tests call, and the command with ticket 10.
   - **Recommended: (a).** The maintainer asked for a command, and the criterion on a token shown
     once needs a way to make the first.

## Decision

We will serve the REST API from one adapter crate on axum. It answers over rustls TLS, or on
loopback alone, only to bearer tokens of one role each, stored as SHA-256 hashes.

1. Only the crate `adapter-rest` may depend on axum, axum-server, hyper, tower, rustls, or
   tokio-rustls, in any kind.
   - `app` may depend on tokio to start the runtime.
   - The public items of `adapter-rest` must not name a type of these crates.
2. `adapter-rest` must reach the core only through its inbound ports and the token port.
   - It must call a port through `tokio::task::spawn_blocking`
     ([ARC-synchronous-core §4](ARC-synchronous-core.md)).
3. `adapter-rest` must serve TLS through axum-server with its feature `tls-rustls-ring`.
   - rustls must use the crypto provider ring.
   - The default features of rustls must stay off, so that aws-lc-rs is not built.
   - The server must speak HTTP/1.1 alone, with a header read timeout of 30 s and a body limit
     of 64 KiB.
4. With a certificate and its key configured, the server may listen on any address.
   - Without them, the server must listen on a loopback address only.
   - `app` must refuse to start when its configuration names another address without a
     certificate. It must say why.
5. A token's secret must be 256 bits from the random source of the operating system.
   - `adapter-rest` must draw them through `getrandom`.
   - The secret is `scout_` followed by the bits in base64url without padding.
6. The store must keep a token as the SHA-256 hash of its secret, its role, and its name.
   - The store must not keep the secret.
   - The store must keep a revoked token until an administrator deletes it, and must refuse it.
7. A token must have exactly one role: read, operate, or administer.
   - Read may list devices, links, and scopes.
   - Operate may do what read may, and may define scopes and set a merge or a split.
   - Administer may do what operate may, and may create, list, revoke, and delete tokens.
   - The store must refuse, in the transaction of its write, to revoke or to delete the last
     unrevoked administrator token. The adapter must answer that refusal with 409.
8. Every request must carry a header `Authorization: Bearer <secret>`.
   - The adapter must refuse a request without one, or with an unknown or revoked secret, with 401.
   - The adapter must refuse a request whose role does not allow the action with 403.
   - The adapter must check the token before it routes the request or reads its path or its
     body. A request to an unknown path or with a wrong method thus gets 401 without a valid
     token.
   - The adapter must look the token up by the hash of the secret it received.
9. The response that creates a token must show its secret once.
   - No other response may hold a secret.
   - The adapter must not write a request header to a log.
10. The command `token create <role> <name>` of the binary of `app` must create a token in the
    database of a given path.
    - It must print the secret once to standard output.
    - It is the way to the first administrator token.
11. The Repository port and the Inquiry port must list each link with its scope.
    - A filter by an end without a scope must match that end in every scope.
12. The adapter must write a merge or a split as one `inventory.correction/1` observation.
    - Its subject must hold the identifiers and the devices of both sides, each side sorted.
    - The side whose first item sorts first must be the first side.
    - A merge and a split of the same two sides thus share their subject.
    - The adapter must refuse a correction that names a scope not defined with 422.
13. The core must refuse a scope whose allowed ranges hold more than 65,536 addresses.
    - The refusal must name the size and the limit.
    - The adapter must answer it with 422.
14. A change away from axum, from rustls, or from ring must come with a superseding ADR.

**Out of scope:**

- starting a run and its status, which ticket 10 decides;
- the credential endpoints, which ticket 07 decides;
- a link set by hand. Question 6 sketches its form. Ticket 18 and the ADR it brings decide it,
  as question 7 recommends. That ADR may add the setting of a link to the operate role of
  clause 7;
- token expiry, and the rotation of a certificate while the server runs;
- the logging framework of the server;
- a user interface, and API versions beyond the first.

## Latitude

- The paths, the JSON shape of a device and a link, the query parameters of a filter and a page,
  and the body of an error. No ADR; the tests of the adapter pin them.
- Whether the token port and the scope methods share one trait. No ADR.
- The library that generates a test certificate at test time, as a dev-dependency. No ADR.

## Alternatives considered

- **actix-web** — its own runtime glue beside tokio, where
  [ARC-synchronous-core §3](ARC-synchronous-core.md) has tokio as the only runtime. The maintainer
  chose axum.
- **A plain HTTP server behind a reverse proxy for TLS** — a token would cross the hop between
  proxy and server in clear text, and a second program needs operating. The maintainer chose TLS
  built in.
- **TLS through OpenSSL or native-tls** — C code and a license outside `deny.toml`, against the
  memory safety the specification asks.
- **Tokens as signed JWTs** — no lookup per request, but a revoked token stays valid until it
  expires, against criterion 3 of the ticket. The maintainer chose random tokens.
- **Hashing with a slow hash or a salt, such as Argon2** — such a hash defends a secret of low
  entropy. A secret of 256 random bits cannot be guessed, and a slow hash would cost every request.
- **A comparison of secrets in constant time** — the lookup goes by the hash of the secret. A
  difference in time can only reveal a prefix of a hash, which says nothing about a secret.
- **Each alternative of questions 1 to 9** — in the Context, each with why it was not recommended.
- **No decision** — no API; G-16 and Q-7 stay open, and tickets 07 and 10 stay blocked.

## Sources / Prior art

- The feature spec of snmp-discovery, its sections *API*, *Ports*, and *ADR impact*, and its
  tickets 06, 07, 10, and 16; the review of ticket 16 on the scope of a listed link.
- axum 0.8.9 on docs.rs, MIT, of tokio-rs: <https://docs.rs/crate/axum/latest>.
- axum-server, MIT, with its example `rustls_server`; the version and the feature are in the
  entry of 2026-12-23 below:
  <https://docs.rs/crate/axum-server/latest>.
- rustls 0.23 and its crypto providers, aws-lc-rs by default and ring by a feature:
  <https://docs.rs/crate/rustls/latest>; Google's guide to switching the provider:
  <https://docs.cloud.google.com/rust/docs/switch-rustls-crypto-provider>.
- RUSTSEC-2025-0007, withdrawn: the rustls team keeps ring under security maintenance:
  <https://rustsec.org/advisories/RUSTSEC-2025-0007>.
- The license of aws-lc-rs includes the OpenSSL license, as downstream projects that allow it in
  cargo-deny report. Not checked against its `Cargo.toml` in this session.
- Checked when the dependencies were added, on 2026-12-23: axum 0.8.9, axum-server 0.9.2, rustls
  0.23.49, ring 0.17.14 under `Apache-2.0 AND ISC`. The feature `tls-rustls` of axum-server 0.9
  enables `rustls/aws-lc-rs`; its feature `tls-rustls-ring` enables `rustls/ring` alone, so
  clause 3 names that one. rustls 0.23.48 deprecates `rustls::crypto::ring::default_provider`
  for its lack of post-quantum key exchange, the negative consequence this ADR accepts; the
  adapter marks its one use of it as expected.

## Consequences

- Positive: Q-7 gets its API part; every request carries a role, and the tests hold the role
  matrix.
- Positive: a leaked database holds no usable token, and a token cannot cross the network in clear
  text (Q-1, the threats).
- Positive: a listed link says its scope, so a list over several scopes is unambiguous.
- Positive: tokens and scopes live in the one database, under the contract tests of both adapters.
- Negative: the core gains a token port and scope methods, and the schema of `adapter-sqlite` a
  version.
- Negative: ring lacks the post-quantum key exchange of aws-lc-rs.
- Negative: an operator without a certificate reaches the API only from the server itself.
- Follow-ups: the link set by hand, as its own ticket and kind; the removal of a link by hand, as a
  backlog item; a gitleaks rule for the prefix `scout_`; token expiry; the logging framework.

## Enforcement

- The architecture test cites this ADR with `Verifies: API-rest-on-axum-with-tokens`. It fails on
  these:
  - a crate other than `adapter-rest` that depends on axum, axum-server, hyper, tower, rustls, or
    tokio-rustls (clause 1);
  - a dependency graph that holds aws-lc-rs or aws-lc-sys (clause 3).
- The HTTP tests in `crates/app/tests/rest.rs`, against the core wired by `app` on the SQLite
  repository, and the TLS test of `adapter-rest` cite this ADR:
  - each route of the router's table gets 401 without a token, or with an unknown or a revoked
    one (clauses 6, 8);
  - without a token, an unknown path, a wrong method, and a body over the limit get 401 (clause 8);
  - each role gets 403 for each route above it and passes each route of its own (clause 7);
  - a token created by an administrator shows its secret once; the database file holds its hash
    and not its secret (clauses 5, 6, 9);
  - a TLS request with a certificate generated in the test succeeds (clause 3);
  - a request head not finished in 30 s is closed (clause 3,
    `crates/adapter-rest/tests/timeout.rs`);
  - the preface of HTTP/2 is refused (clause 3, the same file);
  - a body over 64 KiB gets 413 (clause 3);
  - a listed link names its scope; a filter by an end without a scope matches in every scope
    (clause 11);
  - a merge and then a split of the same sides, in either order of sides, leave two devices
    (clause 12);
  - the last unrevoked administrator token is refused revocation and deletion with 409 (clause 7);
  - two administrators who revoke each other at once leave one of them (clause 7);
  - a correction that names a scope not defined is refused with 422 (clause 12);
  - a scope over a /15 of IPv4 is refused with 422, its size, and the limit (clause 13).
- A test of `app` cites this ADR. A configuration with another address than loopback and no
  certificate refuses to start (clause 4). The command `token create` prints one secret that the
  API then accepts (clause 10).
- The contract tests of `core-app` cite this ADR. Both adapters list a link with its scope and keep
  a token by its hash (clauses 6, 11). Both refuse to revoke or to delete the last unrevoked
  administrator token (clause 7).

**Not mechanically decidable:** two properties, because no test sees every path.

- That no log line holds a secret (clause 9). No crate logs, and no log subscriber is installed,
  so nothing is written. Review reads each log call the adapter adds. The ticket that brings the
  logging framework adds the test that captures the log of the HTTP tests and searches it for the
  secrets.
- That the public items of `adapter-rest` name no type of axum, hyper, or rustls (clause 1).
  Review reads them.
