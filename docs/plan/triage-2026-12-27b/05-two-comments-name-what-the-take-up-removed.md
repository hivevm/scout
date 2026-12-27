# Ticket: Two comments name what the take-up removed

<!-- Filed on 2026-12-27 from the backlog entries
     contributing-calls-scripts-lib-the-library-copies-it-no-longer-holds and
     the-dev-container-says-the-lint-skips-itself-without-shellcheck, by the maintainer's second
     triage of that day, in one ticket, without a spec. The read-only audit of the bash scripts of
     2026-12-27 found both. -->

## What to build

Two comments still say what the take-up of template release v0.16.0 (c6d31bd) and the cleanup of
#112 (1e5f67f) removed. A reader who takes either at its word looks for something that is gone.

- **`CONTRIBUTING.md`.** The tree of the repository says of `scripts/` that it holds "their
  library copies under lib/" (`:80`). The two files of `scripts/lib/` were copies of the library
  of template release v0.14.3 until 1e5f67f. Since then they are the project's own: the header
  of `scripts/lib/git.sh` and of `scripts/lib/rules.sh` each say "the project's own scripts", and
  neither copies a file of the template. The comment names `lib/` as the code the project's own
  scripts share.
- **`.devcontainer/devcontainer.json`.** The comment on `postCreateCommand` (`:40-42`) says that
  with ShellCheck "the pre-push hook runs the shell lint CI runs; without it the lint skips
  itself locally". The skip was that of `scripts/check-shell.sh`, which c6d31bd deleted. Under
  nuc 0.15.0 the checks "ShellCheck" and "Own ShellCheck" of `nuc.toml` run `shellcheck` itself,
  and `nuc gate` fails without it. The comment says that ShellCheck is there because the gate
  runs it, and that a gate without it fails; it names no script that is gone.

Nothing but the two comments changes.

`CONTRIBUTING.md` is a file the template ships, and the project may edit it: it is neither a
`NUC-` file nor `AGENTS.md`, and `docs/adr/NUC.blobs` does not list it (NUC-base-is-fixed §1,
NUC-base-is-fixed §2, and "The base" in `docs/adr/README.md`). It holds no rule of its own
(NUC-documents-are-fixed §7). NUC-template-learns-from-projects concerns findings about the
template; this line is the project's own, written into the tree of the repository, so it is no
such finding.

## Acceptance criteria

- [ ] Given the change, when `git grep -n 'library copies' -- CONTRIBUTING.md` runs, then it
  prints nothing; and the comment on `scripts/` in the tree still names `lib/`.
- [ ] Given the change, when `git grep -n -e 'skips itself' -e 'shell lint' -e 'check-shell' --
  .devcontainer/devcontainer.json` runs, then it prints nothing; and the comment on
  `postCreateCommand` says that a gate without ShellCheck fails.
- [ ] Given the change, when `git diff <base> -- .devcontainer/devcontainer.json` runs, then
  every line it adds or removes is a comment line.
- [ ] Given the change, when `git diff --stat <base>` runs, then it lists `CONTRIBUTING.md`,
  `.devcontainer/devcontainer.json`, and the deletion of this file, and nothing else.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass, the rule
  `docs/project-layout` and the pin check among them.

## Read first

- Touches: `CONTRIBUTING.md`, the comment on `scripts/` in the tree of the repository (`:79-80`);
  `.devcontainer/devcontainer.json`, the comment on `postCreateCommand` (`:40-48`).
- Read only: the headers of `scripts/lib/git.sh` and `scripts/lib/rules.sh`; the checks
  "ShellCheck" and "Own ShellCheck" of `nuc.toml`; the row of `pre-push` under "Git hooks" in
  `CONTRIBUTING.md`.
- The ADRs that bind the paths, by `nuc sense binding-adrs --sections` with a `--path` for each.
  NUC-documents-are-fixed names `CONTRIBUTING.md`, with NUC-checks-run-by-nuc and
  NUC-main-only-via-pr; OPS-dev-container-with-nuc names `.devcontainer/`, with
  NUC-container-hides-host-daemon, NUC-hooks-run-nuc, OPS-mutants-as-declared-sensor, and
  SEC-secret-scan-as-declared-check. A comment fix changes no clause of any of them.
- The seam: `git grep` and `nuc check`; the rule `docs/project-layout` of `nuc` holds the
  Project Layout of `CONTRIBUTING.md` against the tree.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- `git grep` decides criteria 1 and 2, `git diff` criteria 3 and 4, and the gate criterion 5.
- The scope is two comments. A wrong result costs one revert.
- It touches nothing DEV-agent-harness-of-three keeps with the maintainer: no ADR and no
  `docs/SPECIFICATION.md` (DEV-agent-harness-of-three §1), and no code that stores, encrypts,
  decrypts, assigns, or hands out credentials (DEV-agent-harness-of-three §11). It counts as one
  ticket under the cap of three (DEV-agent-harness-of-three §9).
- A wrong result shows as a stale phrase that `git grep` still finds, a changed line that is no
  comment, a red `docs/project-layout` or pin check, or a line outside the two files. The revert
  undoes it. The empty searches and the green gate prove it right.
- Stop: the session writes what it found here and hands off where a comment would have to state
  a rule, which `CONTRIBUTING.md` must not hold (NUC-documents-are-fixed §7); where a fix would
  touch a line of `.devcontainer/devcontainer.json` that is no comment; where the project could
  not edit `CONTRIBUTING.md` after all; or where the checks stay red after three attempts.
