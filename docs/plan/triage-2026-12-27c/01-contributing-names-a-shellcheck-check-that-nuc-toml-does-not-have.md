# Ticket: CONTRIBUTING names a ShellCheck check that nuc.toml does not have

<!-- Filed on 2026-12-27 from the backlog entry
     contributing-names-a-shellcheck-check-that-nuc-toml-does-not-have, by the maintainer's third
     triage of that day, without a spec. The review of ticket 05 of triage-2026-12-27b found it.
     The line numbers of the entry stand unchanged on e9d6cf1. -->

## What to build

`CONTRIBUTING.md` says which checks of `nuc.toml` need ShellCheck: "The checks `ShellCheck` and
`Setup ShellCheck`" (`:31`). `nuc.toml` labels its two ShellCheck checks "ShellCheck" (`:74`) and
"Own ShellCheck" (`:174`), and no check is labelled "Setup ShellCheck". A reader who looks for
that check finds nothing, and the check that lints the project's own scripts goes unnamed.

- The take-up of template release v0.16.0 (c6d31bd) brought the sentence with a table of that
  label. The close of the template setup (704bec6) removed the table and left the sentence.
- The session replaces `Setup ShellCheck` with `Own ShellCheck` in that sentence and changes
  nothing else.

`CONTRIBUTING.md` is a file the template ships, and the project may edit it. It is neither a
`NUC-` file nor `AGENTS.md`, and `docs/adr/NUC.blobs` does not list it (NUC-base-is-fixed §1,
NUC-base-is-fixed §2, and "The base" in `docs/adr/README.md`). It holds no rule of its own
(NUC-documents-are-fixed §7), and the sentence states none. The template's guide carries the same
sentence (`CONTRIBUTING.md:31` of hivevm/nuc v0.17.0), and it is right there: the template's
`nuc.toml` has a check labelled "Setup ShellCheck". The project's close of the template setup
(704bec6) removed that check, so the sentence is stale in this project alone, and the fix is the
project's. Ticket 05 of triage-2026-12-27b edited the same file on the same grounds.

## Acceptance criteria

- [ ] Given the change, when
  `` git grep -n 'Setup ShellCheck' -- . ':(exclude)docs/backlog' `` runs, then it prints
  nothing. The backlog entry on the template's close keeps the label, as the template's.
- [ ] Given the change, when
  `` git grep -n -F '`ShellCheck` and `Own ShellCheck`' -- CONTRIBUTING.md `` runs, then it
  prints the sentence; and each label it names is the `label` of a `[[check]]` table of
  `nuc.toml`.
- [ ] Given the change, when `git diff --stat <base>` runs, then it lists `CONTRIBUTING.md` and
  the deletion of this file, and nothing else; and the diff of `CONTRIBUTING.md` changes the
  one sentence.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass, the rules
  `docs/links` and `docs/project-layout` among them.

## Read first

- Touches: `CONTRIBUTING.md`, the paragraph on what the checks need (`:23-39`).
- Read only: the `[[check]]` tables "ShellCheck" (`nuc.toml:73-80`) and "Own ShellCheck"
  (`nuc.toml:173-185`); `docs/adr/NUC.blobs`.
- The ADRs that bind the path, by `nuc sense binding-adrs --sections --path CONTRIBUTING.md`:
  NUC-checks-run-by-nuc, NUC-documents-are-fixed, and NUC-main-only-via-pr. A fix of a label
  changes no clause of any of them.
- The golden path: ticket 05 of triage-2026-12-27b (28d3dc3), a comment of `CONTRIBUTING.md`
  that named what was gone.
- The seam: `git grep` and `nuc check`.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- `git grep` decides criteria 1 and 2, `git diff` criterion 3, and the gate criterion 4.
- The scope is one sentence. A wrong result costs one revert.
- It touches nothing DEV-agent-harness-of-three keeps with the maintainer: no ADR and no
  `docs/SPECIFICATION.md` (DEV-agent-harness-of-three §1), and no code that stores, encrypts,
  decrypts, assigns, or hands out credentials (DEV-agent-harness-of-three §11). It counts as one
  ticket under the cap of three (DEV-agent-harness-of-three §9).
- A wrong result shows as a label that `git grep` still finds, a label that no `[[check]]` table
  of `nuc.toml` carries, a red `docs/links` or `docs/project-layout`, or a line outside the
  sentence. The revert undoes it. The empty search and the green gate prove it right.
- Stop: the session writes what it found here and hands off where the project could not edit
  `CONTRIBUTING.md` after all, because `docs/adr/NUC.blobs` lists it or a `NUC-` clause keeps it
  with the template; where the fix would have to state a rule, which `CONTRIBUTING.md` must not hold
  (NUC-documents-are-fixed §7); or where the checks stay red after three attempts.
