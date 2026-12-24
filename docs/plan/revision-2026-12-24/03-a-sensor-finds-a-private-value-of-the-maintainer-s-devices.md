# Ticket: A sensor finds a private value of the maintainer's devices before it leaves the machine

<!-- Filed by the design revision of 2026-12-24, a check to write. Evidence: values that the
     maintainer's real device reported reached tracked files three times, each found by a review,
     never by a check:
     - #58: the first commit of the ticket of the real device wrote values the device reported
       into the ticket file; the review's must-fix removed them, but the commit is in the
       history of main;
     - #59: literals in the tests of `mod-topology` named the ports of the maintainer's network,
       taken from the concept document;
     - #66: the review found that the recorder rebuilt messages by struct update and kept free text
       unread, so a field added later would pass through unchanged.
     `scripts/check-secrets.sh` finds credentials alone, by their shape. The test
     `the_recording_holds_nothing_that_looks_like_real_data` reads the committed recording alone,
     by shape. Neither can know a private value, and neither reads a ticket, a test, or a commit
     message. The rule that a value of the device stays private stands in no tracked file; see
     ticket 05. -->

## What to build

A sensor reads a list of private values that the maintainer keeps outside the tree, one value a
line, and reports each place where one of them stands:

- the changes staged and unstaged of tracked files;
- the commits of the range a push or a pull request adds, their messages included.

The sensor reads the list only at the path that the environment variable `SCOUT_PRIVATE_VALUES`
names. It has no default path and never looks under `HOME`. The maintainer keeps his list at
`~/.config/scout/private-values` and sets `SCOUT_PRIVATE_VALUES` to it in his own shell. The
maintainer chose a place outside the tree on 2026-12-24 (question 3 (a) of the revision of
2026-12-24): no `git add` can take it, and no worktree copies it.

It compares each value as a fixed string, without regard to case, and, for a MAC address, in the
forms with colons, with hyphens, with dots in groups of four, and without separators. It names
each finding by the file and line, or the commit and line of its message, and never prints the
value nor a part of it. Without the list it says so in one line and reports nothing. It is a
sensor and fails nothing (NUC-checks-are-bash §4); the maintainer chose a sensor first, not a
check. A later decision may make it a check; that needs a proposed SEC- ADR.

The sensor runs in `scripts/check-all.sh` and the hooks, which every session runs, so the
variable is what keeps a session from the real list: the sensor reads a list only where
`SCOUT_PRIVATE_VALUES` is set, the maintainer sets it in his shell, and no session prompt, no
script of the tree, and no CI step sets it. A session's run of the checks therefore reads no
list, even on the maintainer's machine where his file exists. The gate stands in the sensor, not
in an `if` around its line of the runner, since `nuc gate` runs each line of the runner whatever
condition stands around it. The self-test writes lists of made-up values itself, sets
`SCOUT_PRIVATE_VALUES` only to them, and points `HOME` at a temporary directory.

## Acceptance criteria

- [ ] Given a list that names a made-up value, and a staged change that holds it, when the sensor
      runs, then it names the file and the line, and its output holds no part of the value.
- [ ] Given the same value in the message of a commit of the range, when the sensor runs, then it
      names the commit and the line of the message.
- [ ] Given a made-up MAC address in the list, and the same address in each of the four forms, in
      upper and in lower case, in a change, when the sensor runs, then it finds each.
- [ ] Given `SCOUT_PRIVATE_VALUES` names a made-up list, when the sensor runs, then it reads that
      list.
- [ ] Given `SCOUT_PRIVATE_VALUES` unset or empty, and `HOME` at a temporary directory that holds
      a made-up list at `.config/scout/private-values` with a value a staged change holds, when
      the sensor runs, then it reports no finding, says in one line that no list is named, and
      exits 0. This is the setting of every session's run.
- [ ] Given `SCOUT_PRIVATE_VALUES` names a path where no file is, when the sensor runs, then it
      says so in one line, reports nothing, and exits 0.
- [ ] Given a list and a change that holds none of its values, when the sensor runs, then it
      reports nothing and exits 0.
- [ ] Given a finding, when the sensor runs, then it exits 0 all the same.
- [ ] Given the sensor runs with every other sensor in `scripts/check-all.sh`, then its line
      stands there and in the git hooks' list, and CI, where no variable is set, reports the one
      line that no list is named.
- [ ] Given the tree, when the sensor's self-test runs, then a case finds that no file under
      `scripts/`, `.github/`, `.claude/`, `.agents/`, or `docs/plan/` but the self-test itself
      assigns or exports `SCOUT_PRIVATE_VALUES`, and sees it fail on a copy that does.

## Read first

- Touches: a new `scripts/sensor-private-values.sh` and its self-test, `scripts/check-all.sh`,
  `CONTRIBUTING.md` (where the maintainer keeps the list, and how)
- NUC-checks-are-bash, SEC-secret-scanning (what the secret scan covers and where it stops),
  `SECURITY.md`.
- `docs/CONVENTIONS.md`, "A check's cases are a table" and "A self-test asserts what it builds".
- The golden path it copies: `scripts/check-secrets.sh`, which reads the staged, the unstaged,
  and the history, and redacts what it finds.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10. The maintainer allowed it on 2026-12-24
(question 3 of the revision of 2026-12-24). No session reads the real list: not to write the
code, not to test it, and not to judge a finding. The sensor reads a list only where
`SCOUT_PRIVATE_VALUES` is set, and no session sets it; criteria 5 and 9 decide that by a test.

- Each criterion is decided by the sensor's self-test, on lists of made-up values.
- The scope is one new script, its self-test, one line of the runner and of the hooks' list, and
  one paragraph of `CONTRIBUTING.md`; a wrong result costs one revert.
- It touches no code that DEV-agent-harness-of-three §11 keeps from unattended work: the list
  holds values of the devices, not credentials, and the sensor stores, encrypts, and hands out
  none. It counts as one ticket under the cap of three.
- A wrong result shows as a self-test case that fails, or as a finding or a value in the output
  of the pull request's own run; the revert undoes it. The self-test's cases, each seen to fail
  before the change, prove it right.
- Stop: the session writes what it found here and hands off in any of these cases:
  - the sensor, run by the session, reads a list other than one its self-test wrote, or reports
    a finding outside its self-test, which means `SCOUT_PRIVATE_VALUES` is set in the session's
    environment; the session opens no line the sensor names, quotes nothing of it, and does not
    run the sensor again;
  - the code would have to read the real list to be decided, or to look under `HOME` by default;
  - `scripts/check-all.sh` is still red after three attempts at one cause.

After the merge, the maintainer writes his list, sets `SCOUT_PRIVATE_VALUES` in his shell, and
runs the sensor once over the whole history.
That run is his, not a session's.
