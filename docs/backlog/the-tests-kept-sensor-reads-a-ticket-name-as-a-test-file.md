# The tests-kept sensor reads a ticket name as a test file

**Observed:** The tests-kept sensor reports a deleted ticket file as a deleted test file where
the ticket's name holds `test` or `spec`. `is_test_path` matches either anywhere in a segment of
the path. Two tickets of the revision of 2026-12-25 met it when their branches deleted them:
ticket 01, `01-the-tests-of-the-v3-recording-claim-what-they-decide.md`, by `tests`, and ticket
06, `06-a-neighbour-s-unspecified-management-address-is-left-out.md`, by `spec` in
`unspecified`. Words such as `inspect`, `respect`, and `latest` meet it the same way. The branch
that lands a ticket must delete it, so each such finding costs its hand-off a reason for a file
that is no test.

**Where:** `is_test_path` in `scripts/sensor-tests-kept.sh`; its cases in
`scripts/test-sensor-tests-kept.sh`.
