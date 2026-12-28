# The contract self-tests miss a case whose signature rustfmt breaks over lines

**Observed:** In ticket 03 of triage-2026-12-28, the first name of a new case of
`core_app::repository_contract!` was long enough that rustfmt broke its signature over three lines.
`nuc gate` was then red, and the case was renamed. The review of that ticket confirmed the cause:
the self-tests of `crates/core-app/tests/contract_cases.rs` that read a case's signature from the
line of its `pub fn` do not find a case whose signature rustfmt breaks over lines. These are
`the_macro_lists_every_case_of_the_contract` and the self-tests of the tokens, credentials, and
clock contracts. Such a case then fails as a list mismatch that does not name the cause.
`the_macro_lists_every_case_of_pruning` reads a signature over its lines and is not affected.

**Where:** the four self-tests named above in `crates/core-app/tests/contract_cases.rs`. A fix
reads a signature over its lines, as `the_macro_lists_every_case_of_pruning` does, or names the
case it cannot read.
