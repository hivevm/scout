# The identity rules lack six tests, and no test cites their ADR

**Observed:** The proposed ADR API-devices-merge-by-identifier-strength records the rules by
which `mod-inventory` merges sightings into devices and names them. The first review of ticket 04
of the revision of 2026-12-25 checked each clause against the tests its *Enforcement* names, and
the second found the case of several devices. Six rules have no test of their own in
`crates/mod-inventory/tests/identity.rs`:

- a virtual MAC address of VRRP or HSRP as an LLDP chassis ID, which counts as no identifier
  (clause 2); the test `i5_devices_sharing_a_virtual_router_mac_are_not_merged` uses the kind
  `mac` alone;
- a medium identifier against a contradicting strong one, which gives two devices and a conflict
  on each (clauses 6 and 7);
- a sighting that shares identifiers with several devices: it joins the device that holds an
  address it was asked at, or else the device founded first, and each other device merges into
  that one, or stays apart where the two contradict, a split by hand keeps them apart, or both
  hold the same strong and medium identifiers and no address (clause 7);
- a sighting that shares an identifier with a device it contradicts, and is recognized by an
  address it was asked at as the device known by that address alone (clause 9);
- the identifier of a device whose first sighting was asked at no address: its scope, the first
  identifier of its subject, and its sysObjectID where known (clause 12);
- a correction by hand that names a device by an alias (clause 18); both tests of the clause name
  identifiers.

Each case ran in a probe outside the tree, and the code did as the ADR states. The ticket changed
no line outside a comment under `crates/`, so it added no test.

The ADR is proposed, so no `Verifies:` marker cites it yet, and the traceability check passes.
Once the maintainer accepts it, the check fails on an accepted ADR that no marker cites
(NUC-decisions-cite-tests §3). The acceptance therefore needs a marker first; one marker lets the
check pass. Each test its *Enforcement* names is to carry
`Verifies: API-devices-merge-by-identifier-strength`, and so are the six tests above once they
exist, so that each test names the decision it holds.

Related, by the same review (lesser finding 14):
`i3_one_engine_id_with_two_serial_numbers_is_two_devices_and_a_conflict_naming_both`, named for
clause 7, asserts only that the evidence of a conflict is not empty, not that it holds the
evidence of both devices.

**Where:** `crates/mod-inventory/tests/identity.rs`; the *Enforcement* of
`docs/adr/API-devices-merge-by-identifier-strength.md`; the contract test
`a_device_is_found_by_its_identifier_or_an_alias` of `crates/core-app/src/contract.rs` for
clause 16.
