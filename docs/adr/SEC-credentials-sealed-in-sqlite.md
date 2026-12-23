# SEC-credentials-sealed-in-sqlite: SNMP credentials are sealed by XChaCha20-Poly1305 under a key file of the server, kept in the SQLite database, written only by an administrator, and never returned

- **Status:** 🟢 accepted
- **Date:** 2026-12-23
- **Deciders:** Markus Brigl (maintainer)
- **Applies to:** `crates/adapter-secrets-file/`, the Sealer port and the credential store of `crates/core-app/`, `Secret` and `Credential` of `crates/core-model/`, the stores of credentials in `crates/adapter-memory/` and `crates/adapter-sqlite/`, the credential routes of `crates/adapter-rest/`, the discarding of the client in `crates/adapter-snmp/`, the key file, the key command, and the wiring in `crates/app/`, the allowlist of the architecture test, `Cargo.toml`, `deny.toml`, every crate that adds chacha20poly1305 or zeroize

## Context

Ticket 07 of snmp-discovery gives the secrets port its first adapter. An administrator writes SNMP
v2c communities and v3 users with their passwords through the API, assigns each to a scope, and
deletes it. No request returns one. A job receives only the credentials of its target's scope.
The ticket's *Mode* stops at this ADR before the code. The spec's *ADR impact* names "the cipher
and the key file of the credential store — the credential ticket".

The maintainer decided on 2026-12-22 and 2026-12-23, for this ADR to record:

- XChaCha20-Poly1305 of RustCrypto, a random nonce per secret, a key of 32 bytes in a file of mode
  0600 that a command on the server creates. Key rotation is later work.
- The ciphertexts stand in a table of the existing SQLite database: one backup, one transaction.
  A crate `adapter-secrets-file` owns the key file and the cipher behind a port `Sealer` with
  `seal` and `open`. The core seals before it stores.
- The associated data binds each ciphertext to the name and the scope of its credential, so a
  swapped row does not decrypt.
- On every deletion or change of a credential, the SNMP adapter discards its whole `proto-snmp`
  instance with its client and key caches. The next queries derive the keys again. IMEdge does
  not change.
- `POST /api/v1/credentials` takes a name, a scope, and a community or a v3 user with its digest,
  cipher, and passwords. It answers 201 with the name, the scope, the kind, and the v3 user name,
  and no secret. `PUT` with the same name replaces, which is a rotation. `DELETE` removes. `GET`
  lists name, scope, kind, and user name. Writing and deleting is for administer alone. Listing is
  for operate and administer; read gets 403.
- `Secret` is zeroed in memory on drop, by the crate zeroize of RustCrypto.
- When the store first gets a key, the database keeps a check value sealed with it. At start, the
  application refuses to start when the key does not open it, and says why without naming a
  secret.
- The command `scout key create <path>` creates the key file with mode 0600. The application
  refuses to start when the group or others have any right on the file, and says why.
- The types `Credential` and `Secret` of `core-model`, which ticket 08 introduced unattended, are
  kept. The maintainer reviewed them; zeroize is added.
- The seams of the collector, ticket 07 of revision-2026-12-23b, are decided right after this
  ticket, with the shape it leaves: the credentials beside the job as a parameter of the scan
  dispatch.

The forces:

- **Q-1** (credential security): stored encrypted at rest, never returned through the API, never
  written to a log, used only for the scopes it is assigned to. The threats name the secret store
  as a trust boundary: credentials are handed out per job and per scope.
- **G-16**: every datum but a credential through the API. A credential is only written.
- **Q-7**: every action of the API bound to a role.
  [API-rest-on-axum-with-tokens](API-rest-on-axum-with-tokens.md) leaves the credential endpoints
  to this ticket. Its clause 7 lists the roles; this ADR adds to it, as
  [ARC-hand-set-links-are-corrections](ARC-hand-set-links-are-corrections.md) did.
- [ARC-ports-and-adapters §7](ARC-ports-and-adapters.md): a core crate takes a crate from outside
  only from the allowlist. zeroize has no I/O, no clock, no runtime, and no randomness. The cipher
  draws its nonce from the operating system, so it stays in an adapter.
