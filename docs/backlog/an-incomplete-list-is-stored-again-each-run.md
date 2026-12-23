# An incomplete list of several entries is stored again in every run

**Observed:** The repository compares an incomplete entry alone with the last stored observation
of its key (scope, subject, kind). In an incomplete list of two or more entries, that last
observation is the entry stored just before it, its neighbour in the same list, so each entry
differs and is stored. A device whose table is cut off in every run therefore stores its whole
incomplete list again in every run, though nothing changed. It was so before ticket 14, which
changed the comparison of complete lists only; the review of ticket 14 noted it as out of scope.
It costs storage and change records, not correctness: an incomplete list only adds.

A fix compares an incomplete list as well as a whole, for example each entry against the entries
stored since the key's last complete list.

**Where:** `store` in `crates/adapter-sqlite/src/lib.rs` and its counterpart in
`crates/adapter-memory/src/lib.rs`; the comparison stated in the port doc in
`crates/core-app/src/ports.rs`.
