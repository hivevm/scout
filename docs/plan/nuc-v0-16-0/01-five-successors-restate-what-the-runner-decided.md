# Ticket: Five successor ADRs restate what the runner decided, for the maintainer's reading

<!-- Cut from docs/plan/nuc-v0-16-0/spec.md on 2026-12-26. The maintainer answered M2 a and M4 a
     of step 2.1 on 2026-12-26: five successors, proposed here, accepted in ticket 03. -->

## What to build

Five proposed ADRs, each the successor of one accepted ADR of the project's that the runner of
v0.14.3 binds. Each restates its predecessor clause by clause and replaces only the runner's
mechanics and the paths that move. The maintainer reads them before ticket 02 removes the runner.
Where the *Context* or the *Alternatives* tell history, they name the runner of v0.14.3 in words.

- **Successor of OPS-rust-toolchain-with-fuzzing.** Clause 6: a `[[check]]` table of `nuc.toml`
  runs `scripts/check-build.sh`, in place of a `run` line of the runner. Clause 7: CI installs
  the toolchain before the step that runs `nuc gate --ci`. Clause 13: `not_gates` of `nuc.toml`
  names `.github/workflows/fuzz.yml`, in place of the `# Not a gate:` line. Its *Enforcement*
  names nuc's rule `github/check-lists` in place of the runner's discovery, and
  `.github/scripts/check-pins.sh` in place of the path under `scripts/host/github/`.
- **Successor of OPS-dev-container.** Clause 6: the CI job installs cargo-deny and the rest of
  its clause before the step that runs `nuc gate --ci`. Its *Enforcement* names nuc's rules
  `devcontainer/` in place of `scripts/check-devcontainer.sh`. Its *Applies to* and
  *Enforcement* name `.github/scripts/check-pins.sh`.
- **Successor of SEC-secret-scanning.** Clause 2: a `[[check]]` table runs
  `scripts/check-secrets.sh`. Its *Applies to* names `.github/scripts/check-pins.sh`.
- **Successor of OPS-mutants-on-the-diff.** The sensor is `scripts/report-mutants.sh`, which a
  `[[check]]` table runs, with its self-test `scripts/test-report-mutants.sh`. Its *Applies to*
  and *Enforcement* name `.github/scripts/check-pins.sh`. Its *Context* cites
  `NUC-checks-run-by-nuc §4` where the predecessor cites `NUC-checks-are-bash §4`.
- **Successor of SEC-action-references.** The check `.github/scripts/check-action-refs.sh` calls
  `nuc sense action-refs --require major-tag`, and a `[[check]]` table runs it with its self-test.

Each successor carries `Supersedes:` with its predecessor and the status 🟡 proposed. The ADR
index gains one row for each. No predecessor changes: the flip to superseded and the move of the
citations are the maintainer's, in ticket 03. Each successor names the paths of the v0.16.0 tree
in code spans, not as links, since those paths do not exist before ticket 02.

The identifiers are the maintainer's to choose. The session proposes them first and writes the
files under the names the maintainer picks. Proposals, which the session may better:

- `OPS-rust-toolchain-gated-by-nuc`
- `OPS-dev-container-with-nuc`
- `SEC-secret-scan-as-declared-check`
- `OPS-mutants-as-declared-sensor`
- `SEC-action-references-by-nuc-sense`

Each sentence that cites another ADR must not call it proposed or accepted, so that nuc's rule
`docs/adr-refs` with the reason `status` passes once ticket 02 turns it on.

## Acceptance criteria

The base is `feat/nuc-v0-16-0`. `<new>` is the five new files, `<old>` the five predecessors.

- [ ] Given the branch, when for each commit `c` of `git rev-list feat/nuc-v0-16-0..HEAD` the
      command `git diff-tree --no-commit-id --name-only -r c` runs, then no commit lists a path
      under `docs/adr/` beside a path outside it.
- [ ] Given the branch, when `git diff --name-only feat/nuc-v0-16-0...HEAD` runs, then it lists
      exactly `<new>`, `docs/adr/README.md`, and this ticket's file.
- [ ] Given the branch, when `git diff feat/nuc-v0-16-0...HEAD -- <old>` runs, then it prints
      nothing.
