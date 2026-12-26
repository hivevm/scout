# SEC-secret-scan-as-declared-check: gitleaks scans every push beside GitHub's push protection as a check nuc.toml declares, and recorded device data is committed without its credentials

- **Status:** 🟢 accepted
- **Date:** 2026-12-26
- **Deciders:** Markus Brigl (maintainer)
- **Applies to:** every commit, `.gitleaks.toml`, `scripts/check-secrets.sh`, the `[[check]]` table of `nuc.toml` that runs it, recorded device data under crates/, `.devcontainer/devcontainer.json`, `.github/workflows/checks.yml`, `.github/scripts/check-pins.sh`
- **Supersedes:** [SEC-secret-scanning](SEC-secret-scanning.md)

## Context

This ADR carries over every clause of [SEC-secret-scanning](SEC-secret-scanning.md). Clauses 1
to 6 keep their numbers. It changes only what the runner of v0.14.3 decided and the paths that
move with the take-up of template v0.16.0:

- Clause 2: a `[[check]]` table of `nuc.toml` runs `scripts/check-secrets.sh`, in place of a line
  of the runner.
- The *Applies to* and the *Enforcement* name the pin check at `.github/scripts/check-pins.sh`.
- The *Enforcement* names `nuc gate` in place of the runner.

Template v0.15.0 removed the runner, and this project takes up v0.16.0 from v0.14.3.
`nuc` runs the template's checks from the list it carries, and a project declares its own checks
as `[[check]]` tables of `nuc.toml`.

The specification names the device credentials as the first asset: SNMP communities and v3 keys,
SSH keys and passwords, API tokens, and WinRM accounts
([Threats & Forbidden Actions](../SPECIFICATION.md#threats--forbidden-actions)). Q-1 forbids the
system to write one to a log. The repository is a path of its own: its test data is recorded by
the project from its own devices ([Constraints](../SPECIFICATION.md#constraints)), and a recorded
SNMP walk or a device answer can carry the community or a key it was read with.

[`AGENTS.md` §7](../../AGENTS.md#7-secrets) forbids a secret in a tracked file and says what a
leak costs. [`SECURITY.md`](../../SECURITY.md) says what the template's configuration does: it
keeps `.env*` files out and lists GitHub's secret scanning with push protection as a repository
setting. GitHub's patterns know the tokens of large providers. They do not know an SNMP community
or a password in a device's answer.

The [catalogue entry](../../.agents/skills/propose-adr/concepts/secrets.md) offers the baseline
alone, a scanner in CI, encrypted files, and a secret manager. The maintainer chose the baseline
and gitleaks, a scanner under the MIT license.

## Decision

We will scan every push with gitleaks beside GitHub's push protection, and commit recorded device
data only with its credentials removed.

1. The script `scripts/check-secrets.sh` must run gitleaks over every commit of the history and
   over the staged and unstaged changes of tracked files. It must fail on every finding and print
   each with its file, line, and rule, its secret redacted.
2. A `[[check]]` table of `nuc.toml` must run `scripts/check-secrets.sh`.
3. The configuration `.gitleaks.toml` must extend gitleaks' default rules with rules for the
   credentials of this domain: SNMP communities, SNMPv3 keys, and passwords. A rule must match a
   quoted literal value in any file. A rule must match an unquoted value only in a file of data
   or configuration. A field or a variable of the code is then no finding.
4. The Dev Container and the CI job must install the same pinned version of gitleaks from its
   release, verified by its published SHA-256 checksum.
5. Recorded device data must replace every credential with the redaction marker `REDACTED` before
   it is committed.
6. An allowlist entry of `.gitleaks.toml` must name its reason beside it.

**Out of scope:**

- How the system stores and hands out the credentials it uses, which an ADR of the credential
  store decides with Q-1.
- Encrypted files and a secret manager. The repository holds no secret the project needs to run.
- Enabling push protection, which is a repository setting under
  [Repository settings](../../CONTRIBUTING.md#repository-settings).

## Latitude

- The pinned version of gitleaks. A raise is a commit that changes the container and the CI job
  together, and it needs no ADR.
- Which file extensions count as data or configuration for clause 3. The list lives in
  `.gitleaks.toml`, and an addition needs no ADR.

## Alternatives considered

- **The baseline alone** — GitHub's push protection. It does not know an SNMP community or a
  password in a device answer, which is the most likely leak of this project.
- **TruffleHog** — a scanner that verifies found credentials against their services. A community
  or a device password has no service to verify against, so the gain does not apply.
- **The gitleaks action** — runs gitleaks in a workflow. It is a third-party action, which
  [SEC-action-references-by-nuc-sense](SEC-action-references-by-nuc-sense.md) keeps out without
  an ADR, and it asks an organization for a license key. The binary runs the same rules in the
  local gate too.
- **A regex scan written by hand under `scripts/`** — the catalogue warns that it misses most real
  leaks.

## Sources / Prior art

- gitleaks, read on 2026-12-22 — <https://github.com/gitleaks/gitleaks>: release v8.30.1 of
  2026-03-21, MIT license, a checksum file published with every release.
- The [catalogue entry for secrets](../../.agents/skills/propose-adr/concepts/secrets.md).
- GitHub, *About secret scanning* —
  <https://docs.github.com/en/code-security/secret-scanning/introduction/about-secret-scanning>.
- `docs/adr/NUC-checks-run-by-nuc.md` and `nuc.toml` of template v0.16.0, read on 2026-12-26:
  a project's own check that is no command of the README is a `[[check]]` table.

## Consequences

- Positive: a community or a password in a recorded walk is caught before the push, locally and
  in CI.
- Positive: the scan runs in the local gate, so an agent sees the finding before the hand-off.
- Negative / trade-offs: domain rules raise false findings, for example a community named
  `public` in a test. Each needs the redaction marker or an allowlist entry with its reason.
- Negative / trade-offs: a scanner finds a secret only after it was written. Rotation stays the
  remedy, as [`AGENTS.md` §7](../../AGENTS.md#7-secrets) says.
- Negative / trade-offs: the scan reads the whole history, so a secret once merged keeps the check
  red until it is allowlisted by its fingerprint, with its reason, after the rotation.
- Negative / trade-offs: [`AGENTS.md` §7](../../AGENTS.md#7-secrets) still says that no check
  enforces the secrets rule. The base cannot be edited, so this ADR is where the check is named.
- Follow-ups: the credential store of the system, with Q-1.

## Enforcement

- The self-test `scripts/test-check-secrets.sh` plants fake credentials in fixture repositories
  and expects `scripts/check-secrets.sh` to fail on each, in a commit, staged, and unstaged. It
  expects the check to pass on the redaction marker and on fields of the code that name a
  credential. It cites this ADR with `Verifies: SEC-secret-scan-as-declared-check`.
- `.github/scripts/check-pins.sh` fails when the version or the checksum of gitleaks differs
  between the Dev Container and the CI job. Its self-test cites this ADR.
- `nuc gate` runs the table of clause 2 before every push where `nuc` is installed. The CI job
  runs it by `nuc gate --ci`.

**Not mechanically decidable:** whether a credential in a format no rule knows was removed from
recorded device data. Review decides it.
