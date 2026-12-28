# The load test's option checks pass a number that wraps

**Observed:** `scripts/load-test.sh` checks `--devices`, `--seed`, and `--snmp-port` by the
pattern `^[0-9]+$` and checks the range of two of them in bash's arithmetic. That arithmetic wraps
at 64 bits, so `--devices 18446744073709551617` counts as 1 and passes, and a port beyond 2^64
passes the same way. A value with a leading zero is read as octal: `--devices 010` counts as 8,
and `--devices 09` prints bash's error "value too great for base" and then the script's message
that the value must lie from 1 to 65000, which 9 does. `--seed` passes the pattern alone; the
simulator refuses a seed beyond 64 bits only after the script started it. The checks date from
before ticket 09 of the spec endpoints-from-mac-and-arp-tables, whose review (round 2) found
them. That ticket bounded the digits of `LOAD_TEST_ENDPOINTS` and `LOAD_TEST_RUN_DEADLINE_S` and
left these three as they were.

A fix bounds the digits of each value before its arithmetic and reads it in base 10, as the
checks of `LOAD_TEST_ENDPOINTS` and `LOAD_TEST_RUN_DEADLINE_S` in the same script do.

**Where:** the checks after the options in `scripts/load-test.sh`.
