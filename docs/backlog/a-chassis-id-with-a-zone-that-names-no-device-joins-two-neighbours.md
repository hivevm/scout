# A chassis ID with a zone that names no device joins two neighbours

**Observed:** `identifier::names_no_device` in `core-model` parses a value as an IP address, and an
IPv6 address with a zone, such as `fe80::1%eth0`, parses as none. So such a chassis ID counts as a
value that is no address, which names its device, and it stays an identifier of a neighbour. Two
neighbours named `x` and `y` that both announce it, and no management address, meet as one
placeholder keyed by that chassis ID. `identifier::canonical` keeps the value as it is too, so the
two functions read a zoned value alike today, and a fix must keep them alike.

The SNMP adapter writes a chassis ID of the subtype network address as an `IpAddr`, from
`lldp::FAMILY_IPV4` or `lldp::FAMILY_IPV6`, and an `IpAddr` prints no zone. It writes a chassis ID
of the subtype MAC address in its colon form, and one of any other subtype as the text the device
sends, so only a device that sends such text gives a zone. The design revision of the spec
neighbour-reports put the case into ticket 07 of the revision of 2026-12-25, and its review
round 1 moved it out on 2026-12-25: it is a parse, not a comparison in canonical form on one side
only. No probe was run and no device has shown it.

A probe that decides a fix: given two neighbours named `x` and `y` that both announce the chassis
ID `fe80::1%eth0` and no management address, when the topology is derived, then the placeholders
are `name:x` and `name:y`, and neither holds a chassis ID.

**Where:** `names_no_device` and `canonical` in `crates/core-model/src/kinds.rs`; `neighbour_ids`
in `crates/mod-topology/src/lib.rs`; `chassis_id`, `network_address`, and `ip` in
`crates/adapter-snmp/src/neighbours.rs`.
