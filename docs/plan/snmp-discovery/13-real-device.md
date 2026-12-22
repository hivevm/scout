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
