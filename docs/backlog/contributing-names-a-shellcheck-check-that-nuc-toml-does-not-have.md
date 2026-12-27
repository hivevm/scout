# CONTRIBUTING names a ShellCheck check that nuc.toml does not have

**Observed:** `CONTRIBUTING.md:31` names "The checks `ShellCheck` and `Setup ShellCheck`" of
`nuc.toml` as those that need ShellCheck. `nuc.toml` labels its two ShellCheck checks
"ShellCheck" (`:74`) and "Own ShellCheck" (`:174`); no check is labelled "Setup ShellCheck". The
take-up of template release v0.16.0 (c6d31bd) brought the sentence and a table of that label.
The close of the template setup (704bec6) removed the table and left the sentence. The review of
ticket 05 of triage-2026-12-27b found it, a text that names what is gone, as that ticket's two
comments do. The ticket changes nothing but its two comments, so it left the line.

**Where:** `CONTRIBUTING.md:31`.
