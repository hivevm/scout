# Ticket: nuc 0.16.1 holds the own scripts to the two shell rules

<!-- Filed on 2026-12-28 from the backlog entry
     the-own-scripts-keep-no-rule-against-sed-i-or-a-pipe-into-grep-q, by the maintainer's triage
     of that day (point 2, Q1 (a)), without a spec. The design revision of 2026-12-27 found it. The
     line numbers stand here as on c6b5a26. -->

## What to build

Before template release v0.15.0, the template's shell lint held every tracked shell script of this
project to two text rules beside ShellCheck:

- no GNU `sed -i`, which BSD `sed` reads as taking a suffix;
- no pipe into `grep -q` under `pipefail`, which fails as no match when the producer dies of
  SIGPIPE, and only under load.

The take-up of v0.16.0 removed the lint with the template's scripts, and nuc 0.15.0 carries
neither rule, so nothing holds the project's own scripts to them now. hivevm/nuc-tools#218 asked
nuc to port both, and was closed as completed on 2026-12-28: nuc 0.16.1 ships `shell/sed-in-place`
and `shell/grep-q-pipefail`, off until `nuc.toml` names them (the release notes of v0.16.1).
`nuc.toml` still reads `minimum = "0.15.0"` (`:4`), and nuc 0.15.0 is installed.

The maintainer decided on 2026-12-28 (Q1 (a)) that this take-up is its own reviewed change. The
session takes up nuc 0.16.1 and names the two rules:

- **The release.** The session installs nuc 0.16.1 by the way NUC-hooks-run-nuc §4 names, the
  Feature of the Dev Container, and updates the lock of that Feature in
  `.devcontainer/devcontainer-lock.json` where the Feature's release carries nuc 0.16.1, as
  `devcontainer/lock` asks. The CI job installs nuc by the Action `hivevm/nuc-tools@v0`, which
  takes the latest release, so its workflow does not change.
- **The minimum.** `minimum` in `nuc.toml` reads `"0.16.1"`, and its comment (`:1-3`) stays true.
- **The rules.** `rules` in `nuc.toml` names `shell/sed-in-place` and `shell/grep-q-pipefail`.
- **The proof.** `nuc check` and `nuc gate` pass with both rules on. A line of `sed -i`, and one
  that pipes into `grep -q` under `pipefail`, each added by hand to a script and reverted, fail
  `nuc check` with the key of its rule.

The minor 0.16 raises the floor to template v0.16.0, refuses a dirty working tree on a push where
its checks would run, and adds what the release notes of v0.16.0 and v0.16.1 list. The session
reads both before the take-up and runs the gate first. A rule of nuc 0.16.1 that fails on a script
is fixed in that script where the fix stays inside it.

## Acceptance criteria

- [ ] Given the session, when `nuc --version` runs, then it prints 0.16.1 or a later 0.16 release.
- [ ] Given the change, when `git grep -n -E '^minimum = "0\.16\.1"$' -- nuc.toml` runs, then it
  prints one line; and `git grep -n -e '"shell/sed-in-place"' -e '"shell/grep-q-pipefail"' --
  nuc.toml` prints two lines.
- [ ] Given a line `sed -i 's/a/b/' x` added by hand to a script under `scripts/`, when
  `nuc check` runs, then it fails with the key of `shell/sed-in-place`; and the line is reverted.
- [ ] Given a line `printf 'a\n' | grep -q a` added by hand to a script under `scripts/` that sets
  `pipefail`, when `nuc check` runs, then it fails with the key of `shell/grep-q-pipefail`; and the
  line is reverted.
- [ ] Given the change, when `nuc check` and `nuc gate` run with nuc 0.16.1, then both pass.
- [ ] Given the change, when `git diff --stat <base>` runs, then it lists `nuc.toml`, at most
  `.devcontainer/devcontainer-lock.json` and scripts under `scripts/` and `.github/scripts/` whose
  fix stays inside them, and the deletion of this file, and nothing else.

## Read first

- Touches: `nuc.toml`, `minimum` and its comment (`:1-4`) and `rules` (`:5-56`);
  `.devcontainer/devcontainer-lock.json`, the lock of `ghcr.io/hivevm/features/nuc:0`; a script
  under `scripts/` or `.github/scripts/` only where a rule fails on it.
- Read only: the release notes of nuc-tools v0.16.0 and v0.16.1 (`gh release view -R
  hivevm/nuc-tools`); hivevm/nuc-tools#218; `nuc explain shell/sed-in-place` and
  `nuc explain shell/grep-q-pipefail`; `.devcontainer/devcontainer.json`, the Feature of nuc; the
  step that installs nuc in `.github/workflows/checks.yml` (`:87-90`).
- The ADRs that bind the paths, by `nuc sense binding-adrs --sections` with a `--path` for each:
  NUC-hooks-run-nuc §3 for `nuc.toml` and NUC-hooks-run-nuc §4 for the installation;
  OPS-dev-container-with-nuc and NUC-container-hides-host-daemon §3 for the Feature and its lock;
  NUC-checks-run-by-nuc for the checks. Their *Latitude* first: the take-up changes no clause.
- The golden path: the take-up of nuc 0.15.0 with template v0.16.0, the spec nuc-v0-16-0 in the
  history (ticket 02, decision C, which left the two rules out).
- The seam: `nuc check` and `nuc gate`, with a line added by hand and reverted for each rule.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- `nuc --version` decides criterion 1, `git grep` criterion 2, `nuc check` on the lines added by
  hand criteria 3 and 4, the gate criterion 5, and `git diff --stat` criterion 6.
- The scope is the pin of nuc, its lock, and the list of its rules. A wrong result costs one
  revert, and the Dev Container and CI install the release the lock and the Action name. The
  installed binary is shared by every worktree of the Dev Container and outlasts the revert. nuc
  0.16.1 keeps the floor at template v0.16.0 and runs a tree whose `minimum` is 0.15.0, so the
  other worktrees keep working; installing 0.15.0 again undoes it.
- It touches nothing DEV-agent-harness-of-three keeps with the maintainer: no ADR and no
  `docs/SPECIFICATION.md` (DEV-agent-harness-of-three §1), and no code that stores, encrypts,
  decrypts, assigns, or hands out credentials (DEV-agent-harness-of-three §11). It counts as one
  ticket under the cap of three (DEV-agent-harness-of-three §9).
- A wrong result shows as a red gate, a rule that does not fail on its line added by hand, a
  `minimum` above the release installed, a lock that `devcontainer/lock` refuses, or a change
  outside the named files. The revert undoes it. The two failing checks on the added lines and the
  green gate under nuc 0.16.1 prove it right.
- Stop, as the maintainer's decision names it: the session writes what it found here and hands off
  where nuc 0.16.1 cannot be installed in the session, or where a rule fails on a file whose fix
  needs more than the script itself. It also hands off where the take-up would change a clause of an
  ADR, or where the checks stay red after three attempts.