- [API-sqlite-transaction-per-batch §8](API-sqlite-transaction-per-batch.md): a new table is a new
  schema version, version 7.
- [ARC-synchronous-core](ARC-synchronous-core.md): the Sealer port is synchronous.
- The scan dispatch port says today that its adapter may keep the credentials and the keys derived
  from them in memory until the process ends. `proto-snmp` keeps a client per target and the
  localized keys of a v3 user. A deleted credential would thus live on in memory.
- [DEV-agent-harness-of-three](DEV-agent-harness-of-three.md) never leaves credential code to
  unattended work.

A cipher and a stored layout are costly to reverse once credentials are stored. A reader without
this conversation could also take the ciphertexts beside the inventory, not in a file of their
own, for a mistake.

## Decision

We will keep SNMP credentials in SQLite, sealed by XChaCha20-Poly1305 under the server's key
file, written by administrators alone and never returned.

1. Only the crate `adapter-secrets-file` may depend on chacha20poly1305, in any kind.
   - It must implement the port `Sealer` of `core-app`, with a method `seal` and a method `open`.
   - The port must not name a type of chacha20poly1305.
2. `seal` must encrypt with XChaCha20-Poly1305 under the key of the key file.
   - It must draw a new nonce of 24 bytes from the random source of the operating system for each
     call.
   - It must return the nonce, then the ciphertext with its tag.
   - `open` must refuse a sealed value whose tag does not verify, and must return no part of it.
3. The key file must hold exactly 32 bytes, the key.
   - The command `scout key create <path>` must create it with 32 bytes from the random source
     of the operating system.
   - It must create the file with mode 0600, and must refuse a path that exists.
4. `app` must read the key file before it serves.
   - It must refuse to start when the group or others have any right on the file, or when the file
     does not hold 32 bytes.
   - It must check the mode on the file it opened. It must say why it refuses, and name the path.
5. The core must seal a credential before it hands it to the store.
   - The plaintext must be the whole credential: its kind, its user name, its digest, its cipher,
     and its secrets.
   - The plaintext must begin with a byte that names its format.
6. The associated data of a credential must hold its name and its scope, each prefixed by its
   length.
   - It must begin with a tag of its own, which the associated data of the check value of
     clause 9 does not share.
   - A sealed value thus opens only under the name and scope it was sealed for.
7. `adapter-sqlite` must keep the sealed credentials in a table of their own, added by the step to
   schema version 7.
   - A row must hold the name, the scope, the kind, the v3 user name, and the sealed value.
   - The name must be unique. The table must hold no secret in clear.
   - `adapter-memory` must keep the sealed credentials too, under the same contract tests.
8. The core must hand a job only the credentials of the job's scope, each opened under that scope.
   - A credential that does not open must be left out.
   - The core must report it by its name and scope alone.
9. When the store first gets a key, it must keep a check value sealed with that key.
   - The check value is a fixed plaintext under a fixed associated data.
   - At start, `app` must refuse to start when the key does not open it. It must say why without
     naming a secret.
10. The REST adapter must serve the credentials on these routes. This adds to clause 7 of
    [API-rest-on-axum-with-tokens](API-rest-on-axum-with-tokens.md).
    - `POST /api/v1/credentials` creates one and answers 201. `PUT /api/v1/credentials/{name}`
      replaces one. `DELETE /api/v1/credentials/{name}` removes one.
    - These three routes are for the role administer alone.
    - `GET /api/v1/credentials` lists the credentials. Operate and administer may list them. Read
      must get 403.
    - The adapter must refuse with 422 a credential whose scope is not defined.
11. No response of the API may hold a secret of a credential.
    - A response that writes or lists a credential holds its name, its scope, its kind, and its v3
      user name alone.
    - The answer to a malformed body must quote no part of the body.
12. Every value of the workspace that holds a secret of a credential in clear must zero its memory
    on drop, through zeroize.
    - This holds for `Secret`, the plaintext of `seal` and `open`, and the key.
    - zeroize must stand on the allowlist of the core with its reason.
