# Ticket: Acceptance against a real device, and its recording as test data

## What to build

The maintainer runs the binary against at least one real device, the Zyxel GS1915-26HPv2 of the
concept, by SNMP v2c and v3. The session records the device's answers with every credential
replaced by the redaction marker, and adds them as test data of record, so that R1–R5 run from the
real recording, not only from generated data.

## Acceptance criteria

- [x] Given the real device and its credentials, when a run covers it by v2c, then the device and
      its links match R1–R5.
- [ ] Given the same device by v3, then the result is the same.
- [x] The recording is committed anonymized: every value that could name the device or its
      network is made up, it holds no credential, which `REDACTED` would replace, and
      `scripts/check-secrets.sh` passes on it.
- [x] The tests of R1–R5 in the domain modules run from the anonymized recording and pass.

## Read first

- Touches: `crates/mod-inventory/`, `crates/mod-topology/`, the test data of record under
  `crates/simulator/recorded/` and its tool `simulator record`, `docs/CONVENTIONS.md`
- SEC-secret-scanning (the redaction marker); the specification's provenance constraint.
- The spec's *Testing decisions*.
- Seam: the deriver of each domain module, fed with the recording.

## Blocked by

- docs/plan/snmp-discovery/10-run-end-to-end.md

## Mode

with the human — it needs the maintainer's network, device, and credentials.

## Where it stands (2026-12-24)

Criteria 1, 3, and 4 hold; criterion 2 stays open.

- **v2c:** the maintainer's Zyxel GS1915-26HPv2 was queried by v2c through `scout serve` at
  main 69fd88d, one run over a scope of the device's address alone, hop limit 0. The run
  completed with no failed target, and R1–R5 held as the API listed them, as the spec states
  each.
- **v3:** the device has no v3 user, so criterion 2 waits until the maintainer sets one up.
- **The recording:** the maintainer decided on 2026-12-24 that the device's data goes into the
  public repository only anonymized. `simulator record` wrote the 39 observations of the v2c run
  from its database into `crates/simulator/recorded/zyxel-gs1915-26hpv2.v2c.hex`, every value that
  could name the device or its network made up (`crates/simulator/src/recording.rs`). The database
  stays outside the tree. The recording holds what the reader of 69fd88d stored: its system names
  no vendor, and its addresses include `0.0.0.0`, which the reader drops since.
- **Once v3 runs:** the run by v3 is recorded the same way, beside the v2c recording, and the
  recorded cases of R1–R5 run from it too.
