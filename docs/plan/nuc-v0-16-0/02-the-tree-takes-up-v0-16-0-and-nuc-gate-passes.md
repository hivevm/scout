# Ticket: The tree takes up v0.16.0, and nuc gate passes with every own check

<!-- Cut from docs/plan/nuc-v0-16-0/spec.md on 2026-12-26. The tracer bullet of the take-up. The
     maintainer answered M5 a, M6 a, M7 a, M9, and M10 a of step 2.1 on 2026-12-26. -->

## What to build

The tree stands on template release v0.16.0, and `nuc gate` of nuc 0.13.0 runs the list nuc
carries and each check, sensor, and self-test of the project's own directly under `scripts/`
as a `[[check]]` table. The four scripts of the project's own under `scripts/host/github/`
stay untouched and run nowhere until ticket 03 moves and declares them; the hand-off names
that. It follows section 7 of the normalize skill and the notes of v0.14.4, v0.14.5, v0.15.0,
and v0.16.0, by the map in the notes of v0.16.0.

1. **The pin commit**, the first commit of `feat/nuc-v0-16-0`. It moves the entry
   `ghcr.io/hivevm/features/nuc:0` of `.devcontainer/devcontainer-lock.json` to version `0.13.0`,
   with `resolved` and `integrity` at
   `sha256:c4daa89ae2e4e2268fe33061526eef778a7bec9ef247dab715406807692b1202`, and nothing else.
   The `minimum` of `nuc.toml` moves with the upgrade in step 3, not here: a minimum above the
   installed nuc 0.10.0 makes every hook refuse with `config/toml:old` until the rebuild. The pin
   commit leaves the tree on v0.14.3, green under `scripts/check-all.sh`.
2. **The rebuild, by the maintainer.** The pin commit is reviewed alone. On the maintainer's
   instruction it goes onto `feat/nuc-v0-16-0`, and the session stops. Before the stop it
   copies `/tmp/nuc-dry-upgrade.out` and `/tmp/nuc-dry-check.out` to `.scratch/` of the primary
   checkout, since a rebuild discards `/tmp`. The maintainer rebuilds only while no session
   runs: ticket 01 stands at one of its stops with its work committed. The maintainer checks
   `feat/nuc-v0-16-0` out in `/workspaces/scout`, so no other worktree may hold it then, and
   rebuilds the Dev Container once. The session resumes once `nuc --version` prints 0.13.0.
3. **The upgrade**, on the ticket branch, which the session first rebases onto
   `feat/nuc-v0-16-0` on the maintainer's instruction (NUC-main-only-via-pr §2):
   `nuc upgrade v0.16.0` with `refs/template/v0.15.0` and `refs/template/v0.16.0` fetched as
   normalize section 7 step 2 says. The dry run of step 2.1 wrote 64 files, deleted
   72, and listed 15 for a hand merge.
   - The copy of the base is a commit of ADRs only: the `NUC-` files, `docs/adr/NUC.blobs`,
     `docs/adr/template.md`, and the template's part of the ADR index. `NUC-checks-are-bash`
     comes as the template's, superseded by `NUC-checks-run-by-nuc`. No project ADR changes.
   - The 15 hand merges: `.devcontainer/devcontainer-lock.json`, `.github/workflows/checks.yml`,
     `CONTRIBUTING.md`, `README.md`, `SECURITY.md`, `TEMPLATE-SETUP.md`, `docs/ARCHITECTURE.md`,
     `docs/CONVENTIONS.md`, `docs/adr/README.md`, the four template scripts the project changed
     (`scripts/sensor-tests-kept.sh` and its self-test, `scripts/test-check-all.sh`,
     `scripts/test-template-setup.sh`), which go, the backlog entry the upgrade lists, and the
     `run` line of the mutants sensor that it does not move.
   - The template's `docs/plan/v0-16-0-checks-run-by-nuc/`,
     `docs/backlog/another-host-fails-the-gate.md`, and
     `docs/backlog/checks-as-declarative-rules.md` are deleted.
   - The `Template release` line of the README names v0.16.0 (normalize section 7 step 4).
4. **`nuc.toml`.** The template's `minimum`, `rules`, and tables, verbatim, its three `Setup `
   tables among them until ticket 03. `not_gates = [".github/workflows/fuzz.yml"]` above the
   first table. Below the template's tables, the project's own: the 10 the upgrade moved, a table
   that runs `scripts/report-mutants.sh`, and a ShellCheck table over the project's scripts
   directly under `scripts/` and `scripts/lib/`. Their comment carries what the runner's
   comments said, citing NUC-documents-are-fixed §5 and `NUC-checks-run-by-nuc §5`. No table
   declares `scripts/load-test.sh`, which runs on instruction.
5. **The CI gate step** becomes `run: nuc gate --verbose --ci "$INTO" "$BASE" "$HEAD_SHA"`. Its
   `env:` stays and reaches the checks. The header is merged by hand.
