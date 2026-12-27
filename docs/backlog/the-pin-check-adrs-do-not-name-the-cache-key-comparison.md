# The pin check's ADRs do not name the comparison of the cache key

**Observed:** ticket 04 of triage-2026-12-27 made `.github/scripts/check-pins.sh` compare the
versions of cargo-deny and cargo-mutants in the `key:` and the `restore-keys:` of the cargo cache
in `.github/workflows/checks.yml` with the versions its install lines pin. The *Enforcement* of
OPS-dev-container-with-nuc, OPS-mutants-as-declared-sensor, OPS-rust-toolchain-gated-by-nuc, and
SEC-secret-scan-as-declared-check each say what `check-pins.sh` fails on. None of the four names
that comparison, so the check fails on more than any ADR says it does.

**Where:** the next supersession or normalization of one of the four ADRs names the
comparison of the cache key in its *Enforcement*, most likely that of
OPS-mutants-as-declared-sensor, which names the version of cargo-mutants in CI.
OPS-dev-container-with-nuc names the version of cargo-deny in CI, and its *Out of scope*
lists how the CI job caches, so it must drop that line first. The review of ticket 04 of the
revision of 2026-12-23 (finding 5) found the unread cache key. Ticket 04 of triage-2026-12-27
named the gap in the four ADRs and filed this entry.
