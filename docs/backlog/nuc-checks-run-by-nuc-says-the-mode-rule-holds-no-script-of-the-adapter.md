# NUC-checks-run-by-nuc says the mode rule holds no script of the adapter

**Observed:** A finding about the template
([NUC-template-learns-from-projects §1](../adr/NUC-template-learns-from-projects.md)). The rule
`shell/mode` holds the mode 100755 of a tracked script of the GitHub adapter,
`.github/scripts/*.sh`, as well as of a skill's and of a project's own script
(`nuc explain shell/mode`, nuc 0.16.2). The *Enforcement* of
[NUC-checks-run-by-nuc](../adr/NUC-checks-run-by-nuc.md) leaves the adapter's scripts out:

- it says the rule holds the mode of each script of a skill (clause 6), though clause 6 binds the
  scripts of the adapter too;
- its list of what the review holds counts "the mode under `.github/scripts/`" among what no rule
  of `nuc` reaches of clause 6, which nuc 0.16.2 does reach.

The project must not edit a `NUC-` ADR ([NUC-base-is-fixed §1](../adr/NUC-base-is-fixed.md)). The
maintainer's triage of 2026-12-30 narrowed the entry
the-mode-rule-is-said-to-hold-no-script-of-the-adapter to this half and left it for the next
design revision to draft as a finding for the template. The project's half, in `CONTRIBUTING.md`,
became ticket 03 of docs/plan/triage-2026-12-30/.

**Where:** the *Enforcement* of `docs/adr/NUC-checks-run-by-nuc.md`, lines 176 and 177 (the rule
`shell/mode`) and line 190 (the list of what no rule reaches), as on e12adca9. Found by the review
of ticket 03 of triage-2026-12-29 (#164).

Drafted: 2027-01-01
