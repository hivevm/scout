# Ticket: The private values self-test takes the identity of its commits from the caller

<!-- Filed on 2026-12-27 from the backlog entry
     the-private-values-self-test-takes-the-identity-of-its-commits-from-the-caller, by the
     maintainer's third triage of that day, without a spec. The review of ticket 06 of
     triage-2026-12-27b found it. The entry names its places by what they do; their line numbers
     stand here as on e9d6cf1. -->

## What to build

Ticket 06 of triage-2026-12-27b (72352ce) fixed the dates and the object format of the fixture
commits of `scripts/test-report-private-values.sh`. Their hashes no longer change with the clock,
`TZ`, or `GIT_DEFAULT_HASH`. Their author and committer can still come from the caller.

- `repo` sets `user.email` and `user.name` in each fixture (`:45-46`). An exported
  `GIT_AUTHOR_NAME`, `GIT_AUTHOR_EMAIL`, `GIT_COMMITTER_NAME`, or `GIT_COMMITTER_EMAIL` wins over
  that config.
- With any one of them exported, the hashes change, and the case of the constant hash
  (`:201-204`) fails. The review of ticket 06 ran it: red on that ticket's head.
- The self-test's comment says that the hashes "depend on the table alone" (`:30-34`). The
  header of the table `scripts/fixtures/report-private-values.txt` says "on the steps alone"
  (`:27-29`). Both say a little too much.

The session pins the identity of the fixture commits and makes the cause visible:

- **A fixed identity.** Every commit of every fixture gets one fixed author and committer, name
  and email, whatever the caller exports. That covers the base commit of `repo` (`:39-51`) and
  the steps that commit (`commit`, `message`, `merge`, and `conflict`, `:151-168`). The session
  keeps the identity that `repo` sets today if it can, so that `BASE` stays as it is.
- **A case that fails without it.** The caller's values reach the self-test as exports, so a case
  that stands for the caller exports other values, as the case of the constant hash exports `TZ` and
  `GIT_DEFAULT_HASH` in its subshell (`:203`). The pin must win over such an export, and the case
  must fail without the pin in a run whose caller exports nothing. A case that reads the identity of
  every commit of every fixture, beside the case of the dates (`:196-200`), holds the steps only
  where their commits are made under such an export: without one, the config that `repo` sets gives
  the same identity, and the case passes with the pin removed. So `repo` and the steps share one
  pin, or the fixtures of the table are built under an export of other values too.
- **The comments.** The comment of the self-test and the header of the table name what the
  hashes depend on: the table or its steps, and the date, the identity, and the object format
  the self-test fixes. Neither says "alone" of what does not hold alone.

The sensor and the rows of the table do not change. `SCOUT_PRIVATE_VALUES` stays unset in every
case: no new case sets it, and the session does not set it. No case reads a real list, and every
value is made up.

## Acceptance criteria

- [ ] Given the fixtures of every row of the table, when the self-test reads the author and the
  committer of each commit of each fixture, name and email, then each is the fixed identity.
- [ ] Given a run of the self-test with `GIT_AUTHOR_NAME`, `GIT_AUTHOR_EMAIL`,
  `GIT_COMMITTER_NAME`, and `GIT_COMMITTER_EMAIL` exported by its caller to other values, when it
  runs, then every case passes, the case of the constant hash among them.
- [ ] Given the self-test with the pin of the identity removed from `repo`, or from any one of the
  steps that commit, when it runs with none of the four exported by its caller, then a new case
  fails.
- [ ] Given the change, when `git grep -n -e 'table alone' -e 'steps alone' -- scripts` runs,
  then it prints nothing; and the comment of the self-test and the header of the table each name
  the identity among what the self-test fixes.
- [ ] Given the change, when
  `git diff <base> -- scripts/test-report-private-values.sh | grep -n '^+.*SCOUT_PRIVATE_VALUES'`
  runs, then it prints nothing; and the self-test's own case that no file of the session's reach
  but this one sets the variable passes.
- [ ] Given the existing rows of the table and the own cases, when the self-test runs, then each
  passes, with no row changed.
- [ ] Given the change, when `git diff --stat <base>` runs, then it lists
  `scripts/test-report-private-values.sh`, the deletion of this file, and at most
  `scripts/fixtures/report-private-values.txt` for its header, and nothing else.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass.

## Read first

- Touches: `scripts/test-report-private-values.sh`, the comment and the export of the fixed
  date (`:30-37`), `repo` (`:39-51`), the steps that commit (`:151-168`), the cases of the dates
  and of the constant hash (`:196-204`); the header of
  `scripts/fixtures/report-private-values.txt` (`:24-30`), where it says how a fixture is built.
- Read only: `scripts/report-private-values.sh`, the range it names; `.agents/lib/selftest.sh`,
  `check` and `summary`; `git help commit-tree`, the order in which git takes the identity from
  the environment and the config.
- The ADRs that bind the paths, by `nuc sense binding-adrs --sections` with a `--path` for each.
  The self-test cites NUC-checks-run-by-nuc; NUC-host-is-an-adapter names every script under
  `scripts/`. A fix of a self-test changes no clause of either.
- The golden path: ticket 06 of triage-2026-12-27b (72352ce), the fixed date and the case of the
  constant hash, which exports what a caller may export in its subshell.
- The seam: the self-test, its table by its rows and its own cases by `check`.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- The self-test decides criteria 1, 2, and 6, and the second half of criterion 5. The edit of
  criterion 3, made by hand and reverted, decides it. `git grep` decides criterion 4, `git diff`
  the first half of criterion 5 and criterion 7, and the gate criterion 8.
- The scope is one self-test and the header of its table. A wrong result costs one revert.
- It touches nothing DEV-agent-harness-of-three keeps with the maintainer: no ADR and no
  `docs/SPECIFICATION.md` (DEV-agent-harness-of-three §1), and no code that stores, encrypts,
  decrypts, assigns, or hands out credentials (DEV-agent-harness-of-three §11). It counts as one
  ticket under the cap of three (DEV-agent-harness-of-three §9).
- A wrong result shows as a red self-test, a commit of a fixture with another identity, a new
  case that passes with the pin removed, a comment that still says "alone", a changed row of the
  table, a real value in a file, or a line outside the named files. The revert undoes it. The
  identities the self-test reads, the green run under the four exports, the failing case under
  the removed pin, and the green gate prove it right.
- Stop: the session writes what it found here and hands off where a fix would change the sensor
  or a row of the table; where the pin cannot win over a caller's export without changing how
  the fixtures are built beyond the identity; where a case needs a real value, or
  `SCOUT_PRIVATE_VALUES` set in the session; or where the checks stay red after three attempts.
