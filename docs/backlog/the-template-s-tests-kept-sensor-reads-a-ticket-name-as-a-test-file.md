# The template's tests-kept sensor and its port in nuc read a ticket name as a test file

**Observed:** A finding about the template
([NUC-template-learns-from-projects §1](../adr/NUC-template-learns-from-projects.md)). The
`scripts/sensor-tests-kept.sh` of template release v0.14.3 takes any path with `test` or `spec`
in a segment for a test file. A branch that lands a ticket or deletes a backlog entry whose name
holds such a word, as in `tests`, `unspecified`, or `latest`, gets a finding whose only reason is
that the file is no test. This project changed its copy of the script and its self-test to leave
out `docs/plan/` and `docs/backlog/` at the root, and kept `docs/adr/` in.

`nuc sense tests-kept` of nuc 0.10.0 carries a port of the sensor that keeps the old reading. On
the branch of the change it still reports the deleted entry, while the script and `nuc gate` do
not. A later take-up of a template release has to keep this project's change or meet it.

The template can make the same cut in its script and in the port. It can also take the plan's and
the backlog's paths from where a project's ADR puts them, since a project may keep them elsewhere
or in the host's issues.

**Where:** `is_test_path` in `scripts/sensor-tests-kept.sh` and the cases after "a source file
is not a test" in `scripts/test-sensor-tests-kept.sh`, against the template's; the `tests-kept`
sense of `nuc`.

Drafted: 2026-12-25
