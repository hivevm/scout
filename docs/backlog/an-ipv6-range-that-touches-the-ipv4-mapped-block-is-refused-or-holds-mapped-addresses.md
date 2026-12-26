# An IPv6 range that touches the IPv4-mapped block is refused or holds mapped addresses

**Observed:** since ticket 07 of the revision of 2026-12-25, `AddressRange::new` stores each end
in its canonical form and refuses a range whose ends then differ in family. Three cases follow
for a range of IPv6 that touches the block `::ffff:0:0/96` without lying in it.

- A range with one end in the block is refused. A prefix reaches this, not only a range written
  as `first-last`: `::/80` ends at the last address of the block, and so does `::8000:0:0/81`.
  The REST adapter accepted each as an exclusion before the ticket and answers 400 since, with
  the message "… is no address, range, or prefix".
- A scope stored before the ticket with such a range fails to load. `scopes` in the SQLite
  adapter then fails for every scope, and so does the start of every run. The REST adapter
  answers 500 without the cause. Writing the scope again under its name repairs it.
- A range with both ends outside the block and the block between them, such as `::/0`, is
  accepted. Its `contains` holds no address of the block, read in canonical form, while its
  `addresses()` yields them in mapped form. Only an exclusion is this wide: the limit of 65,536
  addresses bounds the allowed ranges and the start ranges. So an exclusion `::/0` kept a start
  address written in mapped form out before the ticket and does not keep its IPv4 address out
  since.

The review of ticket 07 found the three cases on 2026-12-26 by probes in a copy of the tree. No
stored scope has shown one.

A fix decides whether `AddressRange::new` refuses every IPv6 range that touches the block,
whether the REST adapter names the reason, and whether one stored range that fails to load may
fail the listing of every scope. The last touches `crates/adapter-sqlite/src/`, which
DEV-agent-harness-of-three §11 keeps with the human.

**Where:** `AddressRange` in `crates/core-model/src/scope.rs`; `parse_range` in
`crates/adapter-rest/src/json.rs`; `StoredRange::into_range` and `scopes` in
`crates/adapter-sqlite/src/settings.rs`.
