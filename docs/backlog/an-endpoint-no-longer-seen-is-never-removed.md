# An endpoint no longer seen is never removed

**Observed:** an endpoint is a device of the inventory (API-endpoints-continued-by-their-device),
and
pruning deletes no device (API-derive-per-wave §8). Its MAC address and the time it was first
seen stay for ever after it left every table, also for a phone with a private MAC address seen
once. Its resolved addresses go with their entries, and its locations and moves with their
retention (ARC-moves-kept-by-the-topology); the device itself has no retention. The maintainer
accepted this on 2026-12-27 as a named limit of the spec endpoints-from-mac-and-arp-tables
(points 22 and 25). Removing a device is a rule of the inventory of its own weight: identifiers,
corrections by hand, and API-derive-per-wave §8 hang on it. It needs a decision of its own
before the system runs in a network of personal devices, under the specification's data
protection constraint.

**Where:** the devices of `crates/mod-inventory/`; the prune of `crates/adapter-sqlite/`; the
corrections by hand of API-devices-merge-by-identifier-strength; the known limits of the spec
endpoints-from-mac-and-arp-tables.
