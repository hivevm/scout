# Ticket: The own scripts drop what the runner of v0.14.3 left

<!-- Filed on 2026-12-27 by the design revision of the spec nuc-v0-16-0, without a spec. Survey
     candidate with evidence: the hand-off of the take-up (PR 100), *Doubts*, gathered from the
     reviews of its tickets 02 and 03: the dead rule_stream of scripts/lib/rules.sh, the dead
     "# Inputs:" lines of the self-tests, and the comment line "any" of nuc.toml (ticket 03,
     round 2, lesser 5). The notes of template v0.17.0 let a project drop the "# Inputs:" lines. -->

## What to build

The take-up of template v0.16.0 kept copies of two libraries of v0.14.3 under `scripts/lib/`,
because three own scripts source them: `check-avoided-terms.sh` takes `avoid_terms` and
`main_merge_base`, and `report-mutants.sh` and `report-private-values.sh` take `resolve_change`.
The rest of the copies has no reader left:

- `rule_stream` of `scripts/lib/rules.sh`, whose reader was the removed plain-rules sensor of the
  runner. It calls `adr_is_file`, `ADR_FENCE_AWK`, and `ADR_RULE_SECTIONS` of the removed
  `scripts/lib/adr.sh`, so it cannot run.
- `change_file`, `find_handoff`, and `merge_name` of `scripts/lib/git.sh`. `change_file` has
  `rule_stream` as its one reader; the other two had the removed sensors of the runner.
- The headers of both files, which say they are copies of v0.14.3 and name their readers by the
  paths of that release.

Each self-test under `scripts/` keeps a `# Inputs:` line that only the runner read. Template
v0.17.0 lets a project drop it, since no check of the template reads it.

The comment of the project's checks in `nuc.toml` breaks the sentence on the mutants sensor as
"In", "any", and "other run" over three lines, the second holding one word.

The session deletes the four functions and their comments, rewrites the two headers to say what
each file holds and which own script sources it, deletes the six `# Inputs:` lines, and rewraps
that sentence of `nuc.toml` to whole lines within 100 columns with its words unchanged. No
behaviour changes: each kept function, each check, and each self-test case stays as it is.

## Acceptance criteria

- [ ] Given the tree after the change, when
  `git grep -n -w -E 'rule_stream|change_file|find_handoff|merge_name'` and
  `git grep -n -w -E 'adr_is_file|ADR_FENCE_AWK|ADR_RULE_SECTIONS'` run, then both print
  nothing.
- [ ] Given `scripts/lib/`, when `git grep -n -E 'v0\.14\.3|sensor-' -- scripts/lib` runs, then it
  prints nothing, and `avoid_terms`, `main_merge_base`, and `resolve_change` stand unchanged
  (`git diff -U0 <base> -- scripts/lib` shows no added line inside them).
- [ ] Given the self-tests, when `git grep -n '^# Inputs:' -- scripts` runs, then it prints
  nothing.
- [ ] Given `nuc.toml`, when `grep -c -E '^#[[:space:]]+any$' nuc.toml` runs, then it prints `0`;
  and the words of the comment that opens with "The project's own checks", read with
  `tr -s '#\n ' ' '`, are the same before and after the change.
- [ ] Given the diff of the branch against its base, when `git diff --stat` runs, then it lists
  `scripts/lib/git.sh`, `scripts/lib/rules.sh`, the six `scripts/test-*.sh` files that held an
  `# Inputs:` line, `nuc.toml`, and the deletion of this file, and nothing else.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass, with the tables
  "Own ShellCheck", "Avoided terms check self-test", "Mutants sensor self-test", and "Private
  values sensor self-test" among the passed labels, and no case of a self-test changed, and
  `git diff -U0 <base> -- 'scripts/test-*.sh'` shows six deleted lines, each a `# Inputs:` line,
  and no added line.

## Read first

- Touches: `scripts/lib/rules.sh`, `scripts/lib/git.sh`, `scripts/test-check-avoided-terms.sh`,
  `scripts/test-check-build.sh`, `scripts/test-check-secrets.sh`, `scripts/test-load-test.sh`,
  `scripts/test-report-mutants.sh`, `scripts/test-report-private-values.sh`, `nuc.toml`.
- The ADRs that bind the paths, by `nuc sense binding-adrs --sections` with a `--path` for each.
  NUC-host-is-an-adapter names `scripts/lib/`; NUC-checks-run-by-nuc names the tables of
  `nuc.toml`; OPS-mutants-as-declared-sensor names `scripts/test-report-mutants.sh`.
- The three readers of the libraries, read only: `scripts/check-avoided-terms.sh`,
  `scripts/report-mutants.sh`, and `scripts/report-private-values.sh`.
- The notes of template v0.17.0, by `git cat-file tag refs/template/v0.17.0`, on the
  `# Inputs:` lines.
- `docs/CONVENTIONS.md`: "A rule changes everywhere it is stated", for a comment elsewhere that
  names a deleted function.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- The existing self-tests, ShellCheck, and the gate decide that no behaviour changed
  (criterion 6). A search decides criteria 1 to 4, and `git diff --stat` decides criterion 5.
- The scope is two libraries, six comment lines, and one comment of `nuc.toml`. A wrong result
  costs one revert.
- It touches nothing DEV-agent-harness-of-three keeps with the maintainer. It changes no ADR,
  proposed or accepted, its status, or `docs/SPECIFICATION.md` (DEV-agent-harness-of-three §1).
  `scripts/lib/` holds no code that stores, encrypts, decrypts, assigns, or hands out
  credentials, and the session changes no line of `scripts/check-secrets.sh`, and of
  `scripts/test-check-secrets.sh` only its `# Inputs:` comment line
  (DEV-agent-harness-of-three §11). It counts as one ticket under the cap of three
  (DEV-agent-harness-of-three §9).
- A wrong result shows as a red self-test or ShellCheck, a word of the `nuc.toml` comment that
  changed, or a line in the diff outside the deleted functions, the two headers, the six lines,
  and that comment. The revert undoes it. The passing self-tests of the three readers prove it
  right.
- Stop: the session writes what it found here and hands off where one of the four functions has
  a reader anywhere in the tree, where a self-test would need a changed or removed case, where
  an ADR, proposed or accepted, or the specification would have to change, or where the checks
  stay red after three attempts.
