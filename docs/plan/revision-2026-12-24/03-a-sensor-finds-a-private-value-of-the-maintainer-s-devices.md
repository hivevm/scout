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

It compares each value as a fixed string, without regard to case, and, for a MAC address, in the
forms with colons, with hyphens, with dots in groups of four, and without separators. It names
each finding by the file and line, or the commit and line of its message, and never prints the
value nor a part of it. Without the list it says so in one line and reports nothing. It fails
nothing until a decision makes it a check (NUC-checks-are-bash §4); question 3 of the revision of
2026-12-24 asks the maintainer whether that decision is due now.

The session never sees the maintainer's list. It tests the sensor on lists of made-up values that
its self-test writes itself.

## Acceptance criteria

- [ ] Given a list that names a made-up value, and a staged change that holds it, when the sensor
      runs, then it names the file and the line, and its output holds no part of the value.
- [ ] Given the same value in the message of a commit of the range, when the sensor runs, then it
      names the commit and the line of the message.
- [ ] Given a made-up MAC address in the list, and the same address in each of the four forms, in
      upper and in lower case, in a change, when the sensor runs, then it finds each.
- [ ] Given no list, when the sensor runs, then it says in one line that it read none and exits 0.
- [ ] Given a list and a change that holds none of its values, when the sensor runs, then it
      reports nothing and exits 0.
- [ ] Given the sensor runs with every other sensor in `scripts/check-all.sh`, then its line
      stands there and in the git hooks' list, and CI, where no list exists, reports the one line
      of the missing list.

## Read first

- Touches: a new `scripts/sensor-private-values.sh` and its self-test, `scripts/check-all.sh`,
  `CONTRIBUTING.md` (where the maintainer keeps the list, and how), `.gitignore` where the list's
  default path lies in the tree
- NUC-checks-are-bash, SEC-secret-scanning (what the secret scan covers and where it stops),
  `SECURITY.md`.
- `docs/CONVENTIONS.md`, "A check's cases are a table" and "A self-test asserts what it builds".
- The golden path it copies: `scripts/check-secrets.sh`, which reads the staged, the unstaged,
  and the history, and redacts what it finds.

## Blocked by

- None (can start immediately)

## Mode

with the human: the maintainer decides where the list lives, writes it, and runs the sensor once
on his own list over the whole history, which no session may read. The code of the sensor and its
self-test may run unattended once he has answered question 3, under NUC-large-work-is-planned §10:
its self-test decides each criterion, it is one new script and one line of the runner, it touches
no credential code, and it stops where `scripts/check-all.sh` is still red after three attempts at
one cause.
