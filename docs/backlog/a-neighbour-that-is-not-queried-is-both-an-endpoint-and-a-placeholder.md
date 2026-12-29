# A neighbour that is not queried is both an endpoint and a placeholder

**Observed:** The Zyxel GS1915-26HPv2 reports one neighbour by LLDP at its port 23, by the
neighbour's chassis MAC address, and its forwarding table holds that MAC address as learned at the
same port. The neighbour is not queried. From the recordings, the inventory founds an endpoint of
that MAC address, known by its `learned-mac`, and the topology ends the one-sided link of the
report at a placeholder of its `chassis-id`. So one device shows twice: as an endpoint without a
link, since port 23 is an uplink, and as the placeholder at the link. A report finds a device by
the identifiers that device holds, and the endpoint holds the MAC address as a `learned-mac`, not
as a `chassis-id`; so no rule joins the two.

The pins `recorded_zyxel_forwarding_table_gives_its_endpoints` of
`crates/mod-inventory/tests/endpoints.rs` and of `crates/mod-topology/tests/forwarding.rs`, and
`r4_the_recorded_neighbour_that_is_not_queried_is_a_placeholder_at_a_one_sided_link` of
`crates/mod-topology/tests/links.rs`, show it.

Whether that is the double that API-endpoints-continued-by-their-device rejects as "one device
shown twice", or right because a placeholder names the end of a link and no device, is not
decided. Ticket 11 of endpoints-from-mac-and-arp-tables found it on 2026-12-29 and fixed nothing.

Candidates, for the human to weigh:

- a report whose chassis ID is the `learned-mac` of exactly one endpoint ends its link at that
  endpoint, and founds no placeholder;
- the two stay apart, and an ADR says why an endpoint and a placeholder of one MAC address are no
  double.

**Where:** clause 22 of
[API-devices-merge-by-identifier-strength](../adr/API-devices-merge-by-identifier-strength.md), the
lookup of a neighbour in `crates/mod-topology/`; clauses 4 and 5 of
[API-endpoints-continued-by-their-device](../adr/API-endpoints-continued-by-their-device.md); G-5.
