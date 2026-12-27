# Ticket: The pin check reads no version in the CI cache key

<!-- Filed on 2026-12-27 from the backlog entry the-pin-check-reads-no-cache-key, by the
     maintainer's triage of that day, without a spec. The review of ticket 04 of the revision of
     2026-12-23 found it (finding 5). The maintainer dropped the entry's `Drafted:` line at that
     triage: no draft exists, and the entry is the project's own. -->

## What to build

The cargo cache in `.github/workflows/checks.yml` carries `deny-0.22.3` and `mutants-27.1.0` by
hand in its `key:` and its `restore-keys:`, and `.github/scripts/check-pins.sh` reads neither. A
raise of a pin that changes the two install lines and forgets the key restores the old binary:
`command -v cargo-mutants` (or `cargo-deny`) succeeds, and CI runs the old version while the pin
check passes.

The session makes the pin check compare each version in the cache key, and each in its
`restore-keys:`, with the version the install line of CI pins, and fail where one differs or
where the key names no version. Building the key from the installed versions is not open, since
the cache is restored before the tools are installed. The header of `check-pins.sh` lists the new
comparison beside the four it names. The workflow itself does not change.

The *Enforcement* of OPS-dev-container-with-nuc, OPS-mutants-as-declared-sensor,
OPS-rust-toolchain-gated-by-nuc, and SEC-secret-scan-as-declared-check each say what
`check-pins.sh` fails on, and none will name the new comparison. That gap changes no ADR. The
session files it as a backlog entry (NUC-large-work-is-planned §6), which names the four ADRs.

## Acceptance criteria

- [ ] Given the tree as it is, when `.github/scripts/check-pins.sh` runs, then it passes.
- [ ] Given a copy whose `key:` names `deny-0.0.1` while the install lines pin another version,
  when the pin check runs, then it fails with exit code 1 and names cargo-deny and the cache key.
- [ ] Given a copy whose `key:` names `mutants-0.0.1`, when the pin check runs, then it fails with
  exit code 1 and names cargo-mutants and the cache key.
- [ ] Given a copy whose `restore-keys:` alone names another version of either tool, when the pin
  check runs, then it fails with exit code 1.
- [ ] Given a copy whose cache key names no version of a tool, when the pin check runs, then it
  fails with exit code 1, since a check that reads nothing passes on anything.
- [ ] Given `.github/scripts/test-check-pins.sh`, when it runs, then it holds a case for each of
  criteria 2 to 5, every existing case passes unchanged, and `nuc gate` lists "Pin check" and
  "Pin check self-test" among the passed labels.
- [ ] Given the change, when `git diff --stat <base>` runs, then it lists
  `.github/scripts/check-pins.sh`, `.github/scripts/test-check-pins.sh`, the new backlog entry,
  and the deletion of this file, and nothing else.
- [ ] Given `docs/backlog/` after the change, when it is read, then it holds an entry that names
  the *Enforcement* of the four ADRs above as silent on the comparison of the cache key.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass.

## Read first

- Touches: `.github/scripts/check-pins.sh`, `.github/scripts/test-check-pins.sh`, and one new
  entry under `docs/backlog/`.
- Read only: the `key:` and `restore-keys:` of the cargo cache in `.github/workflows/checks.yml`,
  and its install lines of cargo-deny and cargo-mutants.
- The ADRs that bind the paths, by `nuc sense binding-adrs --sections` with a `--path` for each.
  OPS-dev-container-with-nuc, OPS-mutants-as-declared-sensor, OPS-rust-toolchain-gated-by-nuc,
  and SEC-secret-scan-as-declared-check name `check-pins.sh`; NUC-checks-run-by-nuc and
  NUC-host-is-an-adapter name `.github/scripts/*.sh` with its self-test.
- The golden path: the comparisons `same` and `first` of `check-pins.sh`, and the cases
  `copy`, `change`, and `fails` of `test-check-pins.sh`.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- The pin check on the tree decides criterion 1, and the cases of the self-test criteria 2 to 5.
  The self-test and the labels of `nuc gate` decide criterion 6, `git diff --stat` criterion 7,
  a reading of the backlog criterion 8, and the gate criterion 9.
- The scope is one check script, its self-test, and one backlog entry. A wrong result costs one
  revert.
- It touches nothing DEV-agent-harness-of-three keeps with the maintainer: no ADR and no
  `docs/SPECIFICATION.md` (DEV-agent-harness-of-three §1), and no code that stores, encrypts,
  decrypts, assigns, or hands out credentials (DEV-agent-harness-of-three §11). It counts as one
  ticket under the cap of three (DEV-agent-harness-of-three §9).
- A wrong result shows as a red self-test or pin check, an existing case that changed, or a
  changed workflow. The revert undoes it. The new cases, each failing on a key that differs, and
  the pass on the tree prove it right.
- Stop: the session writes what it found here and hands off where the workflow or a clause of an
  ADR would have to change, beyond the gap the backlog entry records, where an existing case of
  the self-test would change, or where the checks stay red after three attempts.