6. **The own scripts kept running.**
   - `scripts/sensor-mutants.sh` becomes `scripts/report-mutants.sh`, and
     `scripts/sensor-private-values.sh` becomes `scripts/report-private-values.sh`. Their
     self-tests become `scripts/test-report-*.sh` and cite `NUC-checks-run-by-nuc`. Every path that
     names them moves: the README, the comments of `checks.yml` and `devcontainer.json`,
     `.cargo/mutants.toml`, `CONTRIBUTING.md`.
   - The mutants report reads the base the gate step hands it in `$BASE`, where it is set. Its
     self-test greps the CI step for `nuc gate --ci`.
   - The self-test of the private values asserts the table of `nuc.toml` in place of the runner's
     line.
   - Own scripts source `.agents/lib/bash.sh` and `.agents/lib/root.sh`. Copies of the v0.14.3
     `git.sh`, `rules.sh`, and `selftest.sh` stay under `scripts/lib/` for the scripts that source
     them.
   - Each citation of `NUC-checks-are-bash` outside `docs/adr/` moves by the map. The comment of
     `scripts/load-test.sh` cites the *Latitude* of `NUC-checks-run-by-nuc` and says that no table
     declares it.
7. **The neighbours tickets.** Their criteria and stops name `nuc gate` for `scripts/check-all.sh`,
   `nuc check` for `scripts/check-docs.sh`, and `nuc sense <name>` for each sensor script. The
   session confirms each name by `nuc explain` or `nuc sense --help` before writing it.

The project's own cut of the tests-kept sensor goes with `scripts/sensor-tests-kept.sh`, and this
ticket does not keep it alive (spec, *Implementation decisions*). Its false reports on a deleted
ticket file are expected on this branch.

**What may run in parallel to ticket 01.** Step 1 at once; step 2 once ticket 01 stands at a
stop. Steps 3 to 7 are prepared on the ticket branch beside ticket 01, and only their
integration on `feat/nuc-v0-16-0` waits for the maintainer's reading. After the rebuild, nothing
past the pin commit is rebased onto `feat/nuc-v0-16-0` before ticket 01's file is gone from it,
which waits for that reading. So ticket 01 is no blocker of the start: the pin commit waits for
nothing, the rebuild only for a stop of ticket 01, and the stops of *Mode* hold the integration.

## Acceptance criteria

The base is `feat/nuc-v0-16-0` once ticket 01 is on it.

- [ ] Given the pin commit, when `git show --name-only --format= <pin>` runs, then it lists only
      `.devcontainer/devcontainer-lock.json`, and `grep -c c4daa89ae2e4e2268fe33061526eef778a7bec9`
      on that file at the pin commit counts 2. `scripts/check-all.sh` passes on it.
- [ ] Given the rebuilt Dev Container, when `nuc --version` runs, then it prints 0.13.0.
- [ ] Given the head, when `git diff refs/template/v0.16.0 HEAD -- 'docs/adr/NUC-*.md'
      docs/adr/NUC.blobs docs/adr/template.md docs/budget.txt AGENTS.md .agents/ .githooks/
      .github/scripts/sensor-repo-settings.sh .github/scripts/test-sensor-repo-settings.sh
      .github/scripts/setup.sh .github/scripts/test-setup.sh .gitattributes .editorconfig
      .github/ISSUE_TEMPLATE/template-finding.md` runs, then it prints nothing.
- [ ] Given `nuc.toml`, when `diff <(git show refs/template/v0.16.0:nuc.toml | sed -n
      '/^rules = \[/,/^\]/p') <(sed -n '/^rules = \[/,/^\]/p' nuc.toml)` and
      `git show refs/template/v0.16.0:nuc.toml | awk 'BEGIN{RS=""} /^\[\[check\]\]/' |
      grep -vxFf nuc.toml` run, then both print nothing, and `grep -c` counts 1 for
      `^minimum = "0.13.0"` and for `^not_gates = \[".github/workflows/fuzz.yml"\]`.
- [ ] Given the head, when for each path of `git ls-files 'scripts/check-*.sh'
      'scripts/report-*.sh' 'scripts/test-*.sh'` the command `grep -qF "\"<path>\"" nuc.toml`
      runs, then each succeeds, and `grep -cF '"scripts/load-test.sh"' nuc.toml` counts 0.
- [ ] Given the head, when `git ls-files scripts/check-all.sh scripts/check-docs.sh
      scripts/sensor-tests-kept.sh scripts/sensor-mutants.sh scripts/sensor-private-values.sh
      docs/plan/v0-16-0-checks-run-by-nuc docs/backlog/another-host-fails-the-gate.md
      docs/backlog/checks-as-declarative-rules.md` runs, then it prints nothing, and
      `git ls-files 'scripts/*report-*.sh'` lists four files.
- [ ] Given the head, when
      `git grep -nE 'NUC-checks-are-bash|check-all\.sh|sensor-(mutants|private-values)'`
      runs with the pathspec `-- . ':!docs/adr/' ':!docs/backlog/' ':!docs/budget.txt'
      ':!.agents/' ':!.githooks/' ':!docs/plan/nuc-v0-16-0/' ':!scripts/host/'`, then it prints
      nothing. The excluded files are the record, the backlog, which ticket 03 rewords, the
      template's own copies, this plan, which names the old names as history, and the host
      scripts, which ticket 03 moves.
