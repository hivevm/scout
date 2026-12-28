# Ticket: The secret scan's self-test inherits the caller's gitleaks config

<!-- Filed on 2026-12-28 from the backlog entry
     the-secret-scan-s-self-test-inherits-the-caller-s-gitleaks-config, by the maintainer's
     triage of that day (point 8, a quick win), without a spec. The review of ticket 02 of
     triage-2026-12-27c found it. The line numbers stand here as on c6b5a26. -->

## What to build

`scripts/test-check-secrets.sh` unsets neither `GITLEAKS_CONFIG` nor `GITLEAKS_CONFIG_TOML` after
it sources `.agents/lib/selftest.sh` (`:26`), so its cases read both from the caller. Two cases
change under a caller that exports one:

- **The case without a config** (`:139-146`). Its fixture has no `.gitleaks.toml`, so the check
  runs gitleaks without `--config`, and gitleaks reads the config either variable gives. A caller's
  config without a rule for the provider token fails the case "a provider token without
  .gitleaks.toml fails and names its file" (`:145-146`).
- **The `GITLEAKS_CONFIG_TOML` case** (`:158-159`). `GITLEAKS_CONFIG` precedes
  `GITLEAKS_CONFIG_TOML` in gitleaks' lookup. Where the caller exports `GITLEAKS_CONFIG` with a
  config that finds the SNMP community, the case passes with `--config` removed from
  `scripts/check-secrets.sh`, so it decides nothing.

The gate, the hooks, and CI export neither variable, so they are not affected. The session makes
the self-test independent of both:

- **The unset.** The self-test unsets both variables once, after the `source`, before the first
  case. The existing cases then run as they do under a caller that exports nothing.
- **A case that fails without it.** The self-test runs itself once under each variable, exported
  with a config that holds no rule and guarded against a second descent, and checks that the run
  passes. Without the unset, that case fails.
- **The header.** The header comment (`:3-14`) names that the self-test reads neither variable
  from its caller.

The check `scripts/check-secrets.sh` itself does not change. Every credential stays a fake built at
run time, as the self-test builds them (`:79-85`).

## Acceptance criteria

- [ ] Given a caller that exports `GITLEAKS_CONFIG` naming a config with no rule, when the
  self-test runs, then every case passes.
- [ ] Given a caller that exports `GITLEAKS_CONFIG_TOML` holding a config with no rule, when the
  self-test runs, then every case passes.
- [ ] Given the self-test with the unset removed, when it runs under either export of the two
  criteria above, then it fails: the run is seen to fail before the unset is added.
- [ ] Given a caller that exports `GITLEAKS_CONFIG` naming the project's `.gitleaks.toml`, when
  the self-test runs with `--config` removed from `scripts/check-secrets.sh`, then the
  `GITLEAKS_CONFIG_TOML` case fails as well as the `GITLEAKS_CONFIG` case.
- [ ] Given a caller that exports neither, when the self-test runs, then every case passes, with
  no existing case changed.
- [ ] Given the change, when `git diff --stat <base>` runs, then it lists
  `scripts/test-check-secrets.sh` and the deletion of this file, and nothing else.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass.

## Read first

- Touches: `scripts/test-check-secrets.sh`: the header (`:3-14`), the `source` (`:26`), the case
  without a config (`:139-146`), and the cases under the two variables (`:148-159`).
- Read only: `scripts/check-secrets.sh`, where it passes `--config`; `.agents/lib/selftest.sh`,
  `check` and `summary`; gitleaks' order of `--config`, `GITLEAKS_CONFIG`, and
  `GITLEAKS_CONFIG_TOML`, from its own documentation.
- The ADRs that bind the path, by `nuc sense binding-adrs --sections --path
  scripts/test-check-secrets.sh`. The self-test cites SEC-secret-scan-as-declared-check; a fix of
  the self-test changes no clause of it.
- The golden path: ticket 02 of triage-2026-12-27c (d3004fd), the helper `with` (`:68-71`) and the
  cases under the two variables.
- The seam: the self-test, its cases by `check`, run under a caller's export.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- The self-test decides criteria 1, 2, 4, and 5. The removal of criteria 3 and 4, made by hand and
  reverted, decides them. `git diff --stat` decides criterion 6, and the gate criterion 7.
- The scope is one self-test. A wrong result costs one revert.
- It touches nothing DEV-agent-harness-of-three keeps with the maintainer: no ADR and no
  `docs/SPECIFICATION.md` (DEV-agent-harness-of-three §1), and no code that stores, encrypts,
  decrypts, assigns, or hands out credentials (DEV-agent-harness-of-three §11). It counts as one
  ticket under the cap of three (DEV-agent-harness-of-three §9).
- A wrong result shows as a red self-test under a caller's export, a self-test that stays green
  with the unset removed, a changed case, or a line outside the self-test. The revert undoes it.
  The green runs under each export and without, and the red run without the unset, prove it right.
- Stop: the session writes what it found here and hands off where the fix would change
  `scripts/check-secrets.sh` or `.gitleaks.toml`; where a case needs a real credential; or where
  the checks stay red after three attempts.