13. On every deletion or change of a credential, `adapter-snmp` must discard its whole
    `proto-snmp` client with its caches.
    - `app` must have it discarded after the change commits and before the next dispatch.
    - The next queries open a new client and derive their keys again.
    - The scan dispatch port must no longer allow its adapter to keep a credential until the
      process ends.
14. A change away from XChaCha20-Poly1305 or from the key file must come with a superseding ADR.

**Out of scope:**

- key rotation, and a key from a secret manager or a key derivation from a passphrase;
- a credential assigned to more than one scope. One secret for two scopes is two credentials;
- the zeroing of copies that dependencies make, such as `proto-snmp`'s own secret and keys, or the
  buffers of the HTTP body;
- the shape of the scan dispatch and the role of `collector`, which the ADR of ticket 07 of
  revision-2026-12-23b decides;
- the logging framework, and the test that searches its log for secrets.

## Latitude

- The JSON shape of a credential, the status codes besides 201, 403, and 422, and the error body.
  No ADR; the tests of the adapter pin them.
- Whether the credential store is a trait of its own or shares one with the token port. No ADR.
- How `app` learns of a committed change for clause 13, such as a port the core notifies or a
  generation the store keeps. No ADR, as long as no dispatch after the commit uses the old client.
- The encoding of the plaintext after its format byte. No ADR; a new format is a new byte.
- The fixed plaintext and the tags of the associated data. No ADR; the code names them once.

## Alternatives considered

- **AES-256-GCM** — a random nonce of 96 bits gives a collision bound that limits the count of
  seals under one key. XChaCha20's 192 bits make a random nonce safe without a counter, and the
  cipher is constant-time without hardware support. The maintainer chose XChaCha20-Poly1305.
- **A nonce from a counter** — the counter must survive a restore of a backup, or a nonce repeats.
  A random nonce of 192 bits needs no state.
- **A file of ciphertexts beside the database** — a second backup, and no transaction with the
  scopes a credential names. The maintainer chose a table of the database.
- **A secret manager such as Vault** — an operation to run for one service on one server. It
  stays open as later work beside key rotation.
- **A key derived from a passphrase typed at start** — the service could not restart unattended.
- **The key in the configuration file or an environment variable** — both are read by more than
  the service, and an environment leaks into child processes and crash reports.
- **No associated data** — a row moved to another scope would decrypt, and the job of that scope
  would receive it, against Q-1.
- **The secrets alone sealed, the rest in clear** — the job would trust a kind and a user name that
  a write to the database can change. The listing still reads them in clear.
- **A wrong key found only when a credential first fails to open** — the service would start and
  fail every job of every scope. The check value refuses at start.
- **Keeping the `proto-snmp` client and evicting one credential** — `proto-snmp` offers no such
  call, and the maintainer chose no change to IMEdge.
- **A superseding ADR for the roles** — a copy of fourteen clauses for one route group, as
  ARC-hand-set-links-are-corrections weighed.
- **No decision** — Q-1 stays open, and ticket 10 has no credentials to hand a job.

## Sources / Prior art

- The feature spec of snmp-discovery, its sections *Credentials*, *Ports*, and *ADR impact*, and
  its tickets 07, 08, and 10; the specification's Q-1, G-16, Q-7, and its threats.
- The maintainer's decisions of 2026-12-22 and 2026-12-23 for ticket 07.
- chacha20poly1305 0.11.0, released 2026-06-28, Apache-2.0 OR MIT, of RustCrypto: `XNonce` of 24
  bytes, a key of 32 bytes, `XNonce::generate()` through the default feature `getrandom`, the
  associated data as an argument of `encrypt_in_place`, and a feature `zeroize`. Read on
  <https://docs.rs/chacha20poly1305/0.11.0/chacha20poly1305/> on 2026-12-23. It depends on aead
  0.6, chacha20 0.10, and poly1305 0.9.
