# Ticket: nuc's comment width rule is not taken up

<!-- Filed on 2026-12-27 from the backlog entry nuc-s-comment-width-rule-is-not-taken-up, by the
     maintainer's triage of that day, without a spec. Found by the branch that moved nuc from
     0.13.0 to 0.14.0 and its review round 1. The maintainer decided at that triage to take up the
     rule. It waits for tickets 01 to 05, since it rewraps comment lines across the tree, and for
     ticket 07, filed later that day from the audit of the scripts, for the same reason. -->

## What to build

nuc 0.14.0 brings the rule `comments/width`, which fails a comment line wider than 100 columns.
It runs only where `rules` of `nuc.toml` names it. This `nuc.toml` does not, so `nuc gate` shows
"Comment line width" as skipped, and nothing in the tree holds a comment line to 100 columns:
`docs/prose-width` reads Markdown only.

A probe at `ea8039b` found 21 lines of this project. That count is stale: a rough search on
`f0eb638` found more, under `crates/`, `scripts/`, `.github/scripts/`, and in the `*.toml` files,
among them `.github/scripts/check-pins.sh` and `.github/scripts/test-sensor-repo-settings.sh`,
and in `.github/workflows/checks.yml`.

The session first probes anew: in a throwaway copy of the tree under `.scratch/`, with the rule
added to `rules`, it runs `nuc check` and keeps the list of `[comments/width:wide]` findings. It
then wraps each line it names in the tree, keeping the words of each comment, and adds
`"comments/width"` to `rules` in `nuc.toml`. No code changes, only comments.

## Acceptance criteria

- [ ] Given the probe in a throwaway copy, when it runs, then the hand-off names the number of
  findings and of files it found, against the 21 lines of `ea8039b`.
- [ ] Given `nuc.toml` after the change, when `grep -n '"comments/width"' nuc.toml` runs, then it
  finds the rule in `rules`.
- [ ] Given the tree after the change, when `nuc check` runs, then it passes with no
  `[comments/width:wide]` finding, and `nuc gate` lists "Comment line width" among the passed
  labels, not as skipped.
- [ ] Given each file the diff changes besides `nuc.toml` and this file, when its comment lines
  are read with their comment markers and line breaks folded to single spaces, then their words
  are the same before and after the change, and `git diff -w <base>` shows no changed line of code.
- [ ] Given the change, when `nuc gate` runs, then it passes: the build, the tests, Clippy,
  rustfmt, ShellCheck, and the self-tests of the scripts.

## Read first

- Touches: `nuc.toml` (`rules`), and each file the probe names, such as files under `crates/`,
  `scripts/`, and `.github/scripts/`, the `*.toml` files, and `.github/workflows/checks.yml`.
  Ticket 04 leaves that workflow unchanged, and ADRs name its steps, so the session changes
  its comment lines alone there, as everywhere.
- The ADRs that bind the paths, by `nuc sense binding-adrs --sections` with a `--path` for each
  file the probe names. NUC-hooks-run-nuc and NUC-checks-run-by-nuc name `nuc.toml` and its
  rules; NUC-host-is-an-adapter names the scripts.
- `docs/CONVENTIONS.md`, on comments and on the width of a line.
- The rule `comments/width` of nuc 0.15.0, by `nuc explain comments/width`: which files it reads,
  what it counts as a comment and as a column, and which lines that cannot break pass.

## Blocked by

<!-- Each blocker stands on a line of its own without a list marker: two of the paths are longer
     than 100 columns, and docs/prose-width exempts only a line that cannot break. -->

docs/plan/triage-2026-12-27/01-the-test-of-size-holds-no-ranges-that-share-one-address-and-no-three-in-a-chain.md

docs/plan/triage-2026-12-27/02-an-object-identifier-with-a-leading-dot-counts-as-another.md

docs/plan/triage-2026-12-27/03-an-observation-s-scope-is-not-checked-at-the-intake.md

docs/plan/triage-2026-12-27/04-the-pin-check-reads-no-cache-key.md

docs/plan/triage-2026-12-27/05-the-protocol-and-vendor-case-of-the-core-reads-only-whole-words-of-src.md

docs/plan/triage-2026-12-27/07-the-avoided-terms-check-skips-an-item-it-cannot-read.md

## Mode

unattended, under NUC-large-work-is-planned §10:

- `nuc check` with the rule in `rules` decides criteria 2 and 3. A word count of the comments and
  `git diff -w` decide criterion 4, and the gate criterion 5. The hand-off carries criterion 1.
- The scope is comment lines and one entry of `rules`. A wrong result costs one revert.
- It touches no ADR and no `docs/SPECIFICATION.md` (DEV-agent-harness-of-three §1). The probe
  names comment lines in files of credential code, such as
  `crates/core-model/src/credential.rs` and `crates/adapter-secrets-file/src/lib.rs`. The
  maintainer decided on 2026-12-27 that a comment wrapped there, with its words kept and no line
  of code changed, is no work on that code (DEV-agent-harness-of-three §11). The hand-off
  names each such file. It counts as one ticket under the cap of three
  (DEV-agent-harness-of-three §9).
- A wrong result shows as a red `nuc check`, a changed word of a comment, or a changed line of
  code. The revert undoes it. The passing `nuc check` with the rule named proves it right.
- Stop: the session writes what it found here and hands off where the rule fails a line that is
  no comment of this project, such as a file of the template that
  NUC-base-is-fixed keeps unchanged, where a comment cannot be wrapped without changing its words
  or a line of code, or where the checks stay red after three attempts.
