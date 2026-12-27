# The template's setup close leaves CONTRIBUTING naming "Setup ShellCheck"

**Observed:** A finding about the template
([NUC-template-learns-from-projects §1](../adr/NUC-template-learns-from-projects.md)). The
template's guide says "The checks `ShellCheck` and `Setup ShellCheck`" of `nuc.toml` need
ShellCheck (`CONTRIBUTING.md:31` of hivevm/nuc v0.16.0, v0.17.0, and main). That is right in the
template, whose `nuc.toml` has a check labelled "Setup ShellCheck" (`:87` at v0.17.0).

The close of the template setup removes the three tables of `nuc.toml` whose label starts with
"Setup ", and the setup file's row in `CONTRIBUTING.md`, but not that sentence. In this project
the close (704bec6) left the guide naming a check that `nuc.toml` no longer has. The take-up of
v0.16.0 (c6d31bd) wrote the guide with the sentence, so a take-up of the template's guide brings
the sentence back after a project fixed it. Only c6d31bd was read; that every take-up overwrites
`CONTRIBUTING.md` is not confirmed.

The project fixes its own copy by ticket 01 of triage-2026-12-27c. The template's close can drop
or rewrite the sentence with the tables, or the guide can name the checks so that a close leaves
it true. No draft of this finding exists yet.

**Where:** the close of the template setup, `.agents/skills/setup-project/setup.sh --close` of
hivevm/nuc, and the template's `CONTRIBUTING.md:31`. Found by the review of triage-2026-12-27c,
round 1, question 1, decided by the maintainer's dispatcher by the review's recommendation.
