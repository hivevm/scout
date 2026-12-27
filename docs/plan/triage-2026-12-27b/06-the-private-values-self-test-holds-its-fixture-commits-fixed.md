# Ticket: The private values self-test holds its fixture commits fixed

<!-- Filed on 2026-12-27 by the maintainer's decision of that day, as one more ticket of the
     second triage, without a spec. The gate of the branch triage/2026-12-27b was red once on
     the private values sensor self-test and green on the rerun. The line numbers stand as on
     564180d. -->

## What to build

The self-test of the private values sensor, `scripts/test-report-private-values.sh` with its
table `scripts/fixtures/report-private-values.txt`, is flaky. Its result depends on the clock,
not on the sensor.

- `repo` (`:32-43`) builds each case's fixture with `git commit` and no fixed date. The
  commits of a case get the author and committer date of the second it runs in. Their hashes
  change from run to run. Every case of one second shares the hash of its base commit, since
  the base commits hold the same tree, author, message, and date.
- The sensor names the range it read in its first line, as `<base>..<head>` of short hashes
  (`scripts/report-private-values.sh:201`). A case that only stages a change has HEAD at its
  base commit, so its output holds `<base>..<base>`.
- `leaks` (`:69-81`) fails a case whose output holds a run of five characters of any form of a
  value of its list. The forms of the fixture MAC `0e:5f:a2:c4:9b:71` include `0e5f.a2c4.9b71`
  and `0e5fa2c49b71`. A short hash that ends in `0e5f` or `a2c4` meets the `..` after it, and
  one that begins with `a2c4` or `9b71` meets the `..` before it. Each forms a run of the dotted
  form, as `2e5a2c4..2e5a2c4` holds `a2c4.` and `9b71123..9b71123` holds `.9b71`. A hash that
  holds five characters of the form without separators fails too. The four MAC cases
  (`:63-66`) list that MAC. Those of them that ran in the second of such a hash failed with
  "the output holds a part of a value": three on the red run.

The planning session reproduced it with no real value: `leaks` finds a part of the MAC in
`(the staged and unstaged changes and 2e5a2c4..2e5a2c4)`, and two fixtures built a second apart
had different base hashes, which a fixed `GIT_AUTHOR_DATE` and `GIT_COMMITTER_DATE` made equal.

The session makes the fixture commits fixed and the cause visible:

- **Fixed dates.** The self-test sets `GIT_AUTHOR_DATE` and `GIT_COMMITTER_DATE` to one fixed
  date that carries its UTC offset for every commit of its fixtures, the `commit`, `message`,
  `merge`, and `conflict` steps included. The hashes then depend only on the table, and a run
  gives the same hashes as the last. The session picks a date under which no case's hash holds
  a part of a value of its case.
- **A check of the hashes.** A hash that holds a part of a value is a fault of the fixture, not
  of the sensor, and the self-test says so. Before the leak check of a case, the self-test
  checks the short hashes of the case's commits, in the form the output gives them, with the
  range's `..` beside them. Where they hold a part of a value of the case, the case fails with a
  message that names the hash as the cause and not the sensor. A row added later whose hashes
  meet a value then fails on every run with that message, not once in a while as a leak. The
  self-test skips the leak check for a case the hash check failed. The smallest form is one
  branch in the leak check of a case (`:149-152`) that picks the message, not a second pass over
  the commits.

The sensor does not change. The leak check keeps its oracle: it reads the whole output, the
hashes included.

## Acceptance criteria

- [ ] Given the fixtures of every row of the table, when the self-test reads the author
  date and the committer date of each commit of each fixture, then each is the fixed date.
- [ ] Given the self-test with the fixed dates removed, when it runs, then the case of
  criterion 1 and the case of criterion 3 fail.
- [ ] Given a run of the self-test under a `TZ` other than UTC and with
  `GIT_DEFAULT_HASH=sha256`, when it builds the base commit of a fixture, then its hash
  equals the one the self-test names as a constant: two runs, on any day, give the same
  hashes.
- [ ] Given an output that holds `2e5a2c4..2e5a2c4` and a list that names `0e:5f:a2:c4:9b:71`,
  when the leak check reads it, then it finds a part of a value: the oracle keeps the case of
  the red run.
- [ ] Given the hashes `2e5a2c4..2e5a2c4` and a list that names `0e:5f:a2:c4:9b:71`, when the
  hash check reads them, then it names the hash as the cause; given `9300e7c..9300e7c`, it
  names none.
- [ ] Given the existing rows of the table and the own cases, when the self-test runs, then each
  passes, under the fixed date and with no row changed.
- [ ] Given the change, when `git diff --stat <base>` runs, then it lists
  `scripts/test-report-private-values.sh`, the deletion of this file, and at most
  `scripts/fixtures/report-private-values.txt` for its header, and nothing else.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass.

## Read first

- Touches: `scripts/test-report-private-values.sh`, `repo` (`:30-43`), the steps that commit
  (`:123-140`), `leaks` (`:67-81`), and the leak check of a case (`:149-152`); the header of
  `scripts/fixtures/report-private-values.txt` (`:16-27`), where it says what a case expects
  and how its fixture is built.
- Read only: `scripts/report-private-values.sh`, the range it names (`:194-201`) and its
  first line (`:206-212`); `.agents/lib/selftest.sh`, `check` and `summary`.
- The ADRs that bind the paths, by `nuc sense binding-adrs --sections` with a `--path` for each.
  The self-test cites NUC-checks-run-by-nuc; NUC-host-is-an-adapter names every script under
  `scripts/`. A fix of a self-test changes no clause of either.
- The golden path: the own cases below the table, each a `check` with a name that says what
  holds; `forms` and `leaks`, the oracle written apart from the sensor's.
- The seam: the self-test, its table by its rows and its own cases by `check`. No case reads
  a real list: `SCOUT_PRIVATE_VALUES` stays unset in the session, and every value is made up.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- The self-test decides criteria 1, 3, 4, 5, and 6. The edit of criterion 2, made by hand and
  reverted, decides it. `git diff --stat` decides criterion 7, and the gate criterion 8.
- The scope is one self-test and the header of its table. A wrong result costs one revert.
- It touches nothing DEV-agent-harness-of-three keeps with the maintainer: no ADR and no
  `docs/SPECIFICATION.md` (DEV-agent-harness-of-three §1), and no code that stores, encrypts,
  decrypts, assigns, or hands out credentials (DEV-agent-harness-of-three §11). It counts as one
  ticket under the cap of three (DEV-agent-harness-of-three §9).
- A wrong result shows as a red self-test, hashes that differ between two runs, a leak check
  that no longer finds the part in `2e5a2c4..2e5a2c4`, a changed row of the table, a real value
  in a file, or a line outside the named files. The revert undoes it. The dates the self-test
  reads, the constant hash, the failing cases under the removed dates, and the green gate prove
  it right.
- Stop: the session writes what it found here and hands off where a fix would change the sensor
  or the oracle's rule of five characters; where no fixed date leaves every case's hashes clear
  of its values; where a case needs a real value, or `SCOUT_PRIVATE_VALUES` set in the session;
  or where the checks stay red after three attempts.
