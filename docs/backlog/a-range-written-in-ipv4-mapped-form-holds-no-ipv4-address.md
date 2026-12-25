# A range written in IPv4-mapped form holds no IPv4 address

**Observed:** a range, an exclusion, or a starting range may be written in IPv4-mapped form,
such as `::ffff:192.0.2.20`. The REST adapter accepts it, and `AddressRange` stores it as written,
as an IPv6 range. `AddressRange::contains` holds an address only of its own family. Since ticket
01 of the spec neighbour-reports, `mod-discovery` reads a report's addresses in canonical form,
so `::ffff:a.b.c.d` becomes `a.b.c.d`. It still compares them with job targets, reporters, ranges,
and exclusions as written. The review of that ticket found it on 2026-12-25 by probes at the
planner and at the derivation; no device has shown it.

- An exclusion in mapped form excludes no announced address. Ranges `192.0.2.1-192.0.2.30`, the
  exclusion `::ffff:192.0.2.20`, and a target that reports a neighbour that announces
  `::ffff:192.0.2.20`: the run plans a job at `192.0.2.20`. The base planned none for that
  neighbour, but it already planned one for a neighbour that announced `192.0.2.20`. So the hole is
  older, and the ticket widened it. It contacts an excluded address, a non-goal of Q-2.
- A device asked at a mapped address is queried again at its IPv4 address. A range and a starting
  range in mapped form beside the IPv4 range, the job at `::ffff:192.0.2.2` out, and a target that
  reports a neighbour at `::ffff:192.0.2.2`: the run plans a second job at `192.0.2.2`. One device
  is queried twice in a run, against the doc of `targets` and "one job per run" in the overview.
- `mod-topology` reads a neighbour's management address in canonical form, and a device's
  identifier as written. A device asked at `::ffff:192.0.2.10` holds the identifier
  `address:::ffff:192.0.2.10`. A neighbour that announces that address found it before the
  ticket, and gets a placeholder `address:192.0.2.10` since.
- A link set by hand reads a placeholder's identifier as written. A placeholder of a routable
  mapped address is now named in IPv4 form. A hand-set end `address:::ffff:a.b.c.d` neither meets
  the derived placeholder nor finds the device at `a.b.c.d`. The spec decided the hand-set links
  only for an identifier that names no device (ARC-hand-set-links-are-corrections §4).
- A chassis ID with a zone, such as `fe80::1%eth0`, parses as no address. So it does not count as
  an address that names no device, and it still joins two neighbours. The SNMP adapter writes no
  zone, and no criterion of the ticket asks for it.

The class is an address compared in canonical form on one side only. The review looked for it in
`mod-discovery` and `mod-topology`, not in `core-app`, the collector, or the adapters. A fix
decides the form of a range: `AddressRange` refuses a mapped form, or stores it in canonical form.
It touches the REST adapter's answers and the stored scopes, and needs criteria of its own. On
2026-12-25 the dispatcher decided, by the review's recommendation and under the maintainer's
instruction to go on autonomously, that it goes to the backlog and not into the ticket. The
maintainer may overturn that when API-devices-merge-by-identifier-strength is accepted.

**Where:** `AddressRange` in `crates/core-model/src/scope.rs`; `parse_range` in
`crates/adapter-rest/src/json.rs`; `targets` and `reports` in `crates/mod-discovery/src/lib.rs`;
`neighbour_ids` in `crates/mod-topology/src/lib.rs` and `device_of` in
`crates/mod-topology/src/by_hand.rs`; `canonical` and `names_no_device` in
`crates/core-model/src/kinds.rs`.
