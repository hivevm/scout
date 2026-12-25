# A link-local or mapped unspecified address still joins neighbours

**Observed:** The SNMP adapter leaves the unspecified address, `0.0.0.0` or `::`, out of the
management addresses a neighbour announces since 2026-12-25 (ticket 06 of the revision of
2026-12-25). Two kinds of address that several neighbours can share still arrive:

- a link-local address, of `169.254.0.0/16` or `fe80::/10`;
- the IPv4-mapped unspecified address `::ffff:0.0.0.0`, which `Ipv6Addr::is_unspecified` does not
  read as unspecified.

Two neighbours that announce the same one are joined by it in `mod-discovery`, and may meet as
one placeholder in `mod-topology`. The review of ticket 06 found both in the code and did not see
either on a device. A loopback address must stay, since the devices of the simulator live on
`127.0.0.0/8` and announce their neighbours there.

**Where:** `of_neighbour` in `crates/adapter-snmp/src/neighbours.rs`; `neighbour_ids` in
`crates/mod-topology/src/lib.rs`.
