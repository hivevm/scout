# The topology scans every link for each placed link

**Observed:** Two steps of the topology's derivation scan every link once for each link or
endpoint that the forwarding tables place, so their cost grows with the square of the devices.
`Built::add_placed` looks through all links for one between the switch and the far device before
it adds a placed link. `listed` of the moves looks through all links for the one whose evidence
is the forwarding entries of a placed endpoint. The session that searched for the quadratic step
of the first run of the load test (ticket 01 of docs/plan/load-2026-12-30/) named both, and the
maintainer had them recorded here, so that ticket stayed with the identity rules.

A fix looks the links up by an index, by the devices of their ends and by their evidence.

**Where:** `Built::add_placed` in `crates/mod-topology/src/lib.rs`; `listed` in
`crates/mod-topology/src/moves.rs`.