- [ ] Given each file of `<new>`, when `grep -c` runs on it for the line
      `- **Status:** 🟡 proposed` and for a line that starts `- **Supersedes:**` and links its
      predecessor's file, then each counts 1.
- [ ] Given `<new>`, when `git grep -nE
      'check-all\.sh|check-devcontainer\.sh|Not a gate|NUC-checks-are-bash|scripts/host/'
      -- <new>` runs, then it prints nothing.
- [ ] Given `<new>`, when `git grep -nE` runs with the patterns `not_gates`,
      `nuc gate --ci`, `\[\[check\]\]`, `report-mutants\.sh`, `\.github/scripts/check-pins\.sh`,
      and `nuc sense action-refs --require major-tag`, then each pattern is found in the successor
      the bullet of *What to build* gives it.
- [ ] Given each successor and its predecessor, when the numbered clauses of their *Decision* are
      listed by `awk '/^## Decision/,/^## Latitude/' <file> | grep -oE '^[0-9]+\.'`, then both
      lists are equal.
- [ ] Given `<new>`, when `git grep -nwE '(proposed|accepted)' -- <new>` runs, then each line it
      prints is a `Status:` line or names no ADR identifier.
- [ ] Given the change, when `scripts/sensor-plain-rules.sh --require`, `scripts/check-docs.sh`,
      and `scripts/check-all.sh` run, then they pass.
- [ ] Given the maintainer's reading, when `git log -1 --format=%B` runs on the hand-off commit,
      then it holds a line `- ADRs reviewed at: <commit>` that names a commit of this branch.

## Read first

- Touches: `docs/adr/README.md` (the project's rows), five new files under `docs/adr/`.
- The five predecessors whole, since the successors restate them:
  `docs/adr/OPS-rust-toolchain-with-fuzzing.md`, `docs/adr/OPS-dev-container.md`,
  `docs/adr/SEC-secret-scanning.md`, `docs/adr/OPS-mutants-on-the-diff.md`,
  `docs/adr/SEC-action-references.md`.
- `git show refs/template/v0.16.0:docs/adr/NUC-checks-run-by-nuc.md`, its *Decision* and
  *Latitude*, and `git show refs/template/v0.16.0:nuc.toml` for the form of a table.
- `.scratch/nuc-questions.md`, sections 1c, 3, and 4, and M2 and M4 of section 8, where it is
  present; the spec otherwise.
- `.agents/skills/propose-adr/SKILL.md`, the sections on a superseding ADR.
- The golden path: OPS-rust-toolchain-with-fuzzing, which superseded an ADR of its own.
- The seam: the docs check and the plain-rules sensor on `docs/adr/`.

## Blocked by

- None (can start immediately)

## Mode

with the human. The conditions of NUC-large-work-is-planned §10, DEV-agent-harness-of-three §1,
and DEV-agent-harness-of-three §11, each answered:

- A command or a search decides each criterion, but for the last, which the maintainer's reading
  decides. No test decides whether a successor restates its predecessor faithfully.
- The scope is five new files and the index rows, isolated from every other ticket, and a wrong
  result costs one revert.
- It drafts five ADRs. DEV-agent-harness-of-three §1 keeps every ADR with the maintainer, and the
  identifiers are the maintainer's choice. So it cannot run unattended. It changes no ADR status
  and no accepted ADR. It counts as one ticket under the cap of three
  (DEV-agent-harness-of-three §9), beside ticket 02.
- It stores, encrypts, decrypts, assigns, and hands out no credential
  (DEV-agent-harness-of-three §11).
- A wrong successor shows in the maintainer's reading, and its fix is a revision in a commit of
  ADRs only. The criteria and the reading prove it right.
- Stops:
  - before the first file: the session proposes the five identifiers and waits for the
    maintainer's choice;
  - after the drafts commit, with the checks green: the session hands off for the maintainer's
    reading and waits; nothing that removes `scripts/check-all.sh` lands on `feat/nuc-v0-16-0`
    before that reading;
  - where a successor needs a change in meaning beyond the runner's mechanics and the moved paths:
    the session writes the case into this ticket and asks the maintainer;
  - `scripts/check-all.sh` still red after three attempts at one cause.
