# The template admits no standing grant to land a ticket's branch whose hand-off binds its head

**Observed:** On 2026-12-26 the maintainer asked for a standing permission to push a ticket's
branch, open its pull request into `main`, merge it as a merge commit once its checks are green,
and delete the merged remote branch. The proposed
[DEV-agents-merge-bound-green-branches](../adr/DEV-agents-merge-bound-green-branches.md) carries
that grant as an extension of NUC-main-only-via-pr §2. That clause allows a standing instruction
only for the claim of a ticket, and its *Latitude* opens only that choice. A project ADR must not
supersede a `NUC-` ADR, and an extension must not contradict its clause (NUC-base-is-fixed §1).
So the ADR holds the grant back by its clause 7 until a release of the template admits it. Until
then the dispatching session asks once per batch, and a ready branch waits for the maintainer's
presence and holds a place under the harness ADR's cap. This is a finding about the template
(NUC-template-learns-from-projects §1). Its proposal: a project ADR that extends that clause may
grant the standing instruction, bound to a hand-off that binds the head, green required checks,
and no bypass of the ruleset. The update of a stale branch with `main` and the local release of the
claim are open questions for the template beside it.

**Where:** NUC-main-only-via-pr §2 and its *Latitude*; NUC-base-is-fixed §1; the `work-tickets`
skill, section 2; the harness entry of the `propose-adr` catalogue;
`docs/adr/DEV-agents-merge-bound-green-branches.md`, clause 7.

Drafted: 2026-12-26
