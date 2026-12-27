# CONTRIBUTING names a ShellCheck check that nuc.toml does not have

**Observed:** `CONTRIBUTING.md:31` says "The checks `ShellCheck` and `Setup ShellCheck` of
`nuc.toml` additionally need ShellCheck". `nuc.toml` labels its two ShellCheck checks
"ShellCheck" (`:74`) and "Own ShellCheck" (`:174`); no check is labelled "Setup ShellCheck". The
review of ticket 05 of triage-2026-12-27b found it, a third case of the class that ticket took
up: a text that names what the take-up of the template removed or renamed. That ticket's
criteria bound it to its two comments, so it left the line.

**Where:** `CONTRIBUTING.md:31`.
