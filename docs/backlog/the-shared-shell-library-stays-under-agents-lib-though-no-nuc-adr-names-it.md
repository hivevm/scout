# The shared shell library stays under .agents/lib/ though no NUC- ADR names it

**Observed:** template release v0.19.0 removed `NUC-template-bash-moves-into-nuc` and the table
"ShellCheck" of `nuc.toml`, so no `NUC-` ADR names `.agents/lib/` any more. The project keeps
`bash.sh`, `root.sh`, and `selftest.sh` there as its own library, and `Own ShellCheck` lints them.
Its scripts lie under `scripts/` and `.github/scripts/`, and its other library under
`scripts/lib/`. A move of the library to `scripts/lib/` touches the 16 scripts that source it:
twelve under `scripts/` and four under `.github/scripts/`. The maintainer decided on 2027-01-01
to keep the library where it is for now, in the review of the take-up of v0.19.0 (question 2).

**Where:** `.agents/lib/`, the `source` lines of the 16 scripts, the table `Own ShellCheck` in
`nuc.toml`, and the core of `docs/ARCHITECTURE.md`, which names the library by its path.

Drafted: 2027-01-01
