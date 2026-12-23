//! The lint configuration: reads `clippy.toml` at the root of the workspace and fails on a method
//! it no longer disallows.

use std::path::Path;

/// The entries of `disallowed-methods` in `text`, each as its path and its reason.
fn disallowed_methods(text: &str) -> Vec<(String, String)> {
    let Some(start) = text.find("disallowed-methods") else {
        return Vec::new();
    };
    let rest = &text[start..];
    let Some(open) = rest.find('[') else {
        return Vec::new();
    };
    let mut entries = Vec::new();
    for line in rest[open + 1..].lines() {
        let line = line.trim();
        if line.starts_with(']') {
            break;
        }
        if line.starts_with('{') {
            entries.push((field(line, "path"), field(line, "reason")));
        }
    }
    entries
}

/// The quoted value of `key = "..."` in an inline table, or an empty string.
fn field(line: &str, key: &str) -> String {
    let Some(at) = line.find(&format!("{key} = \"")) else {
        return String::new();
    };
    let value = &line[at + key.len() + 4..];
    value.split('"').next().unwrap_or_default().to_owned()
}

// Verifies: OPS-rust-toolchain-with-fuzzing
#[test]
fn clippy_disallows_the_shared_temporary_directory() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../clippy.toml");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    let entries = disallowed_methods(&text);
    let entry = entries
        .iter()
        .find(|(path, _)| path == "std::env::temp_dir")
        .unwrap_or_else(|| panic!("clippy.toml does not disallow std::env::temp_dir: {entries:?}"));
    assert!(
        entry.1.contains("TempDir"),
        "the reason does not name a TempDir: {:?}",
        entry.1
    );
}

/// A self-test of the reader the test above relies on.
// Verifies: OPS-rust-toolchain-with-fuzzing
#[test]
fn the_reader_finds_an_entry_and_its_reason() {
    let text = "disallowed-methods = [\n    { path = \"a::b\", reason = \"why\" },\n]\n";
    assert_eq!(
        disallowed_methods(text),
        vec![("a::b".to_owned(), "why".to_owned())]
    );
    assert!(disallowed_methods("msrv = \"1.100\"\n").is_empty());
}
