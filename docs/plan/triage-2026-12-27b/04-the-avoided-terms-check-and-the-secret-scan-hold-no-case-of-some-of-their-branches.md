# Ticket: The avoided terms check and the secret scan hold no case of some of their branches

<!-- Filed on 2026-12-27 from the backlog entry
     the-avoided-terms-check-and-the-secret-scan-hold-no-case-of-some-of-their-branches, by the
     maintainer's second triage of that day, without a spec. The read-only audit of the bash
     scripts of 2026-12-27 found the gaps. The line numbers of the entry moved with 75cd239
     (#121, ticket 07 of triage-2026-12-27); they stand here as on bb56be7. -->

## What to build

Two of the project's own checks have branches that no case of their self-tests runs, so a change
that breaks one passes its self-test. No code is wrong today.

- `scripts/check-avoided-terms.sh` reads a renamed file by `-M` (`:107`), so a rename counts
  by the lines it changes. Its lexer skips a C string `c"…"` (`:254`, in the branch of the
  byte string `b"…"`), a byte char `b'…'` (`:255`), a raw byte string `br"…"` and a raw C
  string `cr"…"` (`:256-258`), and a char literal beyond ASCII (`:222`). Neither
  `scripts/test-check-avoided-terms.sh` nor its table
  `scripts/fixtures/check-avoided-terms.txt` holds a case of any of them. The table holds a
  byte string `b"…"` (`:63`), and its only raw string is `r#"…"#` (`:55`, `:64`).
- `scripts/check-secrets.sh` runs gitleaks without `--config` where `.gitleaks.toml` is missing
  (`:40-41`). Each fixture of `scripts/test-check-secrets.sh` copies the project's
  `.gitleaks.toml` (`:42`), so no case runs that branch.

The session adds rows to the table for the lexer's skips, a case below the table for a rename,
and a case of the secret scan on a fixture without `.gitleaks.toml`. Neither check changes.

Some of the lexer's branches may prove equivalent: `c"`, `b"`, and `b'` may lex as the
identifier `c` or `b` followed by a plain string or char, with the same outcome. A raw string
differs from a plain one in its escapes: in `br"a\"; let node = 1;` the raw string ends at the
second quote.

## Acceptance criteria

- [ ] Given a row of the table for each of `c"…"`, `b'…'`, `br"…"`, `cr"…"`, and a char
  literal beyond ASCII, each with an avoided word inside the literal that passes, or with an
  avoided word after it that fails, when the self-test runs, then each row passes.
- [ ] Given the check with one of the branches at `:222` and `:254-258` removed, when the
  self-test runs, then a row of the table fails; and where no input tells a branch's removal
  apart, the hand-off names that branch and the inputs tried.
- [ ] Given a repository on main whose file holds an avoided word, and a commit on a branch that
  renames the file unchanged, when the check runs, then it passes; and given the same rename
  with one line added that names an avoided word, then it fails on that line alone.
- [ ] Given the check with `-M` removed from its `git diff`, when the self-test runs, then the
  case of the unchanged rename fails.
- [ ] Given a fixture repository without `.gitleaks.toml`, when the secret scan runs on it, then
  it passes clean, and it fails on a committed token that a default rule of gitleaks finds and
  names its file.
- [ ] Given the existing rows and cases of both self-tests, when they run, then each passes
  unchanged.
- [ ] Given the change, when `git diff --stat <base>` runs, then it lists
  `scripts/test-check-avoided-terms.sh`, `scripts/fixtures/check-avoided-terms.txt`,
  `scripts/test-check-secrets.sh`, and the deletion of this file, and nothing else.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass.

## Read first

- Touches: `scripts/test-check-avoided-terms.sh`, `scripts/fixtures/check-avoided-terms.txt`,
  and `scripts/test-check-secrets.sh`.
- Read only: `scripts/check-avoided-terms.sh` and `scripts/check-secrets.sh`.
- The ADRs that bind the paths, by `nuc sense binding-adrs --sections` with a `--path` for each.
  The avoided terms self-test cites NUC-documents-are-fixed; SEC-secret-scan-as-declared-check
  names `scripts/check-secrets.sh` and its self-test.
- The golden path: the rows of a raw string and a raw identifier of the table (`:38`, `:55`,
  `:64`) and its header, which says the format of a row; the cases below the table that build a
  commit on a branch; the fake credentials of the secret scan's self-test, built at run time so
  that no line of the file holds one (`:65-71`), among them the GitHub token.
- The seam: the two self-tests, the table by `table_case` and the cases by `check`.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- The self-tests decide criteria 1, 3, 5, and 6. The edits of criteria 2 and 4, made by hand and
  reverted, decide them. `git diff --stat` decides criterion 7, and the gate criterion 8.
- The scope is two self-tests and a table. A wrong result costs one revert.
- It touches nothing DEV-agent-harness-of-three keeps with the maintainer: no ADR and no
  `docs/SPECIFICATION.md` (DEV-agent-harness-of-three §1), and no code that stores, encrypts,
  decrypts, assigns, or hands out credentials (DEV-agent-harness-of-three §11). It counts as one
  ticket under the cap of three (DEV-agent-harness-of-three §9).
- A wrong result shows as a red self-test, a removed branch that no row tells and the hand-off
  does not name, a fake credential written whole into a line, or a line outside the three
  files. The revert undoes it. The failing self-tests under the edits prove it right.
- Stop: the session writes what it found here and hands off where a case shows a check wrong,
  since neither check changes here; where the table's format would have to change; where the
  secret scan of the repository finds a line of the change; or where the checks stay red after
  three attempts.
