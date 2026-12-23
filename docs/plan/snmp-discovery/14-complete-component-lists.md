# Ticket: A complete list replaces the earlier one in the inventory and in the repository

## What to build

`mod-inventory` keeps three lists of a device that only grow, and it never reads whether a list
was read to its end:

- its components and chassis serial numbers, a union of all its sightings;
- its interfaces, a union by index, so an interface the device no longer has stays;
- its listed addresses, those of its latest answer that lists any, so a device that lists none
  keeps the old ones.

Once the SNMP adapter sends complete lists, the inventory follows them: a complete list of a
subject in a run replaces the earlier one, and an incomplete list only adds.

Ticket 08's criterion of a replaced stack unit (G-17) is split, as the maintainer decided on
2026-12-23: ticket 08 delivers the complete list, one list of one subject and run, and a list cut
off marked incomplete; this ticket holds the other half, that the complete list replaces the
earlier one, so the replaced unit is no longer listed.

The repository must let such a list arrive. It compares each observation with the last one of
its scope, subject, and kind, and drops it if the payload and completeness are equal. Each entry
of a list is an observation of that one key, so the comparison runs entry by entry: a list
`[X, M]` followed by a list `[M]` arrives with no second list at all, since `M` equals the last
stored payload, and the device keeps `X`. The spec asks that an unchanged state is not stored
again; for a list, its state is the whole list. The repository therefore compares a complete list
with the last complete list of its key, by the run that sent it, and stores it whole when it
differs. The memory adapter and the shared repository tests change with it, and so does the
SQLite adapter of ticket 02, which runs the same tests.

A table read to its end with no rows is a complete, empty list, and it must replace the earlier
list as any complete list does. Today it sends no observation, so it cannot. This ticket gives it
a form the adapters can send and the repository stores, within the observation as it is (for
example, one complete observation of the list's kind that names no entry), and the derivers read
it as a list with no entries. The SNMP adapter sends it for its component table in this ticket,
and for the neighbour tables in ticket 09; whether it also sends it for its empty interface and
address tables is left to the session of this ticket. `mod-topology` reads it for neighbours in
ticket 16.

## Acceptance criteria

- [ ] Given a stack of S1, S2, and S3, when a complete list names S1, S2, and S4, then the device
      lists S1, S2, and S4, and S3 is gone from its serial numbers and components.
- [ ] Given the same stack, when an incomplete list names only S1, then the device still lists
      S1, S2, and S3.
- [ ] Given a module removed and its slot empty in a complete list, then the module is no longer
      listed, and the change keeps its evidence.
- [ ] Given a device with interfaces 1, 2, and 3, when a complete list names 1 and 2, then
      interface 3 is gone; an incomplete list of 1 alone removes none.
- [ ] Given a device that lists addresses X and Y, when a complete list names Y alone, then X is
      no longer among its addresses.
- [ ] Given a stored complete list `[X, M]` of one subject and kind, when the next run sends the
      complete list `[M]`, then the repository stores it, and the inventory lists `M` alone.
- [ ] Given a stored complete list, when the next run sends the same list, then nothing is stored
      and the change list of the batch is empty.
- [ ] Given a stored complete list of one subject and kind, when the next run sends a complete,
      empty list of that key, then the repository stores it and hands it to the derivers as a
      list with no entries, and the inventory lists none of the earlier list's entries.
- [ ] Given a device that lists one module, when the next run reads its component table to its
      end with no row, then the module is no longer listed; a table not read removes none.

## Read first

- Touches: `crates/mod-inventory/`, `crates/adapter-memory/`, `crates/adapter-sqlite/`,
  `crates/core-app/` (the doc of the repository port), `crates/adapter-snmp/` (the empty
  complete list)
- Glossary: Complete list, Device, Evidence, Observation, Run, Sighting.
- The golden path in `docs/ARCHITECTURE.md`, and its sentence on when the repository stores an
  observation; the spec's sections *Device identity*, *Observation kinds*, and *Storage*.
- `output.rs` of `mod-inventory`, where the three lists are built.
- Seams: the deriver of the domain module, fed with generated observations; the repository port,
  through the shared repository tests of both adapters.

## Blocked by

- docs/plan/snmp-discovery/02-sqlite-repository.md
- docs/plan/snmp-discovery/08-snmp-inventory.md

## Mode

unattended —
- a test decides each criterion;
- the scope is the inventory's deriver and the repository's comparison of lists, behind their
  ports, and a wrong result costs one revert;
- it touches no credential code and fits under the cap of two;
- a wrong list shows in the criteria's tests, which prove it right, and both adapters run the
  same repository tests;
- stop: past three failing attempts at one criterion; or where the complete, empty list needs a
  change of the observation itself, its key or its envelope, beyond an added field. The session
  then writes its state here and hands off.
