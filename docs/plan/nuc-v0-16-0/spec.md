# Spec: The project takes up template release v0.16.0, and nuc runs its checks

<!-- Planned on 2026-12-26 from the questions of step 2.1, which take up v0.16.0 directly from
     v0.14.3 by one combined map. The maintainer answered M1 to M11 on 2026-12-26, and every
     recommendation stands: M1 a, M2 a, M3 a, M4 a, M5 a, M6 a, M7 a, M8 a, M9 (no credential
     code is touched; after review round 1 by recommendation, in the narrower form that only
     comments and `Verifies:` markers under the crates move), M10 a, M11 a. The goal the
     maintainer set: v0.16.0 on main today, one rebuild of the Dev Container, and every decision
     of the maintainer taken up front. -->

## Problem

The maintainer and every agent session work on template release v0.14.3. Its checks run through a
runner script of the template's, and the Dev Container installs nuc 0.10.0.

- Template release v0.16.0 removes the runner and every check script of the template's. The `nuc`
  binary runs the checks instead, from the list it carries for the release, and a project
  declares its own checks as tables of its nuc configuration.
- `NUC-checks-are-bash`, which the runner stands on, is superseded by `NUC-checks-run-by-nuc`. Five
  accepted ADRs of the project's own name the runner's mechanics in their *Decision* or their
  *Enforcement*. With the runner gone, they cannot be met as they stand.
- The longer the project stays on v0.14.3, the more of its work names commands that the next
  take-up removes. The four tickets of the neighbours spec already do.
- The project still carries the template's setup, though nothing of the setup itself is open.

## Solution

- `main` carries template release v0.16.0, landed by one pull request of the take-up today.
- `nuc gate` runs every check, in the git hooks and in the one CI job `checks`. The project's own
  checks, sensors, and self-tests are tables of its nuc configuration, and its scripts that read
  the host's files live in the host's adapter.
- Five successor ADRs restate the five accepted ADRs the runner binds, with only the runner's
  mechanics replaced. The maintainer reads them before anything removes the runner and accepts them
  at the end of the take-up.
- The Dev Container installs nuc 0.13.0, the release's minimum, after one rebuild by the
  maintainer early in the take-up. The merge needs no second rebuild.
- The setup is closed. The neighbours tickets name the commands of v0.16.0.

## Existing behaviour

- The runner runs the project's own checks by its own lines, and it finds the host's checks by
  their place. After the take-up, `nuc gate` runs the same checks from tables. What must stay:
  every check that ran before still runs and still fails on what it failed on. The self-tests of
  the project's own scripts pin it; each passes before the take-up and after it.
- The own sensors of the mutants and of the private values report without failing. They are
  renamed as reports, as the notes of v0.16.0 step 7 ask, and still fail nothing. Their
  self-tests pin it.
- The load test runs on instruction only. No table declares it, and its self-test is declared.
- The git hooks refuse what they refused before: the notes of v0.16.0 and the self-test of the
  hooks that nuc-tools ships pin it, and so does the hooks pin check.
- The required check stays the one job `checks`. No repository setting on GitHub changes.
- The code under the crates, the credential code among it, does not change, nor does the
  specification. At the acceptance, the comments and test markers under the crates that cite
  a predecessor cite its successor.

Nothing is stored, so there is no data to migrate. The citations of the project's own files
move by the map in the notes of v0.16.0. The notes of v0.14.4, v0.14.5, and v0.15.0 carry no
map.

- Those of `NUC-checks-are-bash` move to `NUC-checks-run-by-nuc` during the take-up.
- Those of the five predecessors move to their successors at the acceptance.

## Goals served

- None of the goals or quality goals of the specification by its text. The take-up serves the
  way the project works, which the template and its ADRs decide. A change the specification does
  not ask for: said here, as the template asks.
- It keeps the rules of the record, of the checks, and of the hooks current with the template, so
  that later work and later take-ups do not build on a removed runner.

## User stories

1. As the maintainer, I want to read the successor ADRs before the runner goes, so that no accepted
   ADR of the project is broken on the integration branch without a decision.
2. As the maintainer, I want to rebuild the Dev Container once, early, so that every later
   session works with the nuc the release needs and the merge needs no second rebuild.
3. As an agent session, I want `nuc gate` to run every check of the project's, so that a green
   gate means what a green runner meant.
4. As an agent session that works a neighbours ticket, I want its criteria and its stop to name
   commands that exist, so that it does not work to dead commands.
5. As a reviewer, I want the files copied from the template unchanged decided by one diff
   against the template's tag, so that my review reads only what the project changed.
6. As the maintainer, I want the scripts that read GitHub's files in the host's adapter, so that
   the text of NUC-host-is-an-adapter §2 holds.
7. As the maintainer, I want the setup closed, so that its self-tests do not run on every gate.
8. As the maintainer, I want the cost of a `nuc gate` known, so that I can judge the hooks that
   now run every declared check.

## Implementation decisions

- **One plan, one feature branch, one take-up pull request (M1 a).** This plan lands first by a
  pull request of documents only. The tickets then gather on the integration branch
  `feat/nuc-v0-16-0`, which one pull request lands.
