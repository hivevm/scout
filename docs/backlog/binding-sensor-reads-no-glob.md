# The binding ADRs sensor reads `crates/mod-*/` as a literal path

**Observed:** Since ticket 06 of the revision of 2026-12-23, the *Applies to* of
ARC-derivers-read-their-earlier-results and ARC-synchronous-core write `crates/mod-*/` in
backticks. `scripts/sensor-binding-adrs.sh` compares a path as a literal prefix, so
`--path crates/mod-device/src/lib.rs` names neither ADR. Both still reach a session through the
prose list of `--sections`, because their lines hold prose besides the paths. An ADR whose
*Applies to* held only a pattern would reach nobody.

The sensor can match a path that holds `*` as a glob, or a check can refuse a `*` in a path in
backticks.

**Where:** `adr_rule_paths` in `scripts/lib/adr.sh` and the match loop of
`scripts/sensor-binding-adrs.sh`, with a row in `scripts/test-sensor-binding-adrs.sh`.

Drafted: 2026-12-23, sent as hivevm/nuc#154
