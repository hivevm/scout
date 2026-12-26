# The link filter by a placeholder compares as written

**Observed:** Since ticket 03 of mapped-addresses, a link set by hand to the placeholder of an
address that no device holds lists that end as the placeholder of the address's canonical form. A
correction to `address:::ffff:192.0.2.10` thus lists its end as `address:192.0.2.10`, as the
placeholder list holds it. The filter of the links by an end compares the identifier as written.
So `GET /links?placeholder=address:::ffff:192.0.2.10` finds no link whose end is listed as
`address:192.0.2.10`, though the operator typed that identifier into the correction. The same
holds for an address with a zone, such as `address:2001:db8::10%eth0`. The spec of
mapped-addresses left the filter out of scope, beside the intake in canonical form (Q3 c).

**Where:** the `links` route of `crates/adapter-rest/src/routes.rs`, which builds the
`LinkFilter` of `crates/core-app/src/ports.rs` from the query; the stores that match `end` in
`crates/adapter-memory/` and `crates/adapter-sqlite/`.
