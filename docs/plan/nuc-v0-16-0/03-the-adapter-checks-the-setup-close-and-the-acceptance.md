# Ticket: The adapter runs GitHub's checks, the setup closes, and the maintainer accepts

<!-- Cut from docs/plan/nuc-v0-16-0/spec.md on 2026-12-26. The maintainer answered M2 a, M3 a,
     M4 a, and M8 a of step 2.1 on 2026-12-26. -->

## What to build

The project's scripts that read GitHub's files run from the host's adapter as declared checks, the
template setup is closed, and the five successors of ticket 01 are in force. The take-up branch is
then ready for its one pull request. The session first rebases the ticket branch, which
`claim.sh` creates from `main`, onto `feat/nuc-v0-16-0`, on the maintainer's instruction
(NUC-main-only-via-pr §2).

1. **The adapter's checks (M2 a).** `scripts/host/github/check-action-refs.sh`,
   `scripts/host/github/check-pins.sh`, and their self-tests move to `.github/scripts/`, and
   `scripts/host/` goes.
   - `check-action-refs.sh` calls `nuc sense action-refs --require major-tag` in place of the
     template's removed sensor. Its self-test builds its workflow with `nuc gate --ci` and needs
     `nuc` on the PATH.
   - Four `[[check]]` tables of the project's run the two checks and their two self-tests. The
     project's ShellCheck table names the four scripts.
   - Every path that names the old place moves, outside `docs/adr/`.
2. **The close of the setup (M3 a)**, once `nuc gate` passes:
   `.agents/skills/setup-project/setup.sh --close`, then `.github/scripts/setup.sh --close`,
   each on the maintainer's instruction, since each changes the repository
   (`NUC-checks-run-by-nuc §5`). They remove `TEMPLATE-SETUP.md`, the README's notes, the row in
   CONTRIBUTING's layout, the three `Setup ` tables, the skill and its pointer, and the issue
   template for template findings. The session reads what each prints.
3. **The settings sensor (M8 a)**, once, on the maintainer's instruction:
   `.github/scripts/sensor-repo-settings.sh` reads the repository's settings through `gh`. Its
   report goes into the hand-off. Nothing changes on GitHub.
4. **The acceptance, the maintainer's.**
   - Before the flip, the code span that cites `NUC-checks-run-by-nuc §4` in the successor of
     OPS-mutants-on-the-diff, OPS-mutants-as-declared-sensor, becomes a link, in a commit of ADRs
     only.
   - On the maintainer's word that the five successors are accepted, the session first moves the
     citations of the five predecessors by the steps of section 5 of the `propose-adr` skill:
     the map under `.scratch/` from the `Supersedes:` fields,
     `.agents/skills/normalize/remap.sh --check`, then the apply, the width, and the comparison.
     A line of the spec of this plan that names a predecessor as history names its successor
     beside it.
   - The maintainer then flips the five successors to 🟢 accepted and each predecessor to
     ⚪ superseded by its successor, in the next commit, of the ten status lines and their index
     rows only (NUC-decisions-are-proposed-then-accepted §5). The flip cannot come first: the
     pre-commit hook runs the docs rules on the working tree, and they fail each citation of a
     superseded ADR outside `docs/adr/`. Between the two commits only `traceability/coverage`
     is red, which no commit hook runs.
   - After the flip, `nuc check` decides the citations left, as step 5 of that section says.
   - Each commit that moves citations carries its map in its body, under a line `ADR map:` alone.
5. **The backlog.**
   - A new entry, in a commit of its own: the *Enforcement* of DEV-agent-harness-of-three names
     the frontier sensor by its removed path, where `nuc sense plan-frontier` stands now, for the
     next normalization.
   - The entries that name a removed template script name nuc's command or the runner of v0.14.3
     in words. The entry on the tests-kept sensor names nuc's port and nuc-tools as where its
     finding goes. The maintainer says whether the entries on the runner stopped by TERM and on
     the setup self-test go as moot, and the session deletes each one the maintainer names.
6. **The cost of the gate.** The session times one `nuc gate` at the head of the branch, and one
   run of the runner of v0.14.3 on `origin/main` in a throwaway worktree. Both figures go into the
   *Demo* line of the hand-off. Where the gate takes more than one and a half times the runner, a
   backlog entry names the three slowest declared checks by their labels.

## Acceptance criteria

The base is `feat/nuc-v0-16-0` once ticket 02 is on it. `<old>` is the five predecessors.

- [ ] Given the head, when `git ls-files scripts/host .github/scripts` runs, then it lists no path
      under `scripts/host/`, and it lists `.github/scripts/check-action-refs.sh`,
      `.github/scripts/check-pins.sh`, and their two `test-` self-tests.
- [ ] Given the head, when for each of those four paths `grep -qF "\"<path>\"" nuc.toml` runs, then
      each succeeds, and each holds mode 100755 by `git ls-files -s`.
- [ ] Given the head, when `git grep -n 'nuc sense action-refs --require major-tag'
      .github/scripts/check-action-refs.sh` runs, then it finds a line, and
      `git grep -n 'scripts/host/' -- . ':!docs/adr/' ':!docs/budget.txt'` prints nothing.
- [ ] Given the head, when `git ls-files TEMPLATE-SETUP.md .agents/skills/setup-project
      .claude/skills/setup-project .github/ISSUE_TEMPLATE/template-finding.md
      .github/scripts/setup.sh .github/scripts/test-setup.sh` runs and `grep -c 'label = "Setup '
      nuc.toml` counts, then the first prints nothing and the second counts 0.
