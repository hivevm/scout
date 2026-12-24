# Nothing bounds the mutants run under the CI job's timeout

**Observed:** `scripts/sensor-mutants.sh` runs `cargo mutants --in-diff` without a bound of its
own, and the CI job ends at `timeout-minutes: 40`. The sensor must fail nothing
(OPS-mutants-on-the-diff §5), yet a diff large enough to run past the job's timeout fails the
required check. Far off at the measured times: the replay of ticket 04 of `snmp-discovery` took
73 to 78 s. The review of ticket 04 of the revision of 2026-12-23 found it (finding 4).

A fix runs cargo-mutants under `timeout <n>`, with a report line of its own where the bound ends
the run, and the sensor still exits 0. The Latitude of OPS-mutants-on-the-diff covers a bound
without an ADR.

**Where:** the `cargo mutants` line of `scripts/sensor-mutants.sh`, with a case in
`scripts/test-sensor-mutants.sh`; `timeout-minutes` in `.github/workflows/checks.yml`.

Drafted: 2026-12-24
