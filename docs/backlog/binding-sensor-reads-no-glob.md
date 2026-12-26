# The binding ADRs sensor reads `crates/mod-*/` as a literal path

**Observed:** Since ticket 06 of the revision of 2026-12-23, the *Applies to* of
API-derive-per-wave and ARC-synchronous-core write `crates/mod-*/` in
backticks. The binding ADRs sensor compares a path as a literal prefix, so
`--path crates/mod-device/src/lib.rs` names neither ADR. Both still reach a session through the
prose list of `--sections`, because their lines hold prose besides the paths. An ADR whose
*Applies to* held only a pattern would reach nobody. The sensor was a script of template release
v0.14.3; `nuc sense binding-adrs` of nuc 0.13.0 reads the path the same way, and
`--path crates/mod-topology/src/lib.rs` names neither ADR there either.

The sensor can match a path that holds `*` as a glob, or a check can refuse a `*` in a path in
backticks.

**Where:** the `binding-adrs` sense of `nuc`, in hivevm/nuc-tools.

Drafted: 2026-12-23, sent as hivevm/nuc#154
