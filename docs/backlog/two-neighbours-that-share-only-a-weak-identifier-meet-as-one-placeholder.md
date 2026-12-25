# Two neighbours that share only a weak identifier meet as one placeholder

**Observed:** `mod-topology` keys a placeholder by the best identifier of a report alone, by the
rating of `strength` in `core-model`. Two reports of neighbours that no device of the inventory
holds, and that share only a weak identifier, such as one management address, meet as one
placeholder, also where their names differ. The placeholder then stands for two devices and
gathers the identifiers of both. G-5 says weak identifiers alone never merge two devices, and the
placeholders do not keep that rule. The questions of step 2.1 of the plan of the spec
neighbour-reports found it on 2026-12-25 by reading the code; no device has shown it. Ticket 01 of
that spec takes the realistic cases out, the shared unspecified and link-local addresses. What is
left is two neighbours that announce the same routable address, such as a shared virtual address.

The maintainer chose on 2026-12-25 to leave it out of that spec (its question 7). A fix decides
how a placeholder is identified and listed: by a medium or strong identifier, or by weak ones that
do not contradict, such as different names. That touches the placeholders of
ARC-topology-derives-after-the-inventory and their REST lists, and needs a decision of its own.

**Where:** `placeholder` and `Built::add` in `crates/mod-topology/src/lib.rs`; `strength` in
`crates/core-model/src/kinds.rs`.
