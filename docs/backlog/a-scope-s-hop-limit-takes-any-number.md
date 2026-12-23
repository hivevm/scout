# A scope's hop limit takes any number

**Observed:** `PUT /api/v1/scopes/{name}` takes `hop_limit` as any `u32` and stores it. Nothing
reads it yet. A run that follows neighbours hop by hop up to that limit would take four billion
as given. The ticket that first reads the hop limit must bound it, and the API must refuse a value
over the bound with 400. The review of ticket 06 found this by reading (lesser finding 13).

**Where:** `parse_scope` in `crates/adapter-rest/src/json.rs`; `Scope::hop_limit` in
`crates/core-model/src/scope.rs`. No ticket of snmp-discovery names the hop limit yet.
