# The header of nuc.toml names neither shell rule

**Observed:** The header comment of `nuc.toml` (lines 1 to 4) says that its `rules` turn on every
`hook/` rule of `nuc` and each rule of the list `nuc` carries for the template release. The
`rules` also name `shell/grep-q-pipefail` and `shell/sed-in-place` (lines 53 and 55), which that
list does not carry: each is off until the `rules` of `nuc.toml` name it, as the section on the
hooks in `CONTRIBUTING.md` says. The header names neither, so a reader of `nuc.toml` alone takes
the two for rules of the list.

Ticket 03 of triage-2026-12-29 (#164) named both rules in `CONTRIBUTING.md`; its criteria did
not ask for `nuc.toml`, and a session must not widen its ticket (NUC-large-work-is-planned §6).

**Where:** the header comment of `nuc.toml`, lines 1 to 4. Found by the review of ticket 03 of
triage-2026-12-29, decided by the maintainer's dispatcher by the review's recommendation.
