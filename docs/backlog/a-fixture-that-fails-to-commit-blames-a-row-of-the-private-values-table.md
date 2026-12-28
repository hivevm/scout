# A fixture that fails to commit blames a row of the private values table

**Observed:** In ticket 02 of triage-2026-12-28, the pin of the git config in
`scripts/test-report-private-values.sh` was taken out by hand. The first fixture commit then failed
on the signing config of the self-test's own `HOME`, and the self-test stopped with exit 2 and
`fixture table: 'private/value:commit @  @ cfg.txt:2' is no key and subjects`. The message blames a
row of the table, but the row is sound: the commit was never made, so `HEAD` resolved to nothing and
the field took an empty subject. Since that ticket, this is the message of every lost pin. The
review of ticket 02 found it and left it outside that ticket. It blocks nothing, because the git
lines above the message already name the cause.

**Where:** the loop over the subjects of a field in `scripts/test-report-private-values.sh`, which
resolves `HEAD` and `HEAD~n` by `git rev-parse --short` and takes an empty result as a subject;
`table_holds` in `.agents/lib/selftest.sh` then gives the message. A fix stops at the failed
commit or at the empty hash, with a message that names the fixture and not the table.
