# Ticket: The header of nuc.toml and CONTRIBUTING name the shell rules right

<!-- Filed on 2026-12-30 from the backlog entries the-header-of-nuc-toml-names-neither-shell-rule
     and the-mode-rule-is-said-to-hold-no-script-of-the-adapter (its CONTRIBUTING half), by the
     maintainer's triage of that day (a quick win, group S), without a spec. The review of ticket
     03 of triage-2026-12-29 (#164) found both. The template half of the second, the text of
     NUC-checks-run-by-nuc, stays in the backlog as
     nuc-checks-run-by-nuc-says-the-mode-rule-holds-no-script-of-the-adapter and is no part of this
     ticket. The line numbers stand here as on e12adca9. -->

## What to build

Two texts of the project name the shell rules incompletely:

- **The header of `nuc.toml`** (`:1-4`) says that its `rules` turn on every `hook/` rule of `nuc`
  and each rule of the list `nuc` carries for the template release. The `rules` also name
  `shell/grep-q-pipefail` (`:53`) and `shell/sed-in-place` (`:55`), which that list does not carry:
  each is off until the `rules` of `nuc.toml` name it, as `CONTRIBUTING.md` already says (`:64-66`,
  `:263-264`). A reader of `nuc.toml` alone takes the two for rules of the list.
- **`CONTRIBUTING.md:116-117`** says that the rule `shell/mode` fails on a tracked script
  `scripts/*.sh` or `.agents/skills/<name>/*.sh` whose mode in the index is not 100755. The rule
  holds a tracked script of the GitHub adapter, `.github/scripts/*.sh`, as well, as
  `nuc explain shell/mode` (nuc 0.16.2) says, and the paragraph names the adapter's scripts at
  its start (`:110`).

The session corrects both:

- **The header.** It names `shell/sed-in-place` and `shell/grep-q-pipefail` beside the `hook/`
  rules and the list of the template release, as rules the list does not carry, which are off
  until the `rules` name them.
- **The guide.** The sentence on `shell/mode` names `.github/scripts/*.sh` among the paths it
  holds, by what `nuc explain shell/mode` says.

No other file changes: not the `rules` of `nuc.toml`, its tables, or a `NUC-` ADR, which the project
must not edit (NUC-base-is-fixed §1). The header stays a comment of at most 100 columns.

## Acceptance criteria

- [ ] Given the change, when `sed -n '1,/^minimum/p' nuc.toml` runs, then the comment it prints
  names `shell/sed-in-place` and `shell/grep-q-pipefail`.
- [ ] Given the change, when
  `sed -n '/^A script of a skill/,/^$/p' CONTRIBUTING.md` runs, then the sentence on `shell/mode`
  in the paragraph it prints names `.github/scripts/*.sh`.
- [ ] Given the change, when `nuc explain shell/mode`, `nuc explain shell/sed-in-place`, and
  `nuc explain shell/grep-q-pipefail` run, then what the header and the guide say of each rule
  holds by that text.
- [ ] Given the change, when `git diff <base> -- nuc.toml | grep '^[-+][^-+#]'` runs, then it
  prints nothing: only comment lines of `nuc.toml` change.
- [ ] Given the change, when `git diff --stat <base>` runs, then it lists `nuc.toml`,
  `CONTRIBUTING.md`, and the deletion of this file, and nothing else.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass, `docs/prose-width`
  among the rules.

## Read first

- Touches: `nuc.toml`, its header comment (`:1-4`); `CONTRIBUTING.md`, the paragraph on the
  scripts of a skill, of the adapter, and of the project (`:110-123`).
- Read only: `nuc.toml`, its `rules` (`:6-61`); the paragraph of `CONTRIBUTING.md` on `nuc.toml`
  and its `rules` (`:260-269`) and the layout's line of `nuc.toml` (`:64-66`), which already name
  the two shell rules; `nuc explain shell/mode`, `nuc explain shell/sed-in-place`, and
  `nuc explain shell/grep-q-pipefail`.
- The ADRs that bind the paths, by `nuc sense binding-adrs --compact --path nuc.toml --path
  CONTRIBUTING.md`; NUC-checks-run-by-nuc §6 for the scripts the paragraph names.
- The golden path: ticket 03 of triage-2026-12-29 (#164), which named the two shell rules in the
  guide.
- The seam: the searches of the criteria over the two files.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- `sed` and `git grep` decide criteria 1 and 2, the text of `nuc explain` criterion 3,
  `git diff` criteria 4 and 5, and the gate criterion 6. No code changes, so no test is seen to
  fail first.
- The scope is one comment and one sentence. A wrong result costs one revert.
- It touches nothing DEV-agent-harness-of-three keeps with the maintainer: no ADR and no
  `docs/SPECIFICATION.md` (DEV-agent-harness-of-three §1), and no code that stores, encrypts,
  decrypts, assigns, or hands out credentials (DEV-agent-harness-of-three §11). It counts as one
  ticket under the cap of three (DEV-agent-harness-of-three §9).
- A wrong result shows as a search that misses a rule or a path, a sentence that `nuc explain`
  contradicts, a changed line of `nuc.toml` that is no comment, a red `docs/` rule, or a line
  outside the two places. The revert undoes it. The searches and the green gate prove it right.
- Stop: the session writes what it found here and hands off where a fix would change a rule or a
  table of `nuc.toml`, a sentence a take-up of the template owns, or the text of
  NUC-checks-run-by-nuc; or where the checks stay red after three attempts.
