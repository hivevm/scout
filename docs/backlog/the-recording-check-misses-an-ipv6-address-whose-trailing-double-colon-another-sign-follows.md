# The recording check misses an IPv6 address whose trailing `::` another sign follows

**Observed:** `real_looking` reads a word that ends in `::` as the IPv6 address it is, such as
`fe80:1::` (ticket 02 of triage-2026-12-30). A word whose `::` one more sign follows, such as
`fe80:1::.` or `fe80:1::-`, as at the end of a sentence, is trimmed of every `:`, `.`, and `-` at
its end, to `fe80:1`, which parses as no address and has no MAC shape. The check reports nothing.
The review of ticket 02 found it on 2026-12-30; that ticket asks for a word that ends in `::`
only, so the dispatcher sent this one to the backlog, as the review recommended.

A fix trims the signs after a trailing `::` and reads the word that keeps `::` beside the trimmed
one, as the word that ends in `::` is read. Every value here is a documentation value or one of a
reserved range that names no device.

**Where:** `real_looking` in `crates/simulator/src/recording.rs`; the tests of the check in
`crates/simulator/tests/recording.rs`.