- zeroize 1.9.2, released 2026-11-17, Apache-2.0 OR MIT: `Zeroize` for `String` and `Vec`, the
  wrapper `Zeroizing`, and the derive `ZeroizeOnDrop` behind the feature `zeroize_derive`. Its
  docs warn that it cannot zero copies a reallocation left behind. Read on
  <https://docs.rs/zeroize/1.9.2/zeroize/> on 2026-12-23.
- `deny.toml` allows Apache-2.0 and MIT.
- The IETF draft of XChaCha20 (draft-irtf-cfrg-xchacha) and RFC 8439, ChaCha20 and Poly1305, for
  the nonce sizes and the AEAD. Cited from memory, not read in this session.
- The code as of this proposal: `crates/core-model/src/credential.rs`, the scan dispatch port in
  `crates/core-app/src/ports.rs`, `Snmp::open` in `crates/adapter-snmp/src/lib.rs`, the schema
  steps of `crates/adapter-sqlite/src/lib.rs`, the route table of
  `crates/adapter-rest/src/routes.rs`, and `crates/app/src/main.rs`.

## Consequences

- Positive: a copy of the database alone holds no usable credential, which serves Q-1.
- Positive: a row swapped between scopes does not open, so no job of another scope receives it.
- Positive: a wrong key is found at start, before any job.
- Positive: credentials share the backup and the transactions of the scopes they name.
- Negative / trade-offs: the database and the key file must both be backed up, and kept apart. A
  lost key file loses every credential.
- Negative / trade-offs: a change of any credential drops every cached v3 key, and the next
  queries derive them again.
- Negative / trade-offs: copies outside the workspace's types, in `proto-snmp` and in the buffers
  of the HTTP body, are not zeroed.
- Negative / trade-offs: the schema of `adapter-sqlite` gains a version, and the core gains
  zeroize on its allowlist.
- Follow-ups: key rotation; a gitleaks rule for a stored credential's shape where it differs from
  SEC-secret-scanning; the test of the log once the logging framework exists.

## Enforcement

- The architecture test cites this ADR with `Verifies: SEC-credentials-sealed-in-sqlite`. It fails
  on a crate other than `adapter-secrets-file` that depends on chacha20poly1305 (clause 1).
- Tests of `adapter-secrets-file` cite this ADR:
  - two seals of one plaintext differ, and each opens (clause 2);
  - a sealed value under another key, another name, or another scope does not open (clauses 2, 6);
  - a key file that the group or others may read is refused with a reason (clauses 3, 4);
  - `scout key create` makes a file of 32 bytes and mode 0600, and refuses an existing path
    (clause 3).
- The contract tests of `core-app` cite this ADR. Both stores keep a credential under its name and
  scope, and a job of scope `a` receives only those of `a` (clauses 7, 8).
- A test of `adapter-sqlite` cites this ADR. The database file holds no stored secret (clause 7).
- Tests of `app` cite this ADR:
  - a wrong key refuses to start, and the message holds no secret (clause 9);
  - a key file readable by others refuses to start and says why (clause 4).
- The HTTP tests in `crates/app/tests/rest.rs` cite this ADR:
  - an administrator writes a credential, and the response names it and its scope with no secret
    (clauses 10, 11);
  - no response to any token that lists, writes, or replaces credentials holds a secret, nor
    does a malformed body's answer (clause 11);
  - each role passes or gets 403 on each credential route, as the route table says (clause 10);
  - a scope not defined gets 422 (clause 10).
- A test cites this ADR in which a compile-time bound asserts `ZeroizeOnDrop` for `Secret` and for
  the key of `adapter-secrets-file` (clause 12).
- A test of `adapter-snmp` cites this ADR. A discard makes the next query open a new client
  (clause 13). A test of `app` with a reader that counts discards shows one after a deletion and
  after a replacement (clause 13).

**Not mechanically decidable:** that no log line holds a secret, because no crate logs yet and no
test captures a log. Review reads each log call the credential code adds, as
API-rest-on-axum-with-tokens does for tokens. The ticket that brings the logging framework adds the
test.
