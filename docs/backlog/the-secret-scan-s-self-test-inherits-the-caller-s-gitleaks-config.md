# The secret scan's self-test inherits the caller's gitleaks config

**Observed:** `scripts/test-check-secrets.sh` does not unset `GITLEAKS_CONFIG` and
`GITLEAKS_CONFIG_TOML` at its start, so its cases read them from the caller's environment. Two
cases change:

- The case without a config (`:144-146`) runs gitleaks without `--config`, so it reads the
  config that either variable gives. It fails where that config has no rule for the provider
  token. A config that holds no rule was seen to fail it under each of the two variables, 1 of
  18 cases failing each time.
- The `GITLEAKS_CONFIG_TOML` case (`:158-159`) stops deciding where the caller exports
  `GITLEAKS_CONFIG`. `GITLEAKS_CONFIG` precedes `GITLEAKS_CONFIG_TOML`, so where the caller's
  config finds the SNMP community, the case passes with `--config` removed from
  `scripts/check-secrets.sh`. The `GITLEAKS_CONFIG` case still fails then, so the removal is
  still caught. This was seen with the project's `.gitleaks.toml` as the caller's config: 1 of
  18 cases failed, the `GITLEAKS_CONFIG` case alone.

The gate, the hooks, and CI export neither variable, and no script or `nuc.toml` sets one, so
they are not affected. The smallest fix is one line after the `source` at `:26`,
`unset GITLEAKS_CONFIG GITLEAKS_CONFIG_TOML`. It reaches the frame of the existing cases.

The same class, a self-test that takes from its caller what its cases depend on, is addressed
for the identity of the private values self-test's commits by ticket 03 of triage-2026-12-27c.

Ticket 02 of triage-2026-12-27c is not widened for this
([NUC-large-work-is-planned §6](../adr/NUC-large-work-is-planned.md)).

**Where:** `scripts/test-check-secrets.sh`, the start after the `source`; the case without a
config and the `GITLEAKS_CONFIG_TOML` case. Found by the review of ticket 02 of
triage-2026-12-27c, round 1, lesser finding 1 and question 1, decided by the maintainer's
dispatcher by the review's recommendation.