- [ ] Given the CI workflow, when `grep -cF 'run: nuc gate --verbose --ci "$INTO" "$BASE"
      "$HEAD_SHA"' .github/workflows/checks.yml` runs, then it counts 1.
- [ ] Given the head, when `grep -n 'Template release:\*\* v0.16.0' README.md` runs, then it
      finds one line.
- [ ] Given the head, when `git grep -nE 'scripts/(check-docs|sensor-[a-z-]+)\.sh' --
      docs/plan/neighbours-meet-their-device/` runs, then it prints nothing.
- [ ] Given the branch, when for each commit `c` of `git rev-list feat/nuc-v0-16-0..HEAD` the
      command `git diff-tree --no-commit-id --name-only -r c` runs, then no commit lists a path
      under `docs/adr/` beside a path outside it, and `git diff --name-only
      feat/nuc-v0-16-0...HEAD -- docs/adr/ |
      grep -vE '^docs/adr/(NUC-|NUC\.blobs$|README\.md$|template\.md$)'` prints nothing.
- [ ] Given the branch, when `git diff --stat feat/nuc-v0-16-0...HEAD -- crates/
      docs/SPECIFICATION.md` runs, then it prints nothing.
- [ ] Given the head, when `nuc check` and `nuc gate` run, then both pass. Each self-test of an own
      script directly under `scripts/` that passed under the runner passes under `nuc gate`, by
      its label in `nuc gate --verbose`.

## Read first

- Touches: `.devcontainer/devcontainer-lock.json`, `.devcontainer/devcontainer.json` (a comment),
  `nuc.toml`, `.github/workflows/checks.yml`, `.github/workflows/fuzz.yml`,
  `.cargo/mutants.toml`, `README.md`, `CONTRIBUTING.md`, `SECURITY.md`, `TEMPLATE-SETUP.md`,
  `docs/ARCHITECTURE.md`, `docs/CONVENTIONS.md`, `docs/adr/README.md`, `docs/adr/NUC-*.md`,
  `AGENTS.md`, `.agents/`, `.githooks/`, `scripts/`, `scripts/fixtures/`,
  `docs/plan/neighbours-meet-their-device/`.
- `.scratch/nuc-questions.md` whole, where it is present: the citations and the own checks; the
  map is in the notes.
- `.agents/skills/normalize/SKILL.md`, sections 1 and 7.
- `git show refs/template/v0.16.0:docs/adr/NUC-checks-run-by-nuc.md` and `:nuc.toml`; the release
  notes of v0.14.4 to v0.16.0, read by `git cat-file tag refs/template/<tag>`.
- The five successors of ticket 01, which bind this work as proposed ADRs, once ticket 01 has
  committed them.
- `docs/CONVENTIONS.md`, the conventions on scripts and self-tests.
- The golden path: the dry run of step 2.1 and its output, copied to `.scratch/` of the primary
  checkout in step 2.
- The seam: `nuc gate`, and each self-test through its table.

## Blocked by

- None (can start immediately)

## Mode

with the human. The conditions of NUC-large-work-is-planned §10, DEV-agent-harness-of-three §1,
and DEV-agent-harness-of-three §11, each answered:

- A command or a search decides each criterion, and the gate decides the last. The self-tests of
  the own scripts are the tests.
- The scope is wide but isolated on the ticket branch, and a wrong result costs one revert of the
  branch. It is long and may need more than one session; each session leaves its state in this
  ticket.
- It copies the `NUC-` ADRs of v0.16.0, which flips the status of `NUC-checks-are-bash` and changes
  accepted ADRs of the template. The maintainer decided the take-up (M1 to M11), and the diff of
  the third criterion decides the copy, but DEV-agent-harness-of-three §1 keeps every ADR with the
  maintainer. The rebuild is the maintainer's. So it cannot run unattended. It changes no project
  ADR. It counts as one ticket under the cap of three (DEV-agent-harness-of-three §9), beside
  ticket 01. No neighbours ticket is claimed while it runs (M10 a).
- It stores, encrypts, decrypts, assigns, and hands out no credential, and `crates/` stays as it
  is (DEV-agent-harness-of-three §11).
- A wrong result shows as a red `nuc gate`, a self-test that no longer runs, or a diff against
  the tag. The revert of the branch undoes it. The criteria and the gate prove it right.
- Stops:
  - after the pin commit is reviewed and on `feat/nuc-v0-16-0`: the session hands off for the
    rebuild and resumes only once `nuc --version` prints 0.13.0;
  - before anything past the pin commit is rebased onto `feat/nuc-v0-16-0`: ticket 01's file is
    gone from it, which `git ls-tree --name-only feat/nuc-v0-16-0 docs/plan/nuc-v0-16-0/ |
    grep /01-` decides by printing nothing, else the session waits;
  - the upgrade writes, deletes, or lists other counts than 64, 72, and 15: the session compares
    with the dry run and asks the maintainer;
  - a fix needs a project ADR, the specification, or a file under `crates/` changed;
  - a self-test of an own script has to change an assertion beyond the runner's names it reads;
  - `nuc gate` still red after three attempts at one cause.
