# An address stored before the adapter left it out is still listed

**Observed:** The SNMP adapter leaves an unspecified or loopback address of a device out where it
reads it (`of_device` in `crates/adapter-snmp/src/read.rs`). Observations stored before that filter
still hold such addresses. The recording by SNMPv2c of the Zyxel GS1915-26HPv2 is one: it holds an
address observation with `0.0.0.0` at interface index 20000, the recording by SNMPv3 none.
`mod-inventory` joins the held and the listed addresses of a device and filters nothing
(`crates/mod-inventory/src/output.rs`, where `addresses` is built), so the device derived from the
v2c recording most probably lists `0.0.0.0`. This was read, not run; a later complete list in the
recording could still replace the observation. No test of `mod-inventory` says whether a device may
list such an address. The review of ticket 01 of the revision of 2026-12-25 noted it.

A fix decides whether `mod-inventory` filters such addresses too, or whether a database written
before the filter is to be read as it stands, and pins the answer in a test on the v2c recording.

**Where:** `crates/mod-inventory/src/output.rs`; the R1 test of the v2c recording in
`crates/mod-inventory/tests/identity.rs`; `crates/simulator/recorded/zyxel-gs1915-26hpv2.v2c.hex`.
