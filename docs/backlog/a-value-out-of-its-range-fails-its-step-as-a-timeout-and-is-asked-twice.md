# A value out of its range fails its step as a timeout, and is asked twice

**Observed:** async-snmp 0.20.2 refuses an INTEGER or an Unsigned32 whose value lies outside its
range, under both decoding configurations. Its client records such an answer as a rejected
candidate and ends the request as a timeout (`src/error/timeout.rs` at the tag `v0.20.2`). Ticket
06 of proto-snmp-on-the-async-snmp-release showed it with a responder of its own
(`crates/adapter-snmp/tests/out_of_range.rs`): a Get of the spanning tree group and a GetBulk
step of a column each send their list incomplete, with a `collect.failure/1` of their step. The
reason of that failure reads "no answer within the timeout" (`session.rs:191`), and `answered` is
set.

Two effects follow:

- The library's text of the rejected candidate does not reach the failure. An operator cannot
  tell such a device from one that stops answering in the middle of a query, beyond `answered`.
  The proposed ADR API-proto-snmp-on-the-release accepts the stricter decoding as "an incomplete
  list with its reason", and Q-3 asks for the reason.
- The adapter sends a request again after a timeout while retries are left (`session.rs:181`),
  and its settings hold one retry (`lib.rs:57`). So it asks such a device twice for an answer
  that fails the same way, and waits out the timeout each time.

The review of ticket 06 found it. The ticket's criterion 4 allowed only files under
`crates/adapter-snmp/tests/`, so the entry comes on a branch of its own. The maintainer asked on
2027-01-01 that it be filed before ticket 05, which accepts the ADR.

**Where:** `crates/adapter-snmp/src/session.rs`, the retry after `Error::Timeout` and the reason
of a timeout; the candidate rejections of async-snmp's `Error::Timeout`.

Drafted: 2027-01-01
