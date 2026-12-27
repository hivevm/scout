# Ticket: No case holds the secret scan's config against gitleaks's own lookup

<!-- Filed on 2026-12-27 from the backlog entry
     no-case-holds-the-secret-scan-s-config-against-gitleaks-own-lookup, by the maintainer's third
     triage of that day, without a spec. Ticket 04 of triage-2026-12-27b found it, and its review
     confirmed it. By the maintainer's decision, a case is added and `--config` stays. The entry's
     line numbers of `scripts/check-secrets.sh` stand unchanged on e9d6cf1; the case without a
     config that #130 added stands at `scripts/test-check-secrets.sh:126-133`. -->

## What to build

`scripts/check-secrets.sh` passes `--config .gitleaks.toml` to gitleaks where the file exists
(`:40-41`). With that line removed, every case of `scripts/test-check-secrets.sh` still passes.

- gitleaks 8.30.1 finds its config in this order (`gitleaks git --help`): `--config`, then the
  variable `GITLEAKS_CONFIG`, then `GITLEAKS_CONFIG_TOML` with the file's content, then
  `<target>/.gitleaks.toml`.
- So without `--config` gitleaks still reads the fixture's `.gitleaks.toml` by itself. The
  explicit `--config` matters only where the caller exports one of the two variables, and no
  case exports one.
- The case without a config (`:126-133`) runs the other branch of `:41` only.

The session adds cases to the self-test that fail when `--config` is removed. For each of
`GITLEAKS_CONFIG` and `GITLEAKS_CONFIG_TOML`, a case exports the variable for the check's run
alone, naming a config written outside the fixture that misses a credential of this domain, such
as one that holds gitleaks's default rules alone. The fixture holds the project's
`.gitleaks.toml` and a committed credential that only a rule of `.gitleaks.toml` finds, such as
the SNMP community. The check must fail on it and name its file. Without `--config`, gitleaks
reads the variable's config, misses the credential, and the case fails.

`scripts/check-secrets.sh` does not change, and `--config` stays.

## Acceptance criteria

- [ ] Given a fixture with the project's `.gitleaks.toml` and a committed SNMP community, and
  `GITLEAKS_CONFIG` exported to a config that misses it, when the check runs, then it fails and
  names the file.
- [ ] Given the same fixture and `GITLEAKS_CONFIG_TOML` exported to the content of such a
  config, when the check runs, then it fails and names the file.
- [ ] Given that config alone, when gitleaks scans the fixture with it as `--config`, then it
  finds nothing: the case's config does miss the credential.
- [ ] Given the check with `--config` removed from `:41`, when the self-test runs, then both new
  cases fail; and with the line restored, every case passes.
- [ ] Given the existing cases, when the self-test runs, then each passes unchanged; and no case
  but the new two exports either variable.
- [ ] Given the change, when `git diff --stat <base>` runs, then it lists
  `scripts/test-check-secrets.sh` and the deletion of this file, and nothing else.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass, the secret scan and
  its self-test among them.

## Read first

- Touches: `scripts/test-check-secrets.sh`, its header (`:3-13`), `repo` and `commit`
  (`:35-53`), `fails_naming` (`:59-64`), and the case without a config (`:126-133`).
- Read only: `scripts/check-secrets.sh`, the config it passes (`:40-41`) and the runs of gitleaks
  (`:43-51`); `.gitleaks.toml`, the rule of the SNMP community; `gitleaks git --help`, the order
  of precedence under `--config`.
- The ADRs that bind the paths, by `nuc sense binding-adrs --sections` with a `--path` for each.
  The self-test cites SEC-secret-scan-as-declared-check, which names `scripts/check-secrets.sh`;
  NUC-host-is-an-adapter names every script under `scripts/`. A new case changes no clause of
  either.
- The golden path: the case without a config (`:126-133`); the fake credentials, built at run
  time so that no line of the file holds one (`:66-72`).
- The seam: the self-test, its cases by `check`, and `fails_naming`.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- The self-test decides criteria 1, 2, and 5, and a run of gitleaks criterion 3. The edit of
  criterion 4, made by hand and reverted, decides it. `git diff --stat` decides criterion 6, and
  the gate criterion 7.
- The scope is one self-test. A wrong result costs one revert.
- It touches nothing DEV-agent-harness-of-three keeps with the maintainer: no ADR and no
  `docs/SPECIFICATION.md` (DEV-agent-harness-of-three §1), and no code that stores, encrypts,
  decrypts, assigns, or hands out credentials (DEV-agent-harness-of-three §11): the self-test
  plants fake credentials to be found, and the check stays. It counts as one ticket under the
  cap of three (DEV-agent-harness-of-three §9).
- A wrong result shows as a red self-test, a new case that passes with `--config` removed, a
  variable that leaks into another case, a fake credential written whole into a line, or a line
  outside the self-test. The revert undoes it. The failing cases under the edit and the green
  gate prove it right.
- Stop: the session writes what it found here and hands off where gitleaks's order of precedence
  differs from the one above, or where no config misses the credential and still loads; where a
  case shows the check wrong, since the check does not change here; where the secret scan of the
  repository finds a line of the change; or where the checks stay red after three attempts.
