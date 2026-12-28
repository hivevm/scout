# Ticket: A recording makes up a value that names no device as one that names one

<!-- Filed on 2026-12-28 from the backlog entry
     a-recording-makes-up-a-value-that-names-no-device-as-one-that-names-one, by the maintainer's
     triage of that day (point 5, Q4 (a)), without a spec. The review of ticket 10 of
     endpoints-from-mac-and-arp-tables found it. The line numbers stand here as on c6b5a26. Every
     value here is a documentation value, but the made-up values the maintainer allowed; the VRRP
     prefix 00:00:5e:00:01 of RFC 5798 is no device's. -->

## What to build

`anonymize` in `crates/simulator/src/recording.rs` (`:683`) makes up a value by a rule that does
not keep every class the derivation reads. So a recording read back can derive devices,
identifiers, or links that the stored observations do not. Ticket 10 of
endpoints-from-mac-and-arp-tables kept one class: a MAC address that names no device
(`kinds::identifier::mac_names_no_device`) is made up as `03:00:00:00:nn:nn`, which names none
either (`Made::mac`, `:262-276`). Two cases stay:

- **A virtual MAC address of a router group.** An interface's MAC address or a neighbour's chassis
  ID that is one is read by `kinds::identifier::is_virtual_router_mac` alone (the arm of
  `identifier::MAC | identifier::CHASSIS_ID` in `crates/mod-inventory/src/sighting.rs`;
  `neighbour_ids` in `crates/mod-topology/src/lib.rs`). The made-up `03:00:00:00:nn:nn` is no
  virtual MAC address, so it becomes an identifier where the real one was none.
- **A link-local or a loopback address.** `Made::address` (`:292-311`) makes up every address in
  `192.0.2.0/24` or `2001:db8::/32`. The readers ask `kinds::identifier::names_no_device`
  (`neighbour_ids`; the reports of `crates/mod-discovery/src/lib.rs`) and
  `kinds::identifier::left_out_of_own` (`crates/mod-inventory/src/output.rs`). A made-up address of
  the documentation ranges is neither link-local nor loopback, so it names a device, or stays in a
  device's own list, where the real one did not.

The maintainer decided on 2026-12-28 (Q4 (a)) that the anonymizer makes up each value within the
class its readers ask, as a reading of the *Provenance* constraint, since none of these values
could name a device:

- **A virtual MAC address** as a VRRP one, `00:00:5e:00:01:nn` (RFC 5798, section 7.3), the same
  real value by the same made-up one. The other MAC addresses that name no device stay
  `03:00:00:00:nn:nn`.
- **A link-local address** as a link-local one: an IPv4 one in `169.254.0.0/16`, an IPv6 one in
  `fe80::/10`.
- **A loopback address** as a loopback one: an IPv4 one in `127.0.0.0/8`, and IPv6 `::1` as itself.
- **`suspicious`** (`:840`) admits these forms and no other new one: the documentation of its
  shapes (`:811-816`) names them.
- **The module documentation** (`:9-28`) and the paragraph of `docs/ARCHITECTURE.md` on the
  recording (`:411-419`) name the classes kept.

A recording read back then derives the same devices, identifiers, and links as the stored
observations. The two committed recordings of the Zyxel, under `crates/simulator/recorded/`, do not
change: they are anonymized already, and this ticket runs no anonymizer on real data.

Ticket 11 of endpoints-from-mac-and-arp-tables
(docs/plan/endpoints-from-mac-and-arp-tables/11-the-zyxel-s-tables-are-recorded.md), which records
the maintainer's switch with this anonymizer, follows this ticket: the decision has this one land
first, and that ticket names this one under *Blocked by*.

## Acceptance criteria

- [ ] Given stored observations whose interface MAC address and a neighbour's chassis ID are a
  virtual MAC address of a router group, when they are anonymized, rendered, and read back, then
  the inventory and the topology derive the same devices, identifiers, and links, of every state,
  as from the stored observations, the values replaced by the made-up ones.
- [ ] Given stored observations with a neighbour's management address that is link-local, IPv4
  and IPv6, and a device's own addresses that hold a loopback and a link-local address, when they
  are anonymized, rendered, and read back, then the same holds.
- [ ] Given the cases of the first two criteria against the anonymizer as it stands, when they
  run, then each fails: they are seen to fail before the change.
- [ ] Given the anonymized observations, when `suspicious` reads them, then it finds nothing; and
  given a real-looking value of each new form that has one outside its made-up range, such as a
  link-local address with a host part the anonymizer does not make, when it reads it, then it
  finds it. A real VRRP MAC address left as the device gave it passes `suspicious`, since a real
  one and a made-up one have the one form `00:00:5e:00:01:nn`; this is accepted by the reading of
  the decision, since such a value names no device.
