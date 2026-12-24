# Ticket: Acceptance against a real device, and its recording as test data

## What to build

The maintainer runs the binary against at least one real device, the Zyxel GS1915-26HPv2 of the
concept, by SNMP v2c and v3. The session records the device's answers with every credential
replaced by the redaction marker, and adds them as test data of record, so that R1–R5 run from the
real recording, not only from generated data.

## Acceptance criteria

- [ ] Given the real device and its credentials, when a run covers it by v2c, then the device and
      its links match R1–R5.
- [ ] Given the same device by v3, then the result is the same.
- [ ] The recording is committed with `REDACTED` in place of every credential, and
      `scripts/check-secrets.sh` passes on it.
- [ ] The tests of R1–R5 in the domain modules run from the recording and pass.

## Read first

- Touches: `crates/mod-inventory/`, `crates/mod-topology/`, the test data of record,
  `docs/CONVENTIONS.md`
- SEC-secret-scanning (the redaction marker); the specification's provenance constraint.
- The spec's *Testing decisions*.
- Seam: the deriver of each domain module, fed with the recording.

## Blocked by

- docs/plan/snmp-discovery/10-run-end-to-end.md

## Mode

with the human — it needs the maintainer's network, device, and credentials.

## Where it stands (2026-12-24)

Criterion 1 holds; criteria 2 to 4 stay open.

- **v2c:** the maintainer's Zyxel GS1915-26HPv2 was queried by v2c through `scout serve` at
  main 69fd88d, one run over a scope of the device's address alone, hop limit 0. The run
  completed with no failed target, and R1–R5 held as the API listed them: no component and no
  failure for the missing ENTITY-MIB, the identity by the engine id with the base MAC in it; the
  link at interface 23, `swp22`; the neighbour's port shown by its description `LAN:3`; the
  FRITZ!Box a placeholder at a one-sided link; the port descriptions of the cameras kept, with no
  link from them.
- **v3:** the device has no v3 user, so criterion 2 waits until the maintainer sets one up.
- **The recording:** the maintainer decided on 2026-12-24 that the device's data stays out of the
  public repository, as it describes his own network. The recording is kept outside the tree, so
  criteria 3 and 4 are open; they need data that can be published, from another device or made
  anonymous, which is the maintainer's call.
- Beyond R1–R5, the run showed the vendor as an enterprise number and `0.0.0.0` among the
  addresses; both are in `docs/backlog/`.