- **The order on the integration branch.**
  - The pin of nuc 0.13.0 in the Dev Container's lock is the first commit. It leaves the tree on
    v0.14.3 and green under the runner.
  - The maintainer checks the integration branch out in the primary checkout and rebuilds the Dev
    Container once (M6 a, M5 a). Until then no session runs `nuc upgrade` on the take-up.
  - The successor ADRs land in commits of ADRs only, and the maintainer reads them. Nothing that
    removes the runner lands on the integration branch before that reading.
  - The take-up follows: the copy of the base, the upgrade, the hand merges, the project's own
    checks as tables. `nuc gate` is green at its end.
  - The host's checks, the close of the setup, and the acceptance close the branch.
- **The successors (M4 a).** Five successors restate five ADRs, each with only the runner's
  mechanics and the moved paths replaced:
  OPS-rust-toolchain-with-fuzzing as OPS-rust-toolchain-gated-by-nuc,
  OPS-dev-container as OPS-dev-container-with-nuc,
  SEC-secret-scanning as SEC-secret-scan-as-declared-check,
  OPS-mutants-on-the-diff as OPS-mutants-as-declared-sensor, and
  SEC-action-references as SEC-action-references-by-nuc-sense. Their identifiers are the
  maintainer's to choose; ticket 01 carries proposals. They stay proposed until the acceptance,
  and they bind the take-up as proposed ADRs bind the work that implements them.
  DEV-agent-harness-of-three is not superseded. Its *Enforcement* names the frontier sensor by
  its old path, a wording defect, which a backlog entry keeps for the next normalization.
- **The host's scripts (M2 a).** The project's scripts that read GitHub's files, the pin check and
  the check of the action references, move to the host's adapter beside the template's. The
  check of the action references calls `nuc sense action-refs` in place of the template's removed
  sensor.
- **The setup (M3 a)** closes by the close of v0.16.0's setup script and the adapter's, after
  the take-up's checks pass. Its parts then leave the tree, the issue template for template
  findings among them.
- **The specification (M7 a)** stays as it is. It cites no clause that moves.
- **Repository settings (M8 a).** Nothing changes on GitHub. The settings sensor of the adapter
  runs once, on the maintainer's instruction, on the integration branch before the merge.
- **Order with other work (M10 a).** No neighbours ticket is claimed before the take-up is on
  `main`. Their criteria and stops are reworded to the commands of v0.16.0 in the take-up.
- **The dispatcher's prompts (M11 a)** move to `nuc gate` at the merge, outside the tree. No ticket
  carries them.
- **The tests-kept sensor (template findings 07 and 13).** The project's own cut of the template's
  tests-kept sensor, which leaves the plan and the backlog out, goes with the template's scripts.
  The take-up does not keep it alive. `nuc gate` runs nuc's own port of the sensor, which a copy
  of the project's beside it would not silence, and the sensor fails nothing. Every branch that
  deletes a ticket or a backlog entry is reported again, the take-up's own branches among them.
  The backlog entry on the sensor moves to nuc's port, and its finding goes to nuc-tools.
- **What a diff decides, and what Fable reviews.**
  - A diff decides each file the project takes up from the template unchanged: the `NUC-` ADRs
    and their blob list, the rule budget, the rule file, the ADR template, the skills and their
    library, the hooks and their blob list, the adapter's settings sensor and its self-test, the
    two editor and attribute files, and the template's rule list and tables of the nuc
    configuration. A diff of those files against the template's tag prints nothing; the tickets
    name the files and the command. The reviewer confirms that it ran and printed nothing.
  - Fable reviews what the project changed: each hand-merged document and workflow, the lock, the
    project's own part of the nuc configuration, each own script and self-test changed or moved,
    the library copies beside them, the five successors, each citation moved against the map, the
    reworded neighbours tickets, and the backlog entries.

## Testing decisions

- The seam is the gate: `nuc gate` on the branch, and the CI job `checks` on its pull request.
- Each own script keeps its self-test, which a table declares. A self-test that asserts the
  runner's lines asserts the table of the nuc configuration instead.
- `nuc explain` and `nuc check` decide what a rule of nuc reads, since nuc's rules replace the
  template's scripts.
- The prior art is the dry run of step 2.1: the upgrade in a throwaway clone, its 64 written, 72
  deleted, and 15 listed files, and the 68 findings of `nuc check` after it.

## Out of scope

- A normalization of the record, and a change of the specification.
- The code of the crates beyond those citations, the credential code among it, and the adapter
  of SQLite.
- nuc 0.14.0 in the Dev Container, a later raise by one line and its own rebuild.
- Filing the template findings on hivevm/nuc or hivevm/nuc-tools; that waits for an instruction.
- The dispatcher's prompts outside the tree.
- The neighbours tickets' work beyond the wording of their commands.

## ADR impact

- Bind this work: `NUC-checks-run-by-nuc`, which the take-up implements, and NUC-hooks-run-nuc,
  NUC-host-is-an-adapter, NUC-base-is-fixed, NUC-releases-are-semver-tags,
  NUC-decisions-are-proposed-then-accepted, NUC-adrs-are-named-by-category,
  NUC-decisions-cite-tests, NUC-documents-are-fixed, NUC-large-work-is-planned,
  NUC-main-only-via-pr, NUC-procedures-are-skills, NUC-rule-text-is-budgeted, and
  NUC-template-learns-from-projects; DEV-agent-harness-of-three; and the five predecessors.
- New ADRs before the take-up: the five successors of M4 a, proposed in ticket 01 and read by the
  maintainer before ticket 02 integrates. The maintainer accepts them in ticket 03, and the five
  predecessors flip to superseded in the same change.
- No ADR is rewritten.
