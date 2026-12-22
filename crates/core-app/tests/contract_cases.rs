//! Every case of the repository contract runs on every adapter: a `pub fn` of
//! `src/contract.rs` that takes a repository and is missing from the list of
//! `repository_contract!` would compile without a warning and run nowhere.

const CONTRACT: &str = include_str!("../src/contract.rs");

/// The names of the `pub fn`s that take a `&dyn Repository`, in the order written.
fn cases() -> Vec<&'static str> {
    CONTRACT
        .lines()
        .filter_map(|line| line.strip_prefix("pub fn "))
        .filter(|rest| rest.contains(": &dyn Repository)"))
        .filter_map(|rest| rest.split('(').next())
        .collect()
}

/// The names the macro lists after `@cases $fresh;`, up to the closing `);`.
fn listed() -> Vec<&'static str> {
    CONTRACT
        .lines()
        .skip_while(|line| !line.contains("(@cases $fresh;"))
        .skip(1)
        .take_while(|line| line.trim() != ");")
        .map(|line| line.trim().trim_end_matches(','))
        .collect()
}

#[test]
fn the_macro_lists_every_case_of_the_contract() {
    let cases = cases();
    assert!(
        cases.len() >= 10,
        "found only {cases:?}; did the signature change?"
    );
    assert_eq!(listed(), cases);
}
