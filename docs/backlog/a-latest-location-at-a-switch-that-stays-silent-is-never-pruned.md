# A latest location at a switch that stays silent is never pruned

**Observed:** the bound of a latest location starts only when a derivation stores it as left
(clause 2 of [ARC-moves-kept-by-the-topology](../adr/ARC-moves-kept-by-the-topology.md)). At a
switch that fell silent, or that is no longer asked, that never happens. Scenario: endpoint E sits
at switch A port 5. A is taken out of service, or its address stops answering. A's forwarding list
stays in force (API-lists-in-force-by-order §8), and the prune keeps the latest stored state
however old (API-derive-per-wave §8). The link A port 5 to E stays, `Stale`. Clause 2 marks the
location placed while a link places its device there, so the repository never stamps it and no
prune deletes it. Years later the API still lists E's latest location with every address it
held. The same holds for the resolved addresses of a router that stays silent: its resolution
list stays in force, so clause 9 of
[API-endpoints-continued-by-their-device](../adr/API-endpoints-continued-by-their-device.md) lists
them without end.

The specification bounds the current location by "while the device is seen", and the
maintainer's point 24 of 2026-12-27 counts the retention "from when the device left it or was
last seen there". The review of the plan endpoints-from-mac-and-arp-tables, round 3, found the
case. The maintainer's recorded answers (points 14, 25, and 26) took such cases as named limits,
so the plan names it in both ADRs and in the spec's known limits. No rule of that plan bounds it:
the stale derived link shows the same port for as long (point 14), and a bound needs an end to
the lists of a silent subject, which touches G-17 and every stale link. It belongs with the
decision on removing devices (the entry on an endpoint no longer seen) before the system runs in
a network of personal devices.

**Where:** clause 2 of ARC-moves-kept-by-the-topology; clause 9 of
API-endpoints-continued-by-their-device;
the *Out of scope* of [API-lists-in-force-by-order](../adr/API-lists-in-force-by-order.md); the
entry [on a subject no longer asked](a-subject-no-longer-asked-keeps-its-lists.md), whose remedy
that ends a subject's lists bounds this case too.
