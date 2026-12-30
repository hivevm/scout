# The template's header of nuc.toml leaves no place for a rule a project names

**Observed:** 501c7536 wrote a sentence on the two shell rules the project names beside the
template's list into the header of `nuc.toml`; the take-up of v0.18.0 (cb441cb4) replaced the header
by the template's wording and dropped it. Ticket 03 of triage-2026-12-30 (#180) wrote the sentence
again. The template's header names the `hook/` rules and the list of the template release, and
leaves no place for a rule a project names beside them, so the next take-up is likely to drop such a
sentence again; until the template answers, a take-up keeps it by hand. A finding for the template
(NUC-template-learns-from-projects §1), from the review of that ticket.

**Where:** the header of `nuc.toml` (`:1-5`); the template's wording is the one cb441cb4 wrote.
