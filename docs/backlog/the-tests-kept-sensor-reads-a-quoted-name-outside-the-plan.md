# The tests-kept sensor reads a ticket or an entry whose name git quotes as a test file

**Observed:** `git diff --name-status` quotes a path that holds a non-ASCII letter or a double
quote, and prints it with a leading `"` and octal or backslash escapes. The pattern
`docs/plan/* | docs/backlog/*` of `is_test_path` does not match such a path. So a deleted ticket
`docs/plan/x/01-the-tests-of-é.md` or a deleted entry `docs/backlog/a-"test"-entry.md` is still
reported as a deleted test file, and the finding prints the escaped name. A name with a space is
not quoted and is read rightly. The marker half of the sensor already runs git with
`core.quotePath=false`; the file half does not, and `core.quotePath=false` still quotes a double
quote. Names are English slugs in this project, so the case is rare.

The file half can read `git diff --name-status -z`, which quotes nothing, with a case in the
self-test for each of the two names.

**Where:** the loop under "1. Test files deleted or moved out" in `scripts/sensor-tests-kept.sh`,
with cases in `scripts/test-sensor-tests-kept.sh`.
