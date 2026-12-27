# The action references check holds no case of what it skips and reads no missing tree

**Observed:** `.github/scripts/check-action-refs.sh` fails on an action of an owner other than
`actions` and `hivevm`. Three things of it no case holds, and two of them let it pass unread:

- It skips a local action `./…` and a container `docker://…` (`:33`), and drops a quote before a
  reference (`:32`). `test-check-action-refs.sh` has no case for either skip or for a quoted
  reference, so a change that drops the quote handling or widens the skip passes its self-test.
- It reads `.github/workflows/` with `grep -r … 2>/dev/null` (`:39`), so a tree without that
  directory, or one grep cannot read, passes with no word. `.github/scripts/check-pins.sh:18`
  states the opposite principle: a check that reads nothing passes on anything.
- It prints nothing where it passes, where each other check script of the project prints a line.

It reads `.github/workflows/` only, so a composite action under `.github/actions/` would go
unread; none exists. The read-only audit of the bash scripts of 2026-12-27 found the three.

A fix adds a case for each skip and for a quoted reference, fails or says so on a tree without
`.github/workflows/`, and prints one line on a pass.

**Where:** `.github/scripts/check-action-refs.sh` and its self-test
`.github/scripts/test-check-action-refs.sh`, which SEC-action-references-by-nuc-sense §3 and its
*Enforcement* name.
