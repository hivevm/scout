# A correction records no token that wrote it

**Observed:** A merge or a split sent to `POST /api/v1/corrections` becomes an
`inventory.correction/1` observation with `source.adapter = "rest"`, an empty collector, and its
own identifier as the run. Nothing names the token that wrote it, so no audit trail says who
merged or split two devices. The token is at hand in the request: the token layer puts it in the
request's extensions. Which field of `inventory.correction/1` carries it, and whether the log line
of the logging ticket carries it too, is a decision about the kind. The maintainer moved it to the
backlog on 2026-12-23, to be decided with the logging ticket (review of ticket 06).

**Where:** `observation` in `crates/adapter-rest/src/correction.rs`; the token layer in
`crates/adapter-rest/src/routes.rs`; `schema/scout/inventory/correction/v1/correction.proto`.