- [ ] Given the three existing tests that pin the made-up value of a virtual MAC address, when
  they run, then each passes with its expected values changed by the decision, and no other
  existing test changes:
  - `a_recording_of_entries_derives_the_same_endpoints` of `crates/app/tests/recording.rs`
    (`:152`): the router group's MAC address is made up in the VRRP form, not as
    `03:00:00:00:00:02`;
  - `a_recording_makes_up_the_addresses_of_forwarding_and_resolution_entries` of
    `crates/simulator/tests/recording.rs` (`:961-968`): the router group's MAC address is made
    up in the VRRP form, and the all-zero one takes the number after the multicast one;
  - `a_recording_that_still_holds_a_real_mac_address_is_refused` of
    `crates/simulator/tests/recording.rs` (`:1045-1051`): `suspicious` no longer finds a VRRP
    MAC address, since a real one and a made-up one have one form, so that value leaves the
    findings the test expects and joins the values it admits.
- [ ] Given the committed recordings, when the tests of `crates/simulator/tests/recording.rs`
  run, then each passes, with no recording changed.
- [ ] Given the change, when `git diff --stat <base>` runs, then it lists
  `crates/simulator/src/recording.rs`, `crates/app/tests/recording.rs`,
  `crates/simulator/tests/recording.rs` for the two tests named above and for new cases,
  `docs/ARCHITECTURE.md`, and the deletion of this file, and nothing else.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass, the private values
  sensor and the secret scan among them.

## Read first

- Touches: `crates/simulator/src/recording.rs`: the module documentation (`:1-40`), `Made`
  (`:85`), `Made::mac` and `Made::address` (`:262-311`), and `suspicious` with its documentation
  (`:805-840`); `crates/app/tests/recording.rs`, `endpoints_and_derived_links` (`:101`) and
  `a_recording_of_entries_derives_the_same_endpoints` (`:137`);
  `crates/simulator/tests/recording.rs`, the two tests criterion 5 names (`:881`, `:1003`) and new
  cases; `docs/ARCHITECTURE.md`, the paragraph of `simulator record` (`:411-419`).
- Read only: `kinds::identifier` in `crates/core-model/src/kinds.rs`, `names_no_device` (`:176`),
  `is_virtual_router_mac` (`:193`), `mac_names_no_device` (`:217`), and `left_out_of_own` (`:238`);
  `docs/SPECIFICATION.md`, *Provenance* (`:200-206`); RFC 5798, section 7.3; RFC 3927, and RFC
  4291, sections 2.5.3 and 2.5.6, for the link-local and loopback ranges.
- The ADRs that bind the paths, by `nuc sense binding-adrs --sections` with a `--path` for each;
  API-devices-merge-by-identifier-strength §2 and §21 for the classes the readers ask.
- The glossary: *Endpoint*, *Link*, *Observation*.
- The golden path: ticket 10 of endpoints-from-mac-and-arp-tables, the class of a MAC address that
  names no device and the read-back test it added.
- The seam: the read-back test of `crates/app/tests/recording.rs`, which derives through
  `mod_inventory::Inventory` and `mod_topology::Links` from the stored and from the read-back
  observations.

## Blocked by

- docs/plan/triage-2026-12-28/08-the-term-derived-link-takes-its-wide-sense.md

## Mode

unattended, under NUC-large-work-is-planned §10:

- The read-back tests decide criteria 1 and 2, and their run against the anonymizer as it stands
  criterion 3. The tests of `suspicious` decide criterion 4, the three existing tests criterion 5,
  the tests of the recordings criterion 6, `git diff --stat` criterion 7, and the gate criterion
  8.
- The scope is the anonymizer, its tests, and one paragraph of the architecture. A wrong result
  costs one revert. Ticket 08 changes `docs/ARCHITECTURE.md` too, so it comes first.
- It touches nothing DEV-agent-harness-of-three keeps with the maintainer: no ADR and no
  `docs/SPECIFICATION.md` (DEV-agent-harness-of-three §1), since the maintainer decided the
  reading of *Provenance*, and no code that stores, encrypts, decrypts, assigns, or hands out
  credentials (DEV-agent-harness-of-three §11). It counts as one ticket under the cap of three
  (DEV-agent-harness-of-three §9).
- A wrong result shows as a recording read back that derives otherwise than the stored
  observations, a made-up value outside its class, a `suspicious` that admits a real-looking value,
  a changed committed recording, or a value in a test that is neither a documentation value nor one
  of the made-up forms. The revert undoes it. The read-back tests, red before and green after, prove
  it right.
- Stop: the session writes what it found here and hands off where a reader asks a class this
  ticket does not name; where a class has fewer made-up values than a recording may need, such as
  the 255 of a VRRP group, and the anonymizer would have to refuse or wrap; where a committed
  recording, or an existing test other than the three criterion 5 names, would have to change;
  where a value would need real data, or `SCOUT_PRIVATE_VALUES` set; or where the checks stay red
  after three attempts.
