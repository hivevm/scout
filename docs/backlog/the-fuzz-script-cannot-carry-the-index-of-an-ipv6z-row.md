# The fuzz script cannot carry the index of an ipv6z row

**Observed:** The target `snmp_resolution` never gives the reader a row of
`ipNetToPhysicalTable` of the type `ipv6z(4)`. Such a row's index needs 23 arcs after its
column: the interface, the type, the length 20, and twenty octets of address and zone. The
script format of `crates/adapter-snmp/src/fuzzing.rs` gives an identifier either as the asked
one with up to 15 arcs more, or as up to 31 arcs of its own, and the column alone takes 10 of
those 31. So no input of the fuzzer reaches the branch of a zoned IPv6 address, and no seed
holds one. The branch cannot panic, since its slice of 16 octets stands behind the length 20,
and the agent test `an_address_of_another_type_is_sent_empty_and_a_zone_is_dropped` covers it.
The review of ticket 06 of endpoints-from-mac-and-arp-tables noted it; the script format is
ticket 01's, so it came here.

A fix lets an identifier of the script carry more arcs, for example up to 31 arcs more than the
asked one, and adds a seed with an `ipv6z` row.

**Where:** the identifier of the script in `crates/adapter-snmp/src/fuzzing.rs` (its module
documentation and its reading); the seeds in `crates/adapter-snmp/tests/fuzz/snmp_resolution/`.
