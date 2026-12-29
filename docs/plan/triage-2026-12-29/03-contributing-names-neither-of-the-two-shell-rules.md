# Ticket: CONTRIBUTING names neither of the two shell rules

<!-- Filed on 2026-12-29 from the backlog entry contributing-names-neither-of-the-two-shell-rules,
     by the maintainer's triage of that day (a quick win), without a spec. Both review rounds of
     ticket 10 of triage-2026-12-28 found it. The line numbers stand here as on ea144e91. -->

## What to build

Ticket 10 of triage-2026-12-28 took up nuc 0.16 and turned on `shell/sed-in-place` and
`shell/grep-q-pipefail` in the `rules` of `nuc.toml` (`:53`, `:55`). `CONTRIBUTING.md` names
neither, so it is incomplete, though not false:

- The paragraph on the scripts of a skill, of the adapter, and of the project (`:109-118`) says
  that the declared ShellCheck lints each and the review holds the rest, and names `shell/mode`
  and `boundary/core` as the rules that hold the scripts under `scripts/`.
- The paragraph on `nuc.toml` (`:252-264`) says, at `:256-257`, that its `rules` turn on every
  `hook/` rule and the list `nuc` carries for the template release.
- The line of `nuc.toml` in the layout of the repository (`:64-65`) names the `hook/` rules and
  the list of the template release.

The session names the two rules in the guide, by what `nuc explain <rule>` says of each:

- **The scripts.** The paragraph on the scripts names `shell/sed-in-place`, which fails on a
  `sed -i` without a suffix, and `shell/grep-q-pipefail`, which fails on a pipe into `grep -q`
  under `pipefail`, beside `shell/mode`, with the files they read: the `.sh` files git lists and
  the files under `.githooks/` but its blob lists.
- **The `rules`.** The paragraph on `nuc.toml` says that its `rules` name the two shell rules as
  well, each of them off until `nuc.toml` names it, as `nuc explain` says of each.
- **The layout.** The line of `nuc.toml` in the layout names the two shell rules among the rules
  it runs, within the width of the layout's comments.

No other file changes. The guide keeps its project wording, such as "Own ShellCheck" (`:31`).
The three places read as template release v0.18.0 words them; the edit is the project's, as "Own
ShellCheck" is.

## Acceptance criteria

- [ ] Given the change, when `git grep -n 'shell/sed-in-place' -- CONTRIBUTING.md` and
  `git grep -n 'shell/grep-q-pipefail' -- CONTRIBUTING.md` run, then each prints a line in the
  paragraph on the scripts and one in the paragraph on `nuc.toml`.
- [ ] Given the change, when `sed -n '/^nuc.toml /,/^[^ ]/p' CONTRIBUTING.md` runs, then the lines
  it prints name both shell rules.
- [ ] Given the change, when `nuc explain shell/sed-in-place` and
  `nuc explain shell/grep-q-pipefail` run, then what the guide says of each rule holds by that
  text.
- [ ] Given the change, when `git diff --stat <base>` runs, then it lists `CONTRIBUTING.md` and the
  deletion of this file, and nothing else.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass, `docs/prose-width`
  and `docs/project-layout` among the rules.

## Read first

- Touches: `CONTRIBUTING.md`: the layout's line of `nuc.toml` (`:64-65`), the paragraph on the
  scripts (`:109-118`), and the paragraph on `nuc.toml` and its `rules` (`:252-264`).
- Read only: `nuc.toml`, its `rules` (`:1-60`); `nuc explain shell/sed-in-place`,
  `nuc explain shell/grep-q-pipefail`, and `nuc explain shell/mode`.
- The ADRs that bind the path, by `nuc sense binding-adrs --sections --path CONTRIBUTING.md`.
  NUC-checks-run-by-nuc §6 for the scripts the paragraph names.
- The golden path: ticket 01 of triage-2026-12-27c (#135, b0936001), which corrected the guide's
  names of the ShellCheck checks.
- The seam: the searches of the criteria over the guide.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- `git grep` and `sed` decide criteria 1 and 2, the text of `nuc explain` criterion 3, `git diff`
  criterion 4, and the gate criterion 5. No code changes, so no test is seen to fail first.
- The scope is two paragraphs and one line of one guide. A wrong result costs one revert.
- It touches nothing DEV-agent-harness-of-three keeps with the maintainer: no ADR and no
  `docs/SPECIFICATION.md` (DEV-agent-harness-of-three §1), and no code that stores, encrypts,
  decrypts, assigns, or hands out credentials (DEV-agent-harness-of-three §11). It counts as one
  ticket under the cap of three (DEV-agent-harness-of-three §9).
- A wrong result shows as a search that misses a rule, a sentence that `nuc explain` contradicts,
  a red `docs/` rule, or a line outside the guide. The revert undoes it. The searches and the green
  gate prove it right.
- Stop: the session writes what it found here and hands off where the guide would have to change
  outside the three places, such as a sentence that a take-up of the template owns; where a rule
  of `nuc.toml` or an ADR would have to change; or where the checks stay red after three attempts.
