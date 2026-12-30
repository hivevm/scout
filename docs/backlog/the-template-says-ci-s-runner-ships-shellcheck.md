# The template says CI's runner ships ShellCheck

**Observed:** A finding about the template
([NUC-template-learns-from-projects §1](../adr/NUC-template-learns-from-projects.md)). The
template's guide says the checks `ShellCheck` and its siblings need ShellCheck, "which the Dev
Container installs and CI's runner ships" (`CONTRIBUTING.md:33` of hivevm/nuc v0.18.0 and main,
read on 2026-12-30). The header of its `.github/workflows/checks.yml` says the same: ShellCheck
"ships preinstalled on the GitHub-hosted runner image" (`:13-14`), and a matrix stays on Linux
runners, "where bash and ShellCheck are at hand" (`:32`).

The two sides then run different releases. The Dev Container installs the package of its Debian
archive, 0.10.0 on 2026-12-30, and `ubuntu-latest` ships the package of Ubuntu 26.04, 0.11.0.
0.11.0 reports SC2329, which 0.10.0 does not, so a gate green in the Dev Container went red in
CI (pull request #178 of this project). No check of the template holds the two equal, and the
log of the job prints no release.

This project now installs ShellCheck 0.11.0 from its release on both sides, verified by a
SHA-256 beside the URL, and its pin check compares the release and the checksum (ticket 02 of
triage-2026-12-30b). It corrected its copies of both texts. A take-up of the template's guide or
workflow can write the old sentences again. The template can pin ShellCheck on both sides, or
say that the releases may differ and which one CI runs.

**Where:** hivevm/nuc, `CONTRIBUTING.md:31-33` and `.github/workflows/checks.yml:13-14` and
`:30-33`. Found by the pull request of ticket 01 of triage-2026-12-30 (#178), filed by ticket 02
of triage-2026-12-30b on the maintainer's decision of 2026-12-30 that the project corrects its
copies and tells the template.

Drafted: 2026-12-30
