# An IPv4-mapped address in a recording reads back as another class

**Observed:** In ticket 09 of triage-2026-12-28, the review found that `Made::address` of
`crates/simulator/src/recording.rs` makes up an IPv4-mapped address such as `::ffff:169.254.0.7` or
`::ffff:127.0.0.7` as `2001:db8::n`, while `names_no_device` and `left_out_of_own` read an address
in its canonical form, so to them the real one is link-local or a loopback address. A recording read
back then gives a placeholder an address identifier and keeps in the own list the address made up
for a loopback one. An IPv4-mapped unspecified address, `::ffff:0.0.0.0`, is made up the same way
and so names a device read back. Other embedded forms were not looked at. The ticket's classes did
not name the form, so it was left out of that diff.

It does not block ticket 11 of endpoints-from-mac-and-arp-tables: the made-up value is a
documentation address, so nothing real is written; only the read-back differs. It is the exception
to the sentence of `docs/ARCHITECTURE.md` (`simulator record`) and of the module documentation of
`crates/app/tests/recording.rs` that a recording read back derives what the stored observations
derive, and to the sentence of the module documentation of `crates/simulator/src/recording.rs` that
an IP address is made up within the class its readers ask.

**Where:** `Made::address` in `crates/simulator/src/recording.rs`. A fix reads an address in its
canonical form before it picks the class, as the readers do, and makes up an IPv4-mapped one in
the class of the IPv4 address it embeds.
