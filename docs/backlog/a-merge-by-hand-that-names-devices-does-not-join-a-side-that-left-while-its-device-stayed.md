# A merge by hand that names devices does not join a side that left while its device stayed

**Observed:** Under the plan `docs/plan/subject-data-lifetime/`, the operator merges devices S and
T by their device identifiers. The subject of T's switch then does not answer for longer than the
retention and ends, while the merged device stays by S's subjects. The merged device keeps T's
identifier as an alias, by
[API-devices-merge-by-identifier-strength §14](../adr/API-devices-merge-by-identifier-strength.md)
(`Earlier::new` and the holder in `crates/mod-inventory/src/names.rs`). When T's switch answers
again, it finds its identifier handed out and is named `T~2` by
[API-devices-merge-by-identifier-strength §13](../adr/API-devices-merge-by-identifier-strength.md)
(`fresh` in `names.rs`). The stored merge names T without `~2`, which the merged device holds
alone, so `merge_by_hand` in `crates/mod-inventory/src/identity.rs` finds one device and joins
nothing, in every later derivation. A probe of the second review of the plan, in a throwaway
copy of the tree, listed `S aka [T]` and `T~2` apart in three derivations in a row.

The correction stays stored (G-13) and stops joining, with no sign of it. A merge by hand whose
sides name identifiers joins the side in the first derivation after it answers again. The
operator can set the merge again, or name identifiers.

The maintainer decided on 2026-12-28 that the plan states this limit in clause 38 and the
Negative of API-subject-data-ends-after-absence and changes no rule of
API-devices-merge-by-identifier-strength here.

Candidates, for an ADR to weigh:

- an alias leaves a device once no stored observation shows it, so the side that answers again
  takes its identifier back;
- a merge by hand records the identifiers its devices held when it was stored, and matches them
  besides the device identifier;
- a mark on a merge by hand that joins nothing, as the entry on a merge waiting for its other
  side proposes.

**Where:** `merge_by_hand` in `crates/mod-inventory/src/identity.rs`; `Earlier::new` and `fresh`
in `crates/mod-inventory/src/names.rs`; clause 38 of
[API-subject-data-ends-after-absence](../adr/API-subject-data-ends-after-absence.md);
[API-devices-merge-by-identifier-strength §13](../adr/API-devices-merge-by-identifier-strength.md)
and
[API-devices-merge-by-identifier-strength §14](../adr/API-devices-merge-by-identifier-strength.md).
