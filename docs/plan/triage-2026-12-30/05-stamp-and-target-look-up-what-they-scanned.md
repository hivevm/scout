# Ticket: Stamp and target look up what they scanned

<!-- Filed on 2026-12-30 from the backlog entries
     stamp-scans-every-earlier-location-for-each-location and
     target-scans-every-link-for-each-link-with-a-port-that-resolves-to-no-interface, by the
     maintainer's triage of that day (group R, Q1 answered (a)), without a spec. The line numbers
     stand here as on e12adca9. -->

## What to build

Two steps of a derivation scan a whole list once per item, so their cost grows with the square of
the items. Neither shows in the load test, since the simulator queries every neighbour and leaves
no endpoint; both are hit in a real network:

- **`stamp`** (`crates/core-app/src/derive.rs:59-71`) gives each location a derivation stores
  the stamp of the latest location of the same device in `before`. For each location that is not
  placed, it scans all of `before` for the first location of that device that is not placed and
  has a stamp (`:64-68`). Endpoints that left are the locations not placed, and `before` holds
  every latest location, so the cost grows with the square of the endpoints.
- **`Built::target`** (`crates/mod-topology/src/lib.rs:605-637`) finds the link a link folds into
  by a scan of every link (`:618-631`). `Built::fold` calls it once for each link (`:644-645`). A
  link that may not fold, or whose ports all resolve, returns before the scan (`:610-612`). So
  the cost is the links with a port that resolves to no interface times all links. `may_fold`
  (`:389-397`) lets in an end at a device that does not report, so each link to a neighbour that
  is not queried, such as a phone or an access point that speaks LLDP, takes the scan.

The session makes both linear, each held by a count test as 6a3e7591 held the identity rules and
a409e143 held `Built::add_placed` and `moves::listed`:

- **`stamp`** looks `before` up by device once per call, for example by a map from each device
  to the stamp of its first location that is not placed and has one. Its result stays the same
  for every input, with several earlier locations of one device among them. Its signature stays,
  so its callers in `crates/adapter-memory/src/lib.rs` and `crates/adapter-sqlite/src/topology.rs`
  do not change.
- **`Built::target`** looks the links up by the port of their reporter, for example by an index
  built once per `fold` from each device and the key of its port to the links that end there. It
  keeps the rule it applies: the one compatible link that resolves the open end's port, at the
  same port of its reporter, else none.

Each count is test-only, as the probes of `crates/mod-topology/src/lib.rs` (`:100-120`) are: a
count of the earlier locations, or of the links, examined, or one per lookup of an index in their
place. No test reads the clock.

## Acceptance criteria

- [ ] Given a derivation's locations, each not placed, and `before` with one earlier location per
  device, when `stamp` runs over n and then 2n devices, then the count of earlier locations it
  examined grows at most 2.5 times. The test cites Q-5.
- [ ] Given the reports of n and then 2n switches, each with a link to a neighbour that does not
  report and whose port resolves to no interface, when the topology folds the links, then the
  count of links `Built::target` examined grows at most 2.5 times; and the test asserts the links
  it derived, an assertion that passes on the base as well. The test cites Q-5.
- [ ] Given the two count tests, when they run against the code as it stands on the base, with
  only the counts added, then each fails: each is seen to fail before its fix.
- [ ] Given `before` with a placed location of a device that has a stamp, then one of that device
  that is not placed and has none, then two that are not placed with different stamps, when
  `stamp` runs over a location of that device that is not placed, then it takes the stamp of the
  third: the first that is not placed and has one. The test is a pin, written before the fix: it
  passes on the base and after.
- [ ] Given the change, when the existing tests run, then they pass unchanged, among them the
  case of the contract `a_latest_location_is_stamped_when_first_left` against both adapters, the
  tests of `crates/mod-topology/tests/links.rs` and `moves.rs`, and the count tests of
  `crates/mod-topology/src/lib.rs` (`:955-975`).
- [ ] Given the change, when `git diff --stat <base>` runs, then it lists
  `crates/core-app/src/derive.rs`, `crates/mod-topology/src/lib.rs`, and the deletion of this
  file, and nothing else.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass.

## Read first

- Touches: `crates/core-app/src/derive.rs`, `stamp` (`:51-71`); `crates/mod-topology/src/lib.rs`,
  the probes (`:100-120`), `Built::may_fold` (`:389-397`), `Built::target` (`:605-637`),
  `Built::fold` (`:639-645`), and the tests of the probes (`:935-975`).
- Read only: the callers of `stamp` in `crates/adapter-memory/src/lib.rs` (`:150-161`) and
  `crates/adapter-sqlite/src/topology.rs` (`:54`); the case of the contract
  `a_latest_location_is_stamped_when_first_left` (`crates/core-app/src/contract.rs:1907-1955`).
- The ADRs that bind the paths, by `nuc sense binding-adrs --compact --path
  crates/core-app/src/derive.rs --path crates/mod-topology/src/lib.rs`;
  ARC-moves-kept-by-the-topology §2 for the stamp.
- The glossary: *Link*, *Location*, *Endpoint*, *Port hint*.
- `docs/CONVENTIONS.md`: "A test decides by what it sees, never by the clock".
- The golden path: a409e143 (the probes and their tests) and 6a3e7591 (the count of the identity
  rules).
- The seam: unit tests beside each function, with a count the test sees, as the probes'.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- The count tests decide criteria 1 and 2, and their run against the base criterion 3. The pin
  of `stamp` decides criterion 4, the existing tests criterion 5, `git diff --stat` criterion 6,
  and the gate criterion 7. No run of the load test is needed, and the session starts none.
- The scope is two functions and their tests. A wrong result costs one revert.
- It changes no ADR and not `docs/SPECIFICATION.md` (DEV-agent-harness-of-three §1). It touches
  no credential code and nothing under `crates/adapter-sqlite/src/`, which holds the credential
  store (DEV-agent-harness-of-three §11). It counts as one ticket under the cap of three
  (DEV-agent-harness-of-three §9).
- A wrong result shows as an existing test that fails, a stamp or a fold that differs from the
  one before the fix, or a count that still grows with the square. The revert undoes it. The count
  tests, red on the base and green after, and the unchanged suite prove it right.
- Stop: the session writes what it found here and hands off where a fix would change what an
  accepted ADR decides, the signature of `stamp`, a caller of it, or a result any existing test
  holds; where the fix of one function does not fit the session beside the other, which it says
  here, and lands neither alone, since the maintainer decided both as one ticket (Q1 (a)); or
  where the checks stay red after three attempts at one cause.
