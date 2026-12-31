# A table cut off in a later column sends its unread values by their default

**Observed:** The SNMP reader reads a table column by column and stops at the first column cut
off. A row whose earlier column was read and whose later column was not is still sent,
incomplete, with the default of the value it lacks. A forwarding entry whose status column the
cut did not reach is sent with the status `other`. Ticket 01 of
`vlans-aggregates-and-spanning-tree` closed this for the VLAN tables alone. Its second review saw
the forwarding case in a test run. It did not search the interfaces, the addresses, the neighbour
tables, or the resolution table.

What such an entry does downstream depends on the list. Both points were read from the code, not
run:

- The inventory keys the components, the interfaces, and the VLANs, and takes for each key the
  entry of the latest place in the order stored (`Lists::add` in
  `crates/mod-inventory/src/output.rs`). An incomplete entry thus replaces the entry in force of
  the same key until the next complete list. An interface whose row the cut reached only in its
  first columns, for example, is sent with an empty operational state and an empty alias, and
  replaces the interface in force with them.
- A forwarding entry is keyed by nothing. The lists in force are the last complete list and every
  later list (`in_force` in `crates/core-model/src/lists.rs`), so an incomplete entry stands beside
  the entry in force of the same MAC address and replaces none. The topology and the inventory
  count only entries of the status `learned` or `self`, so an entry sent `other` places no
  endpoint and holds no MAC address. It still makes its reporter a forwarding device where it sets
  a MAC address (`placed` in `crates/mod-topology/src/forwarding.rs`).

**Where:** `table` in `crates/adapter-snmp/src/read.rs` and each list that reads it with several
columns; the forwarding entry in `crates/adapter-snmp/src/forwarding.rs`; the interfaces in
`interfaces` of `crates/adapter-snmp/src/read.rs`.
