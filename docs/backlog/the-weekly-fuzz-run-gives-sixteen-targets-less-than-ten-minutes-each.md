# The weekly fuzz run gives sixteen targets less than ten minutes each, and fails

**Observed:** the scheduled run of `.github/workflows/fuzz.yml` on `main` at beb6f541, on
2027-01-02, failed. No target found an input that fails. Each of the 16 targets ran its share
of the budget, 487 seconds. The workflow then failed on its own guard: "16 targets got 487
seconds each, not the ten minutes of OPS-rust-toolchain-gated-by-nuc §11: raise
FUZZ_BUDGET_SECONDS and timeout-minutes". It is the one run of the workflow that the host lists,
and the first after vlans-aggregates-and-spanning-tree added six targets on 2026-12-31
(`snmp_aggregates`, `snmp_bridge_ports`, `snmp_spanning_tree`, `snmp_spanning_tree_ports`,
`snmp_stacked_aggregates`, and `snmp_vlans`). The budget of 7,800 seconds holds 13 targets of
ten minutes. The design revision of 2027-01-02 found it in the runs
of CI on `main`; it lies outside that revision's spec, whose changes added no target.

The readings of ospf-and-bgp-neighbours add a target each by clause 16 of API-routing-neighbours,
so the shortfall grows with that spec.

**Where:** `.github/workflows/fuzz.yml`, `FUZZ_BUDGET_SECONDS` and `timeout-minutes` of the job
`fuzz`; OPS-rust-toolchain-gated-by-nuc §11.
