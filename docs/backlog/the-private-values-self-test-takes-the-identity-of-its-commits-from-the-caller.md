# The private values self-test takes the identity of its commits from the caller

**Observed:** Ticket 06 of triage-2026-12-27b fixed the dates and the object format of the fixture
commits of `scripts/test-report-private-values.sh`, so that their hashes no longer change with the
clock, `TZ`, or `GIT_DEFAULT_HASH`. The author and committer of those commits can still come from
the caller: the fixture sets `user.name` and `user.email`, but an exported `GIT_AUTHOR_NAME`,
`GIT_AUTHOR_EMAIL`, `GIT_COMMITTER_NAME`, or `GIT_COMMITTER_EMAIL` wins over them. With any one of
them exported, the hashes change, and the case of the constant hash fails. The review of that
ticket ran it: red on the ticket's head, green on the base, which has no constant. The
self-test's comment, that its hashes "depend on the table alone", and the table's header, "on the
steps alone", say a little too much. It shows as a steady, named failure, not a sporadic one. The
ticket asked for fixed dates alone, so it left the identity.

**Where:** `scripts/test-report-private-values.sh`, where it exports `GIT_AUTHOR_DATE` and
`GIT_COMMITTER_DATE`, and the header of `scripts/fixtures/report-private-values.txt`.
