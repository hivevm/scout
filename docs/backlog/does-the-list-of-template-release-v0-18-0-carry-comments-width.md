# Does the list of template release v0.18.0 carry comments/width?

**Observed:** The header of `nuc.toml` says its `rules` are every `hook/` rule, each rule of the
list nuc carries for the template release, and `shell/sed-in-place` and `shell/grep-q-pipefail`,
which that list does not carry. `comments/width` is in `rules` too: 9e3a2123 held every comment
line to 100 columns by it, and 543ee316 turned on the rules of NUC v0.18.0. Whether the list of
v0.18.0 carries `comments/width` is not confirmed: nuc 0.16.2 prints no list. If it does not, the
header, `CONTRIBUTING.md:65-66`, and `CONTRIBUTING.md:263-264` leave a third rule out. The review
of ticket 03 of triage-2026-12-30 (#180) asked it; the template's own `nuc.toml` of v0.18.0
answers it.

**Where:** the header of `nuc.toml` (`:1-5`); `CONTRIBUTING.md:65-66` and `:263-264`.
