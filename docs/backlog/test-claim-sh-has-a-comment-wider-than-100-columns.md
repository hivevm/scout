# test-claim.sh has a comment wider than 100 columns

**Observed:** A finding about the template
([NUC-template-learns-from-projects §1](../adr/NUC-template-learns-from-projects.md)). The
comment of `.agents/skills/work-tickets/test-claim.sh:99` is 101 columns wide, in template
release v0.16.0. The rule `comments/width` of nuc 0.14.0 fails on it wherever `rules` of
`nuc.toml` names the rule. This project left the line as the template ships it, so its own
take-up of the rule waits for the template:
[nuc's comment width rule is not taken up](nuc-s-comment-width-rule-is-not-taken-up.md).

**Where:** `.agents/skills/work-tickets/test-claim.sh` of the template, in hivevm/nuc, where the
finding goes.

Drafted: 2026-12-26
