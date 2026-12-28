# A recording makes up a value that names no device as one that names one

**Observed:** `anonymize` in `crates/simulator/src/recording.rs` makes up a value by a rule that
does not keep every class the derivation reads, so a recording read back can derive devices,
identifiers, or links that the stored observations do not. Ticket 10 of
endpoints-from-mac-and-arp-tables kept the class of a MAC address that names no device by
`kinds::identifier::mac_names_no_device`: such a MAC address is made up as `03:00:00:00:nn:nn`,
which names no device either. That serves the forwarding and the resolution entries. Two cases
stay:

- An interface's MAC address or a neighbour's chassis ID that is a virtual MAC address of a
  router group. The readers ask `kinds::identifier::is_virtual_router_mac` only
  (`crates/mod-inventory/src/sighting.rs`, the arm of `identifier::MAC | identifier::CHASSIS_ID`;
  `neighbour_ids` in `crates/mod-topology/src/lib.rs`). The made-up `03:00:00:00:nn:nn` is no
  virtual MAC address, so it becomes an identifier where the real one was none.
- A link-local or a loopback address, made up as `192.0.2.n` or `2001:db8::n`. The readers ask
  `kinds::identifier::names_no_device` (`neighbour_ids` in `crates/mod-topology/src/lib.rs`, the
  reports of `crates/mod-discovery/src/lib.rs`) and `kinds::identifier::left_out_of_own`
  (`crates/mod-inventory/src/output.rs`). A made-up address of the documentation ranges is
  neither link-local nor loopback, so it names a device, or stays in a device's own list, where
  the real one did not.

On 2026-12-28 the dispatcher sent both here (point 47 (3) of its decisions, by the review's
recommendation of ticket 10).

A fix makes up each value within the class its readers ask: a virtual MAC address by one of the
same protocol, such as VRRP's `00:00:5e:00:01:nn`; a link-local address by a link-local one; and a
loopback address by a loopback one. It needs an answer of the maintainer, since such a made-up
value lies outside the documentation ranges that *Provenance* is read by today, and it must ship
a test that a recording read back derives the same devices and links as the stored observations.

**Where:** `Made::mac` and `Made::address` in `crates/simulator/src/recording.rs`, and `suspicious`
there for the forms it admits.
