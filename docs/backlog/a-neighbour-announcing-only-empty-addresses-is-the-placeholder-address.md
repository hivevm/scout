# A neighbour announcing only empty addresses is the placeholder `address:`

**Observed:** A neighbour report with no chassis ID, no name, and a list of management addresses
that holds only empty strings gives a link to the placeholder `address:`, and its reporter's port.
`neighbour_ids` in `mod-topology` keeps an empty address: `identifier::names_no_device` is false
for a value that parses as no IP address. `placeholder_id` then writes it with an empty value. Every
such report, at any device, names that one placeholder, so their links all end at it. The
placeholder names no device: an empty string is not an address.

The review of ticket 02 of the spec neighbours-meet-their-device found it on 2026-12-26. That
ticket keeps the behaviour, pinned by
`a_neighbour_announcing_only_empty_addresses_keeps_its_link_placeholder_and_port`, and sends the
placeholder here (question 1 of the review, decided by its recommendation). Whether any source
sends such a list is not known: the SNMP adapter writes the addresses it parsed, but the
observation intake takes any source.

A fix decides whether an empty address is left out with what names no device
(API-devices-merge-by-identifier-strength §21), and so whether such a report then keeps only its
port, as a report with no identifier does. The pin changes with it.

**Where:** `neighbour_ids` and `placeholder_id` in `crates/mod-topology/src/lib.rs`;
`names_no_device` in `crates/core-model/src/kinds.rs`; the pin in
`crates/mod-topology/tests/links.rs`.
