# A failing run test also prints a tokio message about dropping a runtime

**Observed:** In ticket 12, `a_run_over_a_router_lists_the_addresses_it_resolves` in
`crates/app/tests/run.rs` was made to fail by taking the inventory's change out. Beside its own
panic, tokio printed "Cannot drop a runtime in a context where blocking is not allowed". The
message was seen on the failure path alone. The review of ticket 12
confirmed it and found it not of that change. It hides nothing today, but it adds a second panic
message to the output of a failing test, and a reader may take it for the cause.

The cause is not traced. A candidate: the `Api` of the test is dropped while the panic unwinds,
and with it the tokio `Runtime` it owns, from a context where tokio forbids blocking, such as a
runtime that the `App` holds or a task still being served.

**Where:** `Api` and its field `_runtime` in `crates/app/tests/run.rs`; the same harness may stand
in other tests of `crates/app/tests/`. A fix makes a failing test print its own panic alone, for
example by shutting the runtime down in the background (`Runtime::shutdown_background`) when the
`Api` drops.
