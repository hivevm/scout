# The harness ADR names the frontier sensor by its removed path

**Observed:** The *Enforcement* of
[DEV-agent-harness-of-three](../adr/DEV-agent-harness-of-three.md) names the frontier sensor by
the path of template release v0.14.3, a script under `scripts/` that the take-up of v0.16.0
removed with the runner. The sensor now runs as `nuc sense plan-frontier`, and it lists the
claimable tickets as before. The ADR is accepted and was not superseded with the five of the
take-up, since its decision does not change (the spec nuc-v0-16-0, *Implementation decisions*,
closed by its design revision of 2026-12-27; `git show 06dea7b:docs/plan/nuc-v0-16-0/spec.md`).
The wrong path is a wording defect that no check reads, since the path stands in prose.

**Where:** the *Enforcement* of `docs/adr/DEV-agent-harness-of-three.md`, for the next
normalization of the record, which may restate an accepted ADR
(NUC-decisions-are-proposed-then-accepted §8).

Drafted: 2026-12-26
