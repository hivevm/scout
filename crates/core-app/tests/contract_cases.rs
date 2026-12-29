//! Every case of a contract runs on every adapter: a `pub fn` of `src/contract.rs` that takes a
//! repository or a store of tokens and is missing from the list of its macro would compile without
//! a warning and run nowhere.

const CONTRACT: &str = include_str!("../src/contract.rs");

/// The names of the `pub fn`s that take a `&dyn <port>`, in the order written.
fn cases(port: &str) -> Vec<&'static str> {
    cases_taking(&format!(": &dyn {port})"))
}

/// The names of the `pub fn`s whose signatures contain `parameter`, in the order written.
fn cases_taking(parameter: &str) -> Vec<&'static str> {
    cases_in(CONTRACT, parameter)
}

/// The names of the `pub fn`s of `text` whose signatures contain `parameter`, in the order
/// written.
fn cases_in<'a>(text: &'a str, parameter: &str) -> Vec<&'a str> {
    signatures(text)
        .into_iter()
        .filter(|(_, signature)| signature.contains(parameter))
        .map(|(name, _)| name)
        .collect()
}

/// Each `pub fn` of `text`, by its name and its signature joined over its lines up to the `{`
/// that opens its body, as one line: `name(a: A, b: B) -> R {`, with the trailing comma rustfmt
/// writes after the last parameter of a broken signature left out.
fn signatures(text: &str) -> Vec<(&str, String)> {
    let lines: Vec<&str> = text.lines().collect();
    lines
        .iter()
        .enumerate()
        .filter_map(|(n, line)| Some((n, line.strip_prefix("pub fn ")?)))
        .filter_map(|(n, rest)| {
            let name = rest.split('(').next()?;
            let end = n + lines[n..].iter().position(|line| line.ends_with('{'))?;
            let joined: Vec<&str> = lines[n..=end].iter().map(|line| line.trim()).collect();
            let signature = joined.join(" ").replace("( ", "(").replace(", )", ")");
            Some((name, signature))
        })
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
    let cases = cases_taking("(store: Store)");
    assert!(
        cases.len() >= 3,
        "found only {cases:?}; did the signature change?"
    );
    assert_eq!(listed("credentials_contract"), cases);
}

#[test]
fn the_macro_lists_every_case_of_pruning() {
    // A case of pruning takes the repository and a closure that prunes, on lines of their own.
    let cases = cases_taking("prune: &dyn Fn(Duration)");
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

#[test]
fn the_reader_finds_a_case_whose_signature_rustfmt_broke_over_lines() {
    let text = "\
pub fn a_case_with_a_name_long_enough_for_rustfmt_to_break_its_signature_over_lines(
    repository: &dyn Repository,
) {
}
";
    assert_eq!(
        cases_in(text, ": &dyn Repository)"),
        ["a_case_with_a_name_long_enough_for_rustfmt_to_break_its_signature_over_lines"]
    );
    assert_eq!(
        cases_in(text, "(repository: &dyn Repository)"),
        ["a_case_with_a_name_long_enough_for_rustfmt_to_break_its_signature_over_lines"]
    );
}
