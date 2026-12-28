# No test holds that the device filter of locations and moves without a scope matches each scope

**Observed:** `LocationFilter` lets the routes of locations and moves filter by a device without
a scope. Its doc says that an identifier is unique within a scope only, so such a filter matches
that identifier in every scope. The contract test `locations_and_moves_are_stored_and_listed` and
the REST test `the_locations_are_filtered_by_a_device` filter by a device without a scope, but
each stores that identifier in one scope only, so neither holds the match in every scope. The
contract tests hold the like case for links (`an_end_without_a_scope_matches_in_every_scope`). The
review of ticket 08 of the spec endpoints-from-mac-and-arp-tables found it and left it to the
backlog.

A fix adds a contract test that stores locations and moves of one identifier in two scopes and
lists them by the device alone, and, if the route needs its own proof, a REST test of the same.

**Where:** `LocationFilter` in `crates/core-app/src/ports.rs`; `locations` and `moves` of the
Repository port and their contract tests in `crates/core-app/src/contract.rs`; the routes of
locations and moves in `crates/adapter-rest/src/routes.rs`.
