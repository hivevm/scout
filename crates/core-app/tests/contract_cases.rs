//! Every case of a contract runs on every adapter: a `pub fn` of `src/contract.rs` that takes a
//! repository or a store of tokens and is missing from the list of its macro would compile without
//! a warning and run nowhere.

const CONTRACT: &str = include_str!("../src/contract.rs");

/// The names of the `pub fn`s that take a `&dyn <port>`, in the order written.
fn cases(port: &str) -> Vec<&'static str> {
    let parameter = format!(": &dyn {port})");
    CONTRACT
        .lines()
        .filter_map(|line| line.strip_prefix("pub fn "))
        .filter(|rest| rest.contains(&parameter))
        .filter_map(|rest| rest.split('(').next())
        .collect()
}

/// The names the macro of the given name lists after `@cases $fresh;`, up to the closing `);`.
fn listed(r#macro: &str) -> Vec<&'static str> {
    listed_after(r#macro, "(@cases $fresh;")
}

/// The names the macro of the given name lists after `marker`, up to the closing `);`.
fn listed_after(r#macro: &str, marker: &str) -> Vec<&'static str> {
    let start = format!("macro_rules! {macro} {{");
    CONTRACT
        .lines()
        .skip_while(|line| !line.contains(&start))
        .skip_while(|line| !line.contains(marker))
        .skip(1)
        .take_while(|line| line.trim() != ");")
        .map(|line| line.trim().trim_end_matches(','))
        .collect()
}

#[test]
fn the_macro_lists_every_case_of_the_contract() {
    let cases = cases("Repository");
    assert!(
        cases.len() >= 10,
        "found only {cases:?}; did the signature change?"
    );
    assert_eq!(listed("repository_contract"), cases);
}

#[test]
fn the_macro_lists_every_case_of_the_tokens_contract() {
    let cases = cases("Tokens");
    assert!(
        cases.len() >= 2,
        "found only {cases:?}; did the signature change?"
    );
    assert_eq!(listed("tokens_contract"), cases);
}

#[test]
fn the_macro_lists_every_case_of_the_credentials_contract() {
    let cases: Vec<_> = CONTRACT
        .lines()
        .filter_map(|line| line.strip_prefix("pub fn "))
        .filter(|rest| rest.contains("(store: Store)"))
        .filter_map(|rest| rest.split('(').next())
        .collect();
    assert!(
        cases.len() >= 3,
        "found only {cases:?}; did the signature change?"
    );
    assert_eq!(listed("credentials_contract"), cases);
}

#[test]
fn the_macro_lists_every_case_of_pruning() {
    // A case of pruning takes the repository and a closure that prunes, on lines of their own.
    let lines: Vec<&str> = CONTRACT.lines().collect();
    let cases: Vec<_> = lines
        .iter()
        .enumerate()
        .filter_map(|(n, line)| Some((n, line.strip_prefix("pub fn ")?)))
        .filter(|(n, _)| {
            lines[*n..]
                .iter()
                .take_while(|line| !line.ends_with('{'))
                .any(|line| line.contains("prune: &dyn Fn(Duration)"))
        })
        .filter_map(|(_, rest)| rest.split('(').next())
        .collect();
    assert!(!cases.is_empty(), "found none; did the signature change?");
    assert_eq!(
        listed_after("repository_contract", "(@pruning $clocked, $prune;"),
        cases
    );
}

#[test]
fn the_macro_lists_every_case_of_the_clock_contract() {
    let cases = cases_taking("clock: &SetClock)");
    assert!(!cases.is_empty(), "found none; did the signature change?");
    assert_eq!(listed("clock_contract"), cases);
}

/// The names of the `pub fn`s whose parameters end with `parameter`, in the order written.
fn cases_taking(parameter: &str) -> Vec<&'static str> {
    CONTRACT
        .lines()
        .filter_map(|line| line.strip_prefix("pub fn "))
        .filter(|rest| rest.contains(parameter))
        .filter_map(|rest| rest.split('(').next())
        .collect()
}
