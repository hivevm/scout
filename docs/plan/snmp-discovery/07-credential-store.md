# Ticket: SNMP credentials stored encrypted, written through the API, never read back

## What to build

The secrets port gets its first adapter: SNMP v2c communities and v3 users with their keys,
stored encrypted with an AEAD cipher, the key read from a file that only the service may read.
An administrator writes, assigns to a scope, and deletes credentials through the API; no request
returns one. A job receives only the credentials of its target's scope. An ADR records the cipher
and the key file before the code.

The maintainer chose on 2026-12-22, for the ADR to record: XChaCha20-Poly1305 of RustCrypto, a
random nonce per secret, and a key of 32 bytes in a file of mode 0600 that a command on the server
creates. Key rotation is later work.

Ticket 08 introduced the types `Credential` and `Secret` of `core-model`, unattended, as a plain
parameter of the scan dispatch. The maintainer reviews them in this ticket, and decides how a
credential that is deleted or rotated is dropped from proto-snmp's client and key caches, which
keep it, and the keys derived from it, in memory until the process ends.

The ADR of ticket 07 of `revision-2026-12-23b` records the seams of `collector`, the credentials
beside the job as a parameter of the scan dispatch among them. The maintainer decided on
2026-12-23 that it is decided together with this ticket.

The maintainer decided the rest on 2026-12-23, and SEC-credentials-sealed-in-sqlite, proposed by
this ticket, records it:

- The ciphertexts stand in a table of the SQLite database, schema version 7. `adapter-secrets-file`
  owns the key file and the cipher behind a port `Sealer` (`seal`, `open`); the core seals before
  it stores. The associated data binds each ciphertext to its credential's name and scope.
- When the store first gets a key, the database keeps a check value sealed with it. The
  application refuses to start when the key does not open it, or when the group or others have any
  right on the key file, and says why. `scout key create <path>` creates the key file.
- `POST /api/v1/credentials` answers 201 with name, scope, kind, and v3 user name, no secret. `PUT`
  with the same name replaces, `DELETE` removes; both and `POST` are for administer alone. `GET`
  lists the same fields for operate and administer; read gets 403.
- `Secret` is zeroed on drop by zeroize. `Credential` and `Secret` of `core-model` are kept.
- On every deletion or change of a credential, the SNMP adapter discards its whole `proto-snmp`
  client with its caches. IMEdge does not change.
- The collector's seams (ticket 07 of revision-2026-12-23b) are decided right after this ticket,
  with the credentials beside the job as a parameter of the scan dispatch.

## Acceptance criteria

- [ ] Given a stored credential, when the database file is read directly, then the secret does not
      appear in it.
- [ ] Given an administrator's token, when it writes a credential, then the response names the
      credential and its scope and holds no secret.
- [ ] Given any token, when it lists or fetches credentials, then no response holds a secret.
- [ ] Given a job for a target in scope `a`, when it asks for credentials, then it receives only
      those assigned to `a`.
- [ ] Given a key file readable by others than the service, then the application refuses to start
      and says why.
- [ ] Given a wrong key, then the application refuses to decrypt and logs no secret.
- [ ] No log line of any test holds a stored secret.

## Read first

- Touches: `crates/adapter-secrets-file/`, `crates/core-app/`, `crates/core-model/`,
  `crates/adapter-sqlite/`, `crates/adapter-memory/`, `crates/adapter-snmp/`,
  `crates/adapter-rest/`, `crates/app/`, `Cargo.toml`, `deny.toml`, `docs/adr/`
- ADR: SEC-credentials-sealed-in-sqlite (proposed by this ticket).
- Glossary: Credential, Scope, Job.
- Specification Q-1; the spec's section *Credentials*; SEC-secret-scanning for the redaction
  marker in test data.
- Seam: the secrets port and HTTP requests against the wired application.
- `docs/plan/revision-2026-12-23b/07-the-collector-s-seams-decided.md`, decided together with
  this ticket.

## Blocked by

- docs/plan/snmp-discovery/06-rest-api.md

## Mode

with the human — it stores, encrypts, and hands out credentials, which
DEV-agent-harness-of-three never leaves to unattended work.
