# The simulator's forwarding tables grow with the square of the devices

**Observed:** `simulator serve --endpoints <k>` gives each device a forwarding table that holds
every other device, as ticket 09 of endpoints-from-mac-and-arp-tables asked. The tables grow with
the square of the devices: 1,000 devices with 2 endpoints each hold about 400 MB resident against
19 MB without endpoints, so the 50,000 devices of Q-5 do not fit in memory, and a run over them
would store about 2.5 billion forwarding observations. The load test with `LOAD_TEST_ENDPOINTS`
measures Q-5 with the tables at some thousand devices only. On 2026-12-28 the dispatcher kept the
work as the ticket words it (point 45 (1) of its decisions, by the review's recommendation) and
sent the linear table here.

A fix has each device learn only the devices of its LLDP neighbours, at the ports that face them
(ring and chord), so the tables grow linearly. Every ring port stays an uplink by clause 4 of
ARC-links-derived-from-forwarding-tables either way, since LLDP reports there. The fix must land
before the load test runs with `LOAD_TEST_ENDPOINTS` above some thousand devices.

**Where:** `tables` in `crates/simulator/src/lib.rs`, and the known limit of the `simulator`
entry of `docs/ARCHITECTURE.md`.
