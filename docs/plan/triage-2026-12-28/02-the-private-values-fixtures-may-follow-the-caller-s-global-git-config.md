# Ticket: The private values fixtures may follow the caller's global git config

<!-- Filed on 2026-12-28 from the backlog entry
     the-private-values-fixtures-may-follow-the-caller-s-global-git-config, by the maintainer's
     triage of that day (point 8, a quick win), without a spec. The review of triage-2026-12-27c
     found it. The line numbers stand here as on c6b5a26. -->

## What to build

`scripts/test-report-private-values.sh` fixes the date, the object format, and the identity of its
fixture commits (`:30-54`). Its fixtures are still made by git under the caller's `HOME`, so git
reads the caller's global and system config. Such a config can add to a commit what the self-test
does not fix:

- A `commit.gpgSign` set to true signs each commit, so the hashes change, and the case of the
  constant hash (`:220-224`) fails on the caller's machine and passes in CI.
- With no key at hand, the same setting fails the first commit: the self-test stops with exit 2
  at its first fixture, and its message blames a row of the table.

The sensor itself already runs under a temporary `HOME` (`:188`, `:240`). The commits of `repo`
(`:56-67`) and of the steps (`:169-182`) do not. The session keeps the fixtures from the caller's
global and system config:

- **The pin.** The fixture commits run with git's global and system config left out, for
  example by `GIT_CONFIG_GLOBAL=/dev/null` and `GIT_CONFIG_NOSYSTEM=1`, or with the keys they depend
  on overridden. `.agents/lib/selftest.sh` already sets one value for every fixture by
  `GIT_CONFIG_COUNT` (`core.autocrlf`); the session keeps that value working.
- **A case that fails without it.** The self-test builds its fixtures under a `HOME` whose
  `.gitconfig` sets `commit.gpgSign` to true, with no key at hand, as a caller's config may. Without
  the pin, the self-test fails there; with it, every case passes.
- **The comment.** The comment above the fixed values (`:30-36`) names the caller's git config
  among what the self-test keeps out.

The sensor `scripts/report-private-values.sh` and the rows of the table
`scripts/fixtures/report-private-values.txt` do not change. `SCOUT_PRIVATE_VALUES` stays unset in
every case: no new case sets it, and the session does not set it. Every value is made up.

## Acceptance criteria

- [ ] Given a caller whose `HOME` holds a `.gitconfig` that sets `commit.gpgSign` to true, with no
  signing key at hand, when the self-test runs, then every case passes, the case of the constant
  hash among them.
- [ ] Given the self-test with the pin removed, when it runs under that `HOME`, then it fails: the
  run is seen to fail before the pin is added.
- [ ] Given a caller whose `HOME` holds no `.gitconfig`, when the self-test runs, then every case
  passes, with no row of the table changed.
- [ ] Given the change, when
  `git diff <base> -- scripts/test-report-private-values.sh | grep -n '^+.*SCOUT_PRIVATE_VALUES'`
  runs, then it prints nothing.
- [ ] Given the change, when `git diff --stat <base>` runs, then it lists
  `scripts/test-report-private-values.sh` and the deletion of this file, and nothing else.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass.

## Read first

- Touches: `scripts/test-report-private-values.sh`: the comment and the fixed values (`:30-45`),
  `commit_in` (`:47-54`), `repo` (`:56-67`), the steps that commit (`:169-182`), and the case of
  the constant hash (`:220-224`).
- Read only: `.agents/lib/selftest.sh`, its `GIT_CONFIG_COUNT` (`:30-32`); `git help config`,
  *ENVIRONMENT*, on `GIT_CONFIG_GLOBAL`, `GIT_CONFIG_NOSYSTEM`, and `GIT_CONFIG_COUNT`;
  `scripts/report-private-values.sh`, the range it names.
- The ADRs that bind the path, by `nuc sense binding-adrs --sections --path
  scripts/test-report-private-values.sh`. A fix of a self-test changes no clause of them.
- The golden path: ticket 03 of triage-2026-12-27c (5bcb225), the identity the fixtures are built
  under and the case of the constant hash.
- The seam: the self-test, its table by its rows and its own cases by `check`, run under a
  caller's `HOME`.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- The self-test decides criteria 1 and 3. The removal of criterion 2, made by hand and reverted,
  decides it. `git diff` decides criteria 4 and 5, and the gate criterion 6.
- The scope is one self-test. A wrong result costs one revert.
- It touches nothing DEV-agent-harness-of-three keeps with the maintainer: no ADR and no
  `docs/SPECIFICATION.md` (DEV-agent-harness-of-three §1), and no code that stores, encrypts,
  decrypts, assigns, or hands out credentials (DEV-agent-harness-of-three §11). The script is a
  sensor of the private values; the ticket changes only how its self-test builds commits. It
  counts as one ticket under the cap of three (DEV-agent-harness-of-three §9).
- A wrong result shows as a red self-test under the caller's `HOME`, a self-test that stays green
  with the pin removed, a changed row, a real value in a file, or a line outside the self-test. The
  revert undoes it. The green runs with and without the caller's config, and the red run without
  the pin, prove it right.
- Stop: the session writes what it found here and hands off where the fix would change the sensor
  or a row of the table; where `BASE` would have to change; where a case needs a real value, or
  `SCOUT_PRIVATE_VALUES` set in the session; or where the checks stay red after three attempts.
