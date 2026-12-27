# Ticket: The avoided terms check skips an item it cannot read

<!-- Filed on 2026-12-27 from the read-only audit of the bash scripts of that day, without a spec.
     The maintainer decided that day how to file its findings: this ticket takes the rows of
     scripts/lib/rules.sh that nothing reads, by the audit's recommendation on its question 1,
     and two stale comments beside them. The branch of ticket 04 takes up the findings of
     check-pins.sh. -->

## What to build

`avoid_terms` of `scripts/lib/rules.sh` reads the items each entry of `docs/GLOSSARY.md` lists
under _Avoid:_. It prints an item it reads as an `A` row with a fourth column, the qualifier
`alone` (`:24`, `:27`), and an item it cannot read as a `U` row (`:26`): an item of more than
three words, or one that holds punctuation. The one reader of the `U` rows was the sensor of
plain rules under `scripts/`, which left with the runner in `c6d31bd`. The one reader of
`avoid_terms` today, `scripts/check-avoided-terms.sh`, reads only the `A` and `T` rows
(`:121-123`) and ignores the fourth column, as its header says (`:11-13`). So an _Avoid:_ item
the function cannot read is skipped by the check without a word. The glossary lists no such item
today.

The session makes the check report each item it cannot read and exit 2, since a check that reads
nothing passes on anything. Each report names `docs/GLOSSARY.md`, the line the item starts on,
and the item, on a line that ends in a key of its own, such as `[code/avoided-term:unread]`. The
fourth column goes: an `A` row is `A<TAB>word<TAB>term`. An item that ends in `alone` still reads
as the item without that word, as it does today, and one that ends in `in prose` is unchanged.
The headers of `rules.sh` (`:5-13`) and of the check (`:6-13`, `:43-46`) say what the function
prints and what the check does with it.

The case of an unread item stands in the table `scripts/fixtures/check-avoided-terms.txt`. Two
things of the table do not fit it yet, and the session changes the table's reader and the
table's header for them:

- A row of the table runs on the glossary of the self-test, and an unread item there would stop
  every row. Such a case needs a glossary of its own, for instance a row whose `<file>` is
  `docs/GLOSSARY.md`, which the change then has.
- A row is `pass` (exit 0) or `fail` (exit 1). `table_case` of `.agents/lib/selftest.sh` maps no
  other outcome, and that library is the template's and stays unchanged. So `table_cases` of
  `scripts/test-check-avoided-terms.sh` counts a row of the new outcome, exit 2, itself, by
  `table_holds` and `check` of that library.

Two stale comments go in the same change:

- `scripts/check-build.sh:15` says a missing tool in CI is an error "as the shell lint does".
  The shell lint, `scripts/check-shell.sh`, was deleted by `c6d31bd`. The secret scan does the
  same today (`scripts/check-secrets.sh:14`) and may stand as the example, or the sentence ends
  without one.
- `scripts/test-report-private-values.sh:14-15` are two empty comment lines in a row, left where
  `1e5f67f` deleted a line between them. One goes.

## Acceptance criteria

- [ ] Given a glossary whose entry lists under _Avoid:_ an item of four words and an item with a
  parenthesis, when the check runs, then it exits 2 and names, for each item,
  `docs/GLOSSARY.md` with the line the item starts on and the item, by the key of the unread
  item; the case stands in `scripts/fixtures/check-avoided-terms.txt`.
- [ ] Given a glossary whose item is `poller alone`, when the check runs on an added identifier
  `pollers`, then it fails with exit code 1 on the word `poller`, as on an item `poller`; the
  case stands among the self-test's own cases, since a row of the table writes one file.
- [ ] Given `avoid_terms` on a glossary whose entry lists under _Avoid:_ the items
  `poller alone` and `node`, when it runs, then it prints two `A` rows of three fields each,
  none ending in a tab; the case stands among the self-test's own cases. And
  `git grep -n -i 'fourth column' -- scripts` prints nothing.
- [ ] Given the tree, when `scripts/check-avoided-terms.sh` runs, then it passes, since the
  glossary lists no item it cannot read.
- [ ] Given the tree after the change, when `git grep -n 'shell lint' -- scripts` runs, then it
  prints nothing.
- [ ] Given the shell scripts of the tree, when
  `awk '$0 == "#" && p == "#" { print FILENAME ":" FNR } { p = $0 }' $(git ls-files '*.sh')` runs,
  then it prints nothing.
- [ ] Given `scripts/test-check-avoided-terms.sh`, when it runs, then every existing case of the
  table and below it passes unchanged, and the self-test counts the new cases.
- [ ] Given the change, when `git diff --stat <base>` runs, then it lists `scripts/lib/rules.sh`,
  `scripts/check-avoided-terms.sh`, `scripts/test-check-avoided-terms.sh`,
  `scripts/fixtures/check-avoided-terms.txt`, `scripts/check-build.sh`,
  `scripts/test-report-private-values.sh`, and the deletion of this file, and nothing else.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass, and the gate lists
  "Avoided terms check", "Avoided terms check self-test", "Build check self-test", and "Private
  values sensor self-test" among the passed labels.

## Read first

- Touches: `scripts/lib/rules.sh`, `scripts/check-avoided-terms.sh` (the header and the reading
  of the rows, `:79-84` and `:119-124`), `scripts/test-check-avoided-terms.sh` (`table_cases`
  and the header), `scripts/fixtures/check-avoided-terms.txt` (the header and one section),
  `scripts/check-build.sh` (`:13-16`), and `scripts/test-report-private-values.sh` (`:1-18`).
- Read only: `table_row`, `table_holds`, and `table_case` of `.agents/lib/selftest.sh`.
- The ADRs that bind the paths, by `nuc sense binding-adrs --sections` with a `--path` for each.
  NUC-host-is-an-adapter names `scripts/lib/` in prose; OPS-rust-toolchain-gated-by-nuc names
  `scripts/check-build.sh`; NUC-documents-are-fixed §5 is the rule the check holds.
- The glossary's _Avoid:_ lists, `docs/GLOSSARY.md`, as the check reads them.
- The golden path: the exit 2 on a glossary it cannot read (`check-avoided-terms.sh:79-80`), the
  case "a glossary without an _Avoid:_ list passes" of the self-test, and the sentence "a check
  that reads nothing passes on anything" of `.github/scripts/check-pins.sh:18`.
- The seam: the self-test and its table.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- The cases of the self-test decide criteria 1, 2, 3, and 7. A search decides the rest of
  criterion 3, the check on the tree criterion 4, and the searches criteria 5 and 6.
  `git diff --stat` decides criterion 8, and the gate criterion 9.
- The scope is one check, its library, its self-test with its table, and two comments. A wrong
  result costs one revert.
- It touches nothing DEV-agent-harness-of-three keeps with the maintainer: no ADR and no
  `docs/SPECIFICATION.md` (DEV-agent-harness-of-three §1), and no code that stores, encrypts,
  decrypts, assigns, or hands out credentials (DEV-agent-harness-of-three §11). It counts as one
  ticket under the cap of three (DEV-agent-harness-of-three §9).
- A wrong result shows as a red self-test or check, an existing case that changed, or an item of
  the tree's glossary that the check now refuses. The revert undoes it. The case of the unread
  item, exiting 2, and the pass on the tree prove it right.
- Stop: the session writes what it found here and hands off where the tree's glossary holds an
  item the check cannot read, since the glossary does not change here; where the case needs
  `.agents/lib/selftest.sh` changed; where an existing case of the table or the self-test would
  change; or where the checks stay red after three attempts.
