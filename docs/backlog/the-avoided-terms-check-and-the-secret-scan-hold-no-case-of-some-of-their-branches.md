# The avoided terms check and the secret scan hold no case of some of their branches

**Observed:** Two of the project's own checks have branches that no case of their self-tests
runs, so a change that breaks one passes its self-test:

- `scripts/check-avoided-terms.sh` reads a renamed file by `-M` (`:90`), and its lexer skips a
  C string `c"…"` (`:237`), a byte char `b'…'` (`:238`), a raw byte string `br"…"` and a
  raw C string `cr"…"` (`:239-241`, where the table holds only `r#"…"#`), and a char literal
  beyond ASCII (`:205`). Neither `scripts/test-check-avoided-terms.sh` nor its table
  `scripts/fixtures/check-avoided-terms.txt` holds a case of any of them.
- `scripts/check-secrets.sh` runs gitleaks without `--config` where `.gitleaks.toml` is missing
  (`:40-41`). Each fixture of `scripts/test-check-secrets.sh` copies the project's
  `.gitleaks.toml` (`:42`), so no case runs that branch.

No code is wrong today. The read-only audit of the bash scripts of 2026-12-27 found the gaps.
Ticket 07 of triage-2026-12-27 changes the same self-test, but not for these branches.

**Where:** `scripts/test-check-avoided-terms.sh` with its table, and
`scripts/test-check-secrets.sh`.
