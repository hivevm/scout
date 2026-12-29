# The recording check misses an IPv6 address that ends in `::`

**Observed:** `real_looking` in `crates/simulator/src/recording.rs`, which `suspicious` asks for
each token of an anonymized recording, leaves two addresses unreported:

- **An IPv6 address that ends in `::`.** Each word of a token is trimmed of `:`, `.`, and `-` at
  both ends; only a word that starts with `::` keeps that start (lines 933 to 937). A word such
  as `fd00::`, as an address whose last groups are zero is written, is trimmed to `fd00`, which
  has no two colons, parses as no address, and has no MAC shape. The check reports nothing, where
  the untrimmed word parses as an IPv6 address that is none of the made-up ones. A word with
  three groups of four digits in a row, such as `fd00:0000:0001::`, is reported, but as a MAC.
- **A second address in a token.** A token keeps its spaces, so it may hold several words. The
  loop over its words (lines 961 to 980) returns at the first word that parses as an IPv4 or IPv6
  address, with nothing where that one is made up. An address the check reports on its own is
  not read in a later word of the same token, such as the second of `192.0.2.1 198.51.100.1`.

Both are read in the code, not run. Ticket 05 of triage-2026-12-29 (#166) changed this function
for an IPv4-mapped address; its criteria did not ask for these, and a session must not widen its
ticket (NUC-large-work-is-planned §6).

**Where:** `real_looking` in `crates/simulator/src/recording.rs`, its trim of the words and its
loop over them. Found by the review of ticket 05 of triage-2026-12-29, decided by the
maintainer's dispatcher by the review's recommendation.