- [ ] Given the head, when `git diff refs/template/v0.16.0 HEAD -- 'docs/adr/NUC-*.md'
      docs/adr/NUC.blobs docs/adr/template.md docs/budget.txt AGENTS.md .githooks/
      .github/scripts/sensor-repo-settings.sh .github/scripts/test-sensor-repo-settings.sh
      .gitattributes .editorconfig ':(exclude).agents/skills/setup-project' .agents/` runs, then it
      prints nothing.
- [ ] Given `nuc.toml`, when `git show refs/template/v0.16.0:nuc.toml | awk 'BEGIN{RS=""}
      /^\[\[check\]\]/ && !/label = "Setup /' | grep -vxFf nuc.toml` runs, then it prints nothing,
      and the rules list equals the template's as in ticket 02.
- [ ] Given the acceptance, when `grep -h '^- \*\*Status:\*\*' <old>` runs, then it prints five
      lines `⚪ superseded by <successor>`, and on the five successors five lines `🟢 accepted`.
- [ ] Given the commit of the flip, when `git show --format= --name-only <flip>` runs, then it
      lists the ten ADR files and `docs/adr/README.md` only. When
      `git show --format= -U0 <flip> -- <old> <new> | grep -E '^[-+]' | grep -vE '^(---|\+\+\+) '`
      runs, then each line it prints holds `**Status:**`.
- [ ] Given the head, when
      `git grep -nE '(^|[^A-Za-z0-9-])(<old, joined by |>)([^A-Za-z0-9-]|$)'` runs with the
      pathspec `-- . ':!docs/adr/'`, then each line it prints also names the successor of the one
      it names.
- [ ] Given each commit that moves citations, when `git log -1 --format=%B <commit>` runs, then it
      holds a line that reads `ADR map:` alone, followed by the map's lines.
- [ ] Given the head, when `git grep -nE 'scripts/(check-all|check-docs|sensor-[a-z-]+)\.sh' --
      docs/backlog/` runs, then it prints nothing, and `git grep -ln 'nuc sense plan-frontier' --
      docs/backlog/` lists the new entry on DEV-agent-harness-of-three.
- [ ] Given the branch, when `git diff --stat feat/nuc-v0-16-0...HEAD -- docs/SPECIFICATION.md`
      runs, then it prints nothing, and each line that `git diff -U0 feat/nuc-v0-16-0...HEAD --
      crates/ | grep -E '^[-+]' | grep -vE '^(---|\+\+\+) '` prints names a predecessor or its
      successor, or is the rest of a comment line split for the width.
- [ ] Given the hand-off commit, when `git log -1 --format=%B` runs, then its *Demo* line names
      the seconds of `nuc gate` at the head and of the runner on `origin/main`, and its *Checks*
      line names the report of the settings sensor.
- [ ] Given the head, when `nuc check` and `nuc gate` run, then both pass.

## Read first

- Touches: `scripts/host/github/`, `.github/scripts/`, `nuc.toml`, `README.md`,
  `CONTRIBUTING.md`, `TEMPLATE-SETUP.md`, `.agents/skills/setup-project/`,
  `.claude/skills/setup-project`, `.github/ISSUE_TEMPLATE/`, the five successors and the five
  predecessors under `docs/adr/`, `docs/adr/README.md`, `docs/backlog/`, every file that cites a
  predecessor.
- The spec of this plan, *Implementation decisions*.
- `.agents/skills/propose-adr/SKILL.md`, section 5; `.agents/skills/normalize/SKILL.md`, sections
  6 and 7; the header of `.agents/skills/normalize/remap.sh`.
- The headers of `.agents/skills/setup-project/setup.sh` and `.github/scripts/setup.sh`.
- `docs/adr/NUC-checks-run-by-nuc.md`, clauses 2, 5, and 6; `docs/adr/NUC-host-is-an-adapter.md`,
  clause 2.
- The golden path: the template's table of the settings sensor's self-test in `nuc.toml`.
- The seam: `nuc gate`, and the self-tests of the two moved checks through their tables.

## Blocked by

- docs/plan/nuc-v0-16-0/01-five-successors-restate-what-the-runner-decided.md
- docs/plan/nuc-v0-16-0/02-the-tree-takes-up-v0-16-0-and-nuc-gate-passes.md

## Mode

with the human. The conditions of NUC-large-work-is-planned §10, DEV-agent-harness-of-three §1,
and DEV-agent-harness-of-three §11, each answered:

- A command or a search decides each criterion, and the gate decides the last.
- The scope is the adapter's scripts, the setup's files, the record's headers and citations, and
  the backlog. A wrong result costs one revert of the branch.
- The acceptance changes ten ADR statuses. Only the
  maintainer changes a status (DEV-agent-harness-of-three §1). The two closes and the settings
  sensor run on the maintainer's instruction. So it cannot run unattended. It counts as one ticket
  under the cap of three (DEV-agent-harness-of-three §9); tickets 01 and 02 are closed by then.
- It stores, encrypts, decrypts, assigns, and hands out no credential. Under `crates/` it
  moves only the citations of the five predecessors, in comments and `Verifies:` markers
  (DEV-agent-harness-of-three §11).
- A wrong result shows as a red `nuc gate`, a citation the docs rules fail, or a diff against the
  tag. The revert undoes it. The criteria and the gate prove it right.
- Stops:
  - before each close and before the settings sensor: the session asks for the instruction;
  - a close prints a file it removes under `docs/plan/` or `docs/backlog/`: the session restores
    it and asks the maintainer;
  - before the citations move: the maintainer has said that the five successors are accepted,
    else the session waits; the session changes no status line;
  - `remap.sh --check` lists a move into `docs/SPECIFICATION.md` or a file it leaves: the session
    hands each to the maintainer;
  - `remap.sh --check` lists a move under `crates/` on a line that is neither a comment nor a
    `Verifies:` marker: the session hands it to the maintainer;
  - `nuc gate` still red after three attempts at one cause.
