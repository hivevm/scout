# CONTRIBUTING calls scripts/lib/ the library copies it no longer holds

**Observed:** The tree of `CONTRIBUTING.md` says of `scripts/` that it holds "their library copies
under lib/" (`:80`). The two files of `scripts/lib/` were copies of the library of template
release v0.14.3 until `1e5f67f` (#112). Since then they are the project's own: the header of
`scripts/lib/git.sh` and of `scripts/lib/rules.sh` each say "the project's own scripts", and
neither copies a file of the template. A reader who takes the line at its word looks for a
source to keep them in step with, and finds none.

**Where:** `CONTRIBUTING.md:80`, the comment on `scripts/` in the tree of the repository.
