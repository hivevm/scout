# Ticket: An observation's scope is not checked at the intake

<!-- Filed on 2026-12-27 from the backlog entry an-observation-s-scope-is-not-checked-at-the-intake,
     by the maintainer's triage of that day, without a spec. The maintainer moved the finding to
     the backlog on 2026-12-23 (review of ticket 06, round 2, problem C) and decided it becomes a
     ticket once names are types (ticket 03 of revision-2026-12-23b, landed as d978aef). -->

## What to build

`Core::submit` takes an observation in any scope. It holds the scope neither to the rule of a
scope's name (`core_model::Name`: 1 to 64 letters, digits, `.`, `_`, `-`) nor to a defined scope.
A device identifier holds its scope before a `/`, so a scope such as `a/b` makes identifiers that
read two ways. The REST adapter checks a correction's scope against both itself, with 400 and 422;
the observations of a collector take the same port unchecked.

The session makes the intake port hold every observation of a batch to both rules, in the intake
of `core-app` (`validate` and `take_in` of `RunIntake for Core`), beside the checks of an
identifier, a scope, a subject, and a kind it makes today:

- a scope that is not empty and breaks the rule of `Name` is refused;
- a scope that is a valid name and is not defined is refused.

The port reports each as the `IntakeError::Invalid` it has, with the index of the observation and
a reason of its own. An empty scope keeps its reason `no scope`. The type of the port's error does
not change, and neither does any answer of the REST adapter: it keeps its own check of a
correction's scope, with 400 for a name that breaks the rule and 422 for a scope not defined.
`validate` holds no repository, so the defined scopes are read in `take_in`; a failed read is
reported as the `IntakeError::Store` the port has.

The maintainer decided on 2026-12-27 that the wider meaning of `IntakeError::Invalid` is no change
of the port's error: an undefined scope is reported by the same variant, its type, its fields, and
its map to 400 stay unchanged, and no answer of the REST adapter changes. The maintainer's stop
does not fire on it. The session may adapt the doc comment of the variant to the wider meaning.

Existing tests submit into scopes they never define, such as `lab` and `office` in
`crates/app/tests/golden_path.rs`, and in `lists.rs`, `topology.rs`, `sqlite.rs`, and `rest.rs`
(`three_switches`) beside it.
Each such test takes a definition of its scope in its set-up, and no assertion of it changes. The
hand-off names each test so changed, with this reason.

## Acceptance criteria

- [ ] Given a batch whose observation at index 0 has the scope `a/b`, when it is submitted, then
  the intake refuses it with `IntakeError::Invalid { index: 0, .. }` and stores nothing.
- [ ] Given a batch whose observation at index 0 has a valid name as its scope that is not
  defined, when it is submitted, then the intake refuses it with `IntakeError::Invalid` at index
  0 and stores nothing.
- [ ] Given a batch whose observations are all in a defined scope, when it is submitted, then the
  intake stores it as before.
- [ ] Given an observation without a scope, when it is submitted, then the intake refuses it with
  `IntakeError::Invalid { index: 0, reason: "no scope" }`, as
  `an_observation_without_a_scope_is_refused` holds today.
- [ ] Given the tests of `crates/app/tests/rest.rs` and `crates/adapter-rest/` for a correction
  with an invalid scope (400) and one not defined (422), when they run, then they pass with their
  assertions unchanged; a change of `rest.rs` is one of set-up, as criterion 7 allows.
- [ ] Given `IntakeError` in `crates/core-app/src/error.rs`, when
  `git diff <base> -- crates/core-app/src/error.rs crates/adapter-rest/` runs, then it shows no
  changed variant of `IntakeError` besides its doc comment, and no changed status of the REST
  adapter.
- [ ] Given the existing tests, when the suite runs, then each passes; a test the diff changes
  changes its set-up only, by a definition of its scope.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass.

## Read first

- Touches: `crates/core-app/src/core.rs` (`validate`, `ObservationIntake for Core`, and
  `RunIntake for Core`, which calls `validate` for the batches of a run),
  the doc comment of `IntakeError::Invalid` in `crates/core-app/src/error.rs`, and the tests of
  the intake under `crates/app/tests/` (`golden_path.rs`, `lists.rs`, `topology.rs`, `sqlite.rs`,
  `rest.rs`), each found anew by a search for `.submit(` before the work.
- Read only: the rest of `crates/core-app/src/error.rs` (`IntakeError`);
  `crates/core-model/src/name.rs` (`Name::new`, the rule of a name); `correct`, `defined`, and
  `From<IntakeError> for Failure` in `crates/adapter-rest/src/routes.rs`, which map `Invalid` to
  400.
- The ADRs that bind the paths, by `nuc sense binding-adrs --sections` with a `--path` for each.
  API-derive-per-wave names the observation intake and `Core`; API-rest-on-axum-with-tokens
  decides the 400 and the 422 of a correction's scope; API-devices-merge-by-identifier-strength
  decides the device identifier that holds the scope before its `/`.
- The glossary: scope, observation, collector.
- The seam: the intake port, through `Core::submit` of `app::in_memory()` in
  `crates/app/tests/golden_path.rs`, whose refusals of an observation without a scope, subject,
  or kind are the golden path.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10, with the maintainer's stop below:

- The tests decide criteria 1 to 5 and 7: the new cases of the intake and the existing suite. A
  search of the diff decides criterion 6, and the gate criterion 8.
- The scope is the check of one port and the set-up of tests that use it. A wrong result costs one
  revert.
- It touches nothing DEV-agent-harness-of-three keeps with the maintainer: no ADR and no
  `docs/SPECIFICATION.md` (DEV-agent-harness-of-three §1), and no code that stores, encrypts,
  decrypts, assigns, or hands out credentials (DEV-agent-harness-of-three §11). It counts as one
  ticket under the cap of three (DEV-agent-harness-of-three §9).
- A wrong result shows as a red test, a batch in an undefined scope that is stored, a changed
  status of the REST adapter, or a changed assertion of an existing test. The revert undoes it.
  The new cases of the intake and the unchanged tests of the REST adapter prove it right.
- Stop (the maintainer's): the session writes what it found here and hands off to the maintainer
  where the port's error would change, a variant of `IntakeError` or its type included, where an
  answer of the REST adapter would change from its 400 or its 422, or where the work questions a
  clause of an ADR. The wider meaning of `IntakeError::Invalid` above is no such change, by the
  maintainer's decision of 2026-12-27.
- Stop: the session hands off likewise where an existing test would need more than a definition
  of its scope, or where the checks stay red after three attempts.
