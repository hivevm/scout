# A split by hand that names devices does not keep apart a side that left

**Observed:** Under the plan `docs/plan/subject-data-lifetime/`, the operator splits two devices
by their device identifiers, such as `lab/serial=890:S` and `lab/serial=890:S~2`: one serial
number at two addresses. The subject of one side then does not answer for longer than the
retention and ends, so its device leaves the inventory. When that side answers again, its
sighting continues no earlier device (`devices_of` in `crates/mod-inventory/src/names.rs`), so
it is on no side of the split (`side` in `crates/mod-inventory/src/identity.rs`). It joins the
other device by the identifier both share, and no device takes its old identifier again. The
split stays stored (G-13) and keeps nothing apart, in every later derivation, with no sign of
it. The same holds where both sides left and both answer again.

A probe of the third review of the plan, in a throwaway copy of the tree, listed one device
`lab/serial=890:S` at both addresses in three derivations in a row after the return, for one
side that left and for both. A split by hand whose sides name identifiers, there the two
addresses, kept the sides apart in the first derivation after the return.

The operator can set a split that names identifiers.

Candidates, for an ADR to weigh:

- a split by hand records the identifiers its devices held when it was stored, and matches them
  besides the device identifier;
- a mark on a split by hand that keeps nothing apart, as the entry on a merge waiting for its
  other side proposes for a merge.

**Where:** `side` and `split_forbids` in `crates/mod-inventory/src/identity.rs`; `devices_of` in
`crates/mod-inventory/src/names.rs`; clause 38 of
[API-subject-data-ends-after-absence](../adr/API-subject-data-ends-after-absence.md).
