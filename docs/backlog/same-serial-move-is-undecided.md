# Which of two devices with the same serial number moved is undecided

**Observed:** Since ticket 15, a correction by hand names devices by their fixed identifiers, so
two devices split by hand stay apart after one of them moves. Where serial number S answered at
A and at B, the merge was undone, and the undo then named the devices `S` and `S~2`, S answering
at C is a sighting nothing in the evidence gives to either of the two. `mod-inventory` gives it to
the device founded first, `S`, whichever one moved. If the device at B moved, `S` then holds A and
C, and `S~2` keeps B and its old state. Once another device takes B, `S~2` stands with no
address, and it stays so. The second review of ticket 15 ran this case. The maintainer accepted
it as a known limit on 2026-12-22 rather than block ticket 15 on it.

A rule that decides it needs evidence beyond the serial number, such as a base MAC, a chassis ID,
or the address the other device still answers at.

**Where:** `crates/mod-inventory/src/` (the rules that place a sighting); the section *Device
identity* of the spec snmp-discovery, which states that the device founded first gets the
sighting. The spec closed on 2026-12-25; its last text is `docs/plan/snmp-discovery/spec.md` at
5fcdd0d.
