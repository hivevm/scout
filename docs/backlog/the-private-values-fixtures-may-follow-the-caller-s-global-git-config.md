# The private values fixtures may follow the caller's global git config

**Observed:** `repo` and the steps of `scripts/test-report-private-values.sh` make the fixture
commits with git under the caller's `HOME`, so git reads the caller's global and system config. The
self-test fixes the date, the object format, and, once ticket 03 of triage-2026-12-27c is worked,
the identity of those commits. It does not fix what a global config may add to a commit: a
`commit.gpgSign` set to true, for example, would sign each commit, or fail it where no key is at
hand. A signed commit has another hash, and the case of the constant hash would then fail on the
caller's machine and pass in CI.

A run under a `HOME` whose `.gitconfig` sets `commit.gpgSign` to true, with no key at hand, stops
the self-test with exit 2 at its first fixture, and its message blames a row of the table. That a
signed commit changes the hashes was not run. `.agents/lib/selftest.sh` already sets one value for
every fixture by `GIT_CONFIG_COUNT` (`core.autocrlf`), and a self-test can keep git from reading the
global and system config (`GIT_CONFIG_GLOBAL`, `GIT_CONFIG_NOSYSTEM`) or override the keys it
depends on.

Ticket 03 is not widened for this
([NUC-large-work-is-planned §6](../adr/NUC-large-work-is-planned.md)).

**Where:** `scripts/test-report-private-values.sh`, `repo` and the steps that commit; the case of
the constant hash. Found by the review of triage-2026-12-27c, round 1, question 3, decided by the
maintainer's dispatcher by the review's recommendation.
