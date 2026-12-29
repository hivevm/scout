# The mode rule is said to hold no script of the adapter

**Observed:** The rule `shell/mode` holds the mode 100755 of a tracked script of the GitHub
adapter, `.github/scripts/*.sh`, as well as of a skill's and of a project's own script
(`nuc explain shell/mode`, nuc 0.16.2). Two texts name its paths and leave the adapter's out:

- `CONTRIBUTING.md:116` says it fails on a tracked script `scripts/*.sh` or
  `.agents/skills/<name>/*.sh`.
- The *Enforcement* of [NUC-checks-run-by-nuc](../adr/NUC-checks-run-by-nuc.md) says the rule
  holds the mode of each script of a skill (clause 6, line 176), though clause 6 binds the
  scripts of the adapter too. Its list of what the review holds counts "the mode under
  `.github/scripts/`" among what no rule of `nuc` reaches of clause 6 (line 190), which nuc
  0.16.2 does reach.

The fix of the second touches the text of an ADR of the template, so it is also a finding about
the template ([NUC-template-learns-from-projects §1](../adr/NUC-template-learns-from-projects.md)).
Whether it becomes a ticket of the project, a finding for the template, or waits for a
normalization of the record is the maintainer's to decide. The first is the project's guide
alone.

**Where:** `CONTRIBUTING.md:116`, and the *Enforcement* of `docs/adr/NUC-checks-run-by-nuc.md`,
lines 176 and 190. Found by the review of ticket 03 of triage-2026-12-29 (#164), decided by the
maintainer's dispatcher by the review's recommendation.
