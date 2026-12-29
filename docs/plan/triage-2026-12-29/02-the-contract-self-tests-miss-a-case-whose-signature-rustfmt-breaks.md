# Ticket: The contract self-tests miss a case whose signature rustfmt breaks over lines

<!-- Filed on 2026-12-29 from the backlog entry
     the-contract-self-tests-miss-a-case-whose-signature-rustfmt-breaks, by the maintainer's
     triage of that day (a quick win), without a spec. The review of ticket 03 of
     triage-2026-12-28 found it. The line numbers stand here as on ea144e91. -->

## What to build

The self-tests of `crates/core-app/tests/contract_cases.rs` hold that each macro of
`crates/core-app/src/contract.rs` lists every case of its contract. Four of them find a case by the
line of its `pub fn` alone: `cases` (`:8-16`) for the repository and the tokens contracts,
`the_macro_lists_every_case_of_the_credentials_contract` (`:56-69`), and `cases_taking`
(`:101-109`) for the clock contract. Each reads the parameter on the line that starts with
`pub fn `. When rustfmt breaks a signature over lines, its parameter stands on a line of its own,
so the case is not found, and the self-test fails as a list mismatch that does not name the cause.
`the_macro_lists_every_case_of_pruning` (`:71-92`) reads a signature over its lines, up to the line
that ends in `{`, and is not affected.

The session gives the five self-tests one reader of a signature over its lines:

- **The reader.** One function reads each `pub fn` of a text with its signature joined over its
  lines, up to the `{` that opens its body, and the four self-tests and the pruning one find their
  cases through it. The pruning one keeps what it finds.
- **A case that fails without it.** A test hands the reader a text that holds a signature broken
  over lines as rustfmt breaks one, and holds that the case is found under its name. It fails
  against the per-line reading of the base.

`crates/core-app/src/contract.rs` and the lists of its macros do not change, and every self-test
still finds what it finds on the base.

## Acceptance criteria

- [ ] Given a text with a `pub fn` whose signature rustfmt broke over three lines, its parameter
  `repository: &dyn Repository` on a line of its own, when the reader reads it, then it finds the
  case under its name.
- [ ] Given that test, when it runs against the per-line reading of the base, then it fails: the
  run is seen to fail before the fix.
- [ ] Given `crates/core-app/src/contract.rs` as it stands, when the five self-tests run, then each
  finds the same cases as on the base and passes.
- [ ] Given the change, when `git grep -n 'strip_prefix("pub fn ")' --
  crates/core-app/tests/contract_cases.rs` runs, then it prints at most one line, the reader's.
- [ ] Given the change, when `git diff --stat <base>` runs, then it lists
  `crates/core-app/tests/contract_cases.rs` and the deletion of this file, and nothing else.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass.

## Read first

- Touches: `crates/core-app/tests/contract_cases.rs`, whole (109 lines).
- Read only: `crates/core-app/src/contract.rs`, the macros `repository_contract`,
  `tokens_contract`, `credentials_contract`, and `clock_contract`, and the signatures of their
  cases. The root holds no `rustfmt.toml`, so rustfmt breaks by its defaults.
- The ADRs that bind the path, by `nuc sense binding-adrs --sections --path
  crates/core-app/tests/contract_cases.rs`. A fix of a self-test changes no clause of them.
- The conventions: `docs/CONVENTIONS.md`, on tests.
- The golden path: `the_macro_lists_every_case_of_pruning` (`:71-92`), which reads over lines.
- The seam: the reader over a text, and the five self-tests over `CONTRACT`.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- The test of the reader decides criterion 1, and its run against the base criterion 2. The five
  self-tests decide criterion 3, `git grep` criterion 4, `git diff` criterion 5, and the gate
  criterion 6.
- The scope is one test file. A wrong result costs one revert.
- It touches nothing DEV-agent-harness-of-three keeps with the maintainer: no ADR and no
  `docs/SPECIFICATION.md` (DEV-agent-harness-of-three §1), and no code that stores, encrypts,
  decrypts, assigns, or hands out credentials (DEV-agent-harness-of-three §11). The credentials
  contract's self-test only reads the names of the cases. It counts as one ticket under the cap of
  three (DEV-agent-harness-of-three §9).
- A wrong result shows as a self-test that finds other cases than on the base, a reader that
  misses a broken signature, or a line outside the test file. The revert undoes it. The test of
  the reader, red on the base and green after, and the five green self-tests prove it right.
- Stop: the session writes what it found here and hands off where the fix would change
  `crates/core-app/src/contract.rs` or a list of its macros; where a self-test would find other
  cases than on the base; or where the checks stay red after three attempts.
