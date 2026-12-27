# A merge by hand waiting for its other side is listed nowhere

**Observed:** Since ticket 04 of triage-2026-12-27d, a merge by hand one side of which matches no
device is stored and waits. `merge_by_hand` in `crates/mod-inventory/src/identity.rs:449-470`
joins the devices that hold either side now, and it joins none where they are fewer than two. In
each later derivation, the correction joins whichever device has come to hold an identifier of the
side that matched nothing
(`a_stored_merge_by_hand_joins_the_device_of_its_other_side_once_it_appears` in
`crates/mod-inventory/tests/identity.rs:2349`). Two things follow, and the operator sees neither:

1. Nothing lists a correction that waits.
   - Where the side that matches holds one device, no device names the correction:
     `a_merge_by_hand_of_one_device_with_none_leaves_it_until_the_other_appears`
     (`crates/mod-inventory/tests/identity.rs:2404`) holds that the device is the same as without
     it and lists no merge by hand.
   - Where the side that matches holds several devices, the device they become lists the merge by
     hand with both sides. Nothing in it says that one side matched no device.
   - The REST API has no inquiry of corrections. `crates/adapter-rest/src/routes.rs:41-84` stores
     a correction by `POST /api/v1/corrections` and reads none back.
2. The side that waits matches any identifier, a weak one included. A correction matches what a
   device holds (`touches` and `held`, `crates/mod-inventory/src/identity.rs:174-202`): each of
   its identifiers, an address it was asked at that no other device was asked at later, and the
   identifiers of the inventory it is named by. So a side that names an address joins the device
   that is asked at that address next, whichever device that is. A side that names a device by
   a typo joins a device that later comes to hold that identifier. No limit in time applies:
   pruning keeps the correction, as
   [no-test-holds-that-a-merge-by-hand-waiting-for-its-other-side-outlasts-pruning](no-test-holds-that-a-merge-by-hand-waiting-for-its-other-side-outlasts-pruning.md)
   says.

The maintainer decided on 2026-12-27 that such a merge stays stored and joins the device once it
appears. That it joins the devices of the side that matches at once, the dispatcher took by a
review's recommendation, and the maintainer let it stand on 2026-12-27. The whole-branch review of
feat/2026-12-27-devices-and-endpoints asked whether a waiting merge must be shown to the operator
(its question 3). The maintainer decided on 2026-12-27 that this pull request changes nothing and
that this entry records the gap.

Candidates, for an ADR to weigh:

- an inquiry of the corrections of a scope, each marked where a side matches no device;
- a mark on a device whose merge by hand waits for a side;
- a merge by hand whose waiting side names only weak identifiers, refused or held to the device
  that first comes to hold one of them after the correction was stored.

**Where:** `merge_by_hand` and `assign` in `crates/mod-inventory/src/identity.rs`; the routes of
`crates/adapter-rest/src/routes.rs`; clauses 18 and 19 of
[API-devices-merge-by-identifier-strength](../adr/API-devices-merge-by-identifier-strength.md).

Drafted: 2026-12-27
