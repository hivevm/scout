# A poll of a run gets no answer within 60 s while the server derives a large first run

**Observed:** During run 1 of the load test at 10,000 devices, one poll of `GET /runs/<id>` got
no answer within 60 s, and on the code before ticket 01 of docs/plan/load-2026-12-30/ five did at
5,000 devices. The load test tries a failed poll again, so the runs completed. The polls that got
no answer fell while the server derived; the session of that ticket did not find what holds the
requests back.

**Where:** the derivation of a wave, `Runner::next` → `derive_marked` in
`crates/core-app/src/run.rs`, and what the API's handlers wait for meanwhile.
