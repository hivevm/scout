# Ticket: The action references check holds no case of what it skips and reads no missing tree

<!-- Filed on 2026-12-27 from the backlog entry
     the-action-references-check-holds-no-case-of-what-it-skips-and-reads-no-missing-tree, by
     the maintainer's second triage of that day, without a spec. The read-only audit of the bash
     scripts of 2026-12-27 found the gaps. By the maintainer's decision, a tree without
     .github/workflows/ is reported by a line and still passes: the check gains no failure that
     the Enforcement of SEC-action-references-by-nuc-sense does not state. -->

## What to build

`.github/scripts/check-action-refs.sh` fails on an action whose owner is neither `actions` nor
`hivevm`. Three things of it no case holds, and two of them let it pass unread:

- It skips a local action `./…` and a container `docker://…` (`:33`), and drops a quote before a
  reference (`:32`). `.github/scripts/test-check-action-refs.sh` has no case for either skip or
  for a quoted reference, so a change that drops the quote handling or widens the skip passes
  its self-test.
- It reads `.github/workflows/` by `grep -r … 2>/dev/null` (`:39`), so a tree without that
  directory passes with no word. `.github/scripts/check-pins.sh:23` states the opposite
  principle: a check that reads nothing passes on anything.
- It prints nothing where it passes, where each other check script of the project prints a line.

The session adds a case for each skip and for a quoted reference. The check reports a tree
without `.github/workflows/` by a line and still passes, by the maintainer's decision. It prints
one line where it passes. It fails on nothing it does not fail on today.

Two things of the entry are no part of the criteria. A workflow file that grep cannot read
stays hidden by `2>/dev/null`: the maintainer's decision names the missing tree only. The check
reads `.github/workflows/` only, so a composite action under `.github/actions/` would go unread;
none exists.

## Acceptance criteria

- [ ] Given a fixture whose workflow holds `- uses: ./.github/actions/local` and
  `- uses: docker://alpine:3`, when the check runs on it, then it exits 0.
- [ ] Given a fixture whose workflow holds `- uses: "actions/checkout@v7"` and
  `- uses: 'hivevm/nuc-tools@v0'`, when the check runs on it, then it exits 0; and given
  `- uses: "someone/tool@v1"`, then it exits 1 and names the owner `someone`; and given
  `- uses: .someone/tool@v1`, then it exits 1.
- [ ] Given a fixture root without `.github/workflows/`, when the check runs on it, then it
  exits 0 and prints a line that names `.github/workflows/`.
- [ ] Given a fixture of major tags of `actions`, when the check runs on it, then it exits 0 and
  prints one line.
- [ ] Given the check with the quote strip of `:32` removed, or with the skip of `:33` widened
  to every reference that starts with `.`, when the self-test runs, then a case of it fails.
- [ ] Given the existing cases of `.github/scripts/test-check-action-refs.sh`, when the
  self-test runs, then each passes unchanged.
- [ ] Given the change, when `git diff --stat <base>` runs, then it lists
  `.github/scripts/check-action-refs.sh`, `.github/scripts/test-check-action-refs.sh`, and the
  deletion of this file, and nothing else.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass.

## Read first

- Touches: `.github/scripts/check-action-refs.sh` and its self-test
  `.github/scripts/test-check-action-refs.sh`.
- The ADRs that bind the paths, by `nuc sense binding-adrs --sections` with a `--path` for each:
  SEC-action-references-by-nuc-sense, whose *Enforcement* names both scripts, with
  SEC-action-references-by-nuc-sense §3, the rule the check holds; and NUC-host-is-an-adapter,
  which names `.github/scripts/`.
- The golden path: `.github/scripts/check-pins.sh`, which prints a line and exits 0 where it
  has nothing to compare (`:42-45`), and prints a line where it passes (`:121`); its self-test
  `.github/scripts/test-check-pins.sh`, which reads what a run prints (`:57`).
- The seam: the self-test, its fixture directories by `repo` and the helpers `passes` and
  `fails`, and one that reads what the check prints.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- The self-test decides criteria 1 to 4 and 6. The two edits of criterion 5, made by hand and
  reverted, decide it. `git diff --stat` decides criterion 7, and the gate criterion 8.
- The scope is one check and its self-test. A wrong result costs one revert.
- It touches nothing DEV-agent-harness-of-three keeps with the maintainer: no ADR and no
  `docs/SPECIFICATION.md` (DEV-agent-harness-of-three §1), and no code that stores, encrypts,
  decrypts, assigns, or hands out credentials (DEV-agent-harness-of-three §11). It counts as one
  ticket under the cap of three (DEV-agent-harness-of-three §9).
- A wrong result shows as a red self-test, a red gate on the project's own workflows, an edit of
  criterion 5 that the self-test passes, or a line outside the two scripts. The revert undoes
  it. The failing self-test under the two edits proves it right.
- Stop: the session writes what it found here and hands off to the maintainer where a criterion
  would need an ADR changed, among them a failure on a missing tree, which the *Enforcement* of
  SEC-action-references-by-nuc-sense does not state; where the check would fail on a workflow of
  the tree that passes today; or where the checks stay red after three attempts.
