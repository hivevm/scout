# A device that answers again before a derivation without it is told apart

**Observed:** Under the plan `docs/plan/subject-data-lifetime/`, the subjects of a device end, so
no stored observation reads into a sighting of it. Clause 37 of
[API-subject-data-ends-after-absence](../adr/API-subject-data-ends-after-absence.md) has it leave
the devices at the first derivation without such an observation. Where the derivation after the
prune fails, clause 35 leaves the scope marked, and the device stays in the inventory. When the
device answers again before a derivation without it has run, the next derivation does not give
it the identifier it had: it comes back told apart, as `lab/engine-id=e1~2`. No document names
this case.

The review of ticket 02 of that plan found it by a probe, and the session that answered the
review saw it again in a throwaway edit of
`a_device_that_left_comes_back_with_its_identifier_a_new_time_first_seen_and_no_alias` in
`crates/mod-inventory/tests/identity.rs`. The edit derived the return from the inventory before
the device left, without the derivation in which it left. The device of e1, which had merged the
device of S as an alias, came back as `lab/engine-id=e1~2`, not `lab/engine-id=e1`.

Candidates, for an ADR to weigh:

- the derivation reads the device as continued where its sighting holds the identifier it had;
- the known limits state the case, as the price of a derivation that failed.

**Where:** `devices_of` in `crates/mod-inventory/src/names.rs`;
`crates/mod-inventory/src/identity.rs`; clauses 35 and 37 of
[API-subject-data-ends-after-absence](../adr/API-subject-data-ends-after-absence.md).
