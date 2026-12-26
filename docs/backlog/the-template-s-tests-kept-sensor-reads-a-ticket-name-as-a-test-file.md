# nuc's tests-kept sensor reads a ticket name as a test file

**Observed:** A finding about the template
([NUC-template-learns-from-projects §1](../adr/NUC-template-learns-from-projects.md)). The
tests-kept sensor of template release v0.14.3, a script under `scripts/`, took any path with
`test` or `spec` in a segment for a test file. A branch that lands a ticket or deletes a backlog
entry whose name holds such a word, as in `tests`, `unspecified`, or `latest`, gets a finding
whose only reason is that the file is no test. This project changed its copy of the script and
its self-test to leave out `docs/plan/` and `docs/backlog/` at the root, and kept `docs/adr/` in.

The take-up of v0.16.0 removed that copy with the template's scripts, and `nuc gate` runs nuc's
port of the sensor, `nuc sense tests-kept`, which keeps the old reading. On the branch of ticket
03 of nuc-v0-16-0, nuc 0.13.0 reported `docs/backlog/template-setup-self-test-failed-once.md` as
a deleted test file. The sensor fails nothing, so every branch that deletes such a ticket or
entry carries one more finding for the reviewer.

nuc can make the same cut in its port. It can also take the plan's and the backlog's paths from
where a project's ADR puts them, since a project may keep them elsewhere or in the host's issues.

**Where:** the `tests-kept` sense of `nuc`, in hivevm/nuc-tools, where the finding goes.

Drafted: 2026-12-25
