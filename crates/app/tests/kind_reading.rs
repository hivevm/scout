//! The reading of an observation's kind stands once: `Observation::is` in
//! `crates/core-model/src/lists.rs`. This test reads the sources under `crates/*/src` and fails
//! where any other file compares a kind's name and version by hand, as two comparisons or as a
//! pair, or compares a value by `==` or `!=` with the name of a constant written with its `kinds::`
//! path, `kinds::X.0`, and no version (API-subject-data-ends-after-absence §30,
//! ARC-protobuf-schemas). A
//! reading by the name alone in another form, such as an imported constant or `.eq(kinds::X.0)`,
//! it does not find.

use std::path::{Path, PathBuf};

/// The one file that may compare a kind's name and version by hand.
const THE_READING: &str = "core-model/src/lists.rs";

/// The places in `text` that compare a name and a version by hand, each as the text it found.
///
/// Whitespace is dropped first, so a comparison split over lines is found as one, and so are the
/// accessors `.as_str()`, `.clone()`, and `.to_string()`, so `k.name.as_str() == name` is found
/// as `k.name == name`. Two forms count:
/// - `.name ==` and `.version ==` (or `!=`) in one expression, in either order;
/// - a pair `(.., ...version) ==` or `== (...name, ...version)`.
///
/// A text scan has limits. A copy that binds the name or the version to a local first
/// (`let n = k.name.as_str();`) and compares the local is not found. An expression runs from
/// `.name ==` to the next `;`, `{`, or `}`, so two unrelated comparisons joined by `&&`
/// (`x.name == "a" && y.version == 2`) are reported as one: a false positive, none in the tree
/// today.
fn hand_comparisons(text: &str) -> Vec<String> {
    let flat: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    let flat = flat
        .replace(".as_str()", "")
        .replace(".clone()", "")
        .replace(".to_string()", "");
    let mut found = Vec::new();
    for (first, second) in [(".name", ".version"), (".version", ".name")] {
        for op in ["==", "!="] {
            let needle = format!("{first}{op}");
            for (at, _) in flat.match_indices(&needle) {
                let rest = &flat[at + needle.len()..];
                let end = rest.find([';', '{', '}']).unwrap_or(rest.len());
                let expression = &rest[..end];
                if expression.contains(&format!("{second}=="))
                    || expression.contains(&format!("{second}!="))
                {
                    found.push(format!("{needle}{expression}"));
                }
            }
        }
    }
    for op in ["==", "!="] {
        let needle = format!(".version){op}");
        for (at, _) in flat.match_indices(&needle) {
            let start = opening(&flat[..at]);
            found.push(flat[start..at + needle.len()].to_owned());
        }
        for (at, _) in flat.match_indices(&format!("{op}(")) {
            let rest = &flat[at + op.len()..];
            let pair = &rest[..closing(rest)];
            if pair.contains(".name") && pair.contains(".version") {
                found.push(format!("{op}{pair}"));
            }
        }
    }
    found
}

/// The places in `text` that compare a kind's name with a constant of `core_model::kinds` and no
/// version, each as the text it found: `== kinds::X.0` or `!= kinds::X.0`, in either order. A
/// `match` guard `k if k == kinds::X.0` is of this form, and so is the field
/// `k.name == kinds::X.0`.
///
/// Whitespace is dropped first, as above, and so is a path before `kinds::`, so
/// `core_model::kinds::X.0` is found as well. The field `.0` must end the constant: `kinds::X.0`
/// is the name, and `kinds::X.1` the version, which alone reads no kind by its name.
fn name_comparisons(text: &str) -> Vec<String> {
    let flat: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    let is_path = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == ':';
    let mut found = Vec::new();
    for (at, _) in flat.match_indices("kinds::") {
        let rest = &flat[at..];
        let path = rest.find(|c: char| !is_path(c)).unwrap_or(rest.len());
        let Some(tail) = rest[path..].strip_prefix(".0") else {
            continue;
        };
        if tail.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_') {
            continue;
        }
        let constant = &rest[..path + 2];
        let before = flat[..at].trim_end_matches(is_path);
        for op in ["==", "!="] {
            if before.ends_with(op) {
                found.push(format!("{op}{constant}"));
            }
            if tail.starts_with(op) {
                found.push(format!("{constant}{op}"));
            }
        }
    }
    found
}

/// The length of the parenthesised group that `text` opens, its closing parenthesis included, or
/// the length of `text` where it does not close.
fn closing(text: &str) -> usize {
    let mut depth = 0_usize;
    for (at, c) in text.char_indices() {
        match c {
            '(' => depth += 1,
            ')' if depth <= 1 => return at + 1,
            ')' => depth -= 1,
            _ => {}
        }
    }
    text.len()
}

/// Where the group that the end of `text` stands in opens: the place of its unclosed opening
/// parenthesis, or 0.
fn opening(text: &str) -> usize {
    let mut depth = 0_usize;
    for (at, c) in text.char_indices().rev() {
        match c {
            ')' => depth += 1,
            '(' if depth == 0 => return at,
            '(' => depth -= 1,
            _ => {}
        }
    }
    0
}

/// Every `.rs` file under `dir`, recursively.
fn sources(dir: &Path, into: &mut Vec<PathBuf>) {
    let entries =
        std::fs::read_dir(dir).unwrap_or_else(|error| panic!("{}: {error}", dir.display()));
    for entry in entries {
        let path = entry
            .unwrap_or_else(|error| panic!("{}: {error}", dir.display()))
            .path();
        if path.is_dir() {
            sources(&path, into);
        } else if path.extension().is_some_and(|e| e == "rs") {
            into.push(path);
        }
    }
}

fn crates() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

// Verifies: API-subject-data-ends-after-absence
#[test]
fn no_crate_but_core_model_compares_a_kind_by_hand() {
    let root = crates();
    let mut files = Vec::new();
    for entry in std::fs::read_dir(&root).expect("the crates directory") {
        let src = entry.expect("a crate").path().join("src");
        if src.is_dir() {
            sources(&src, &mut files);
        }
    }
    assert!(!files.is_empty(), "no sources under {}", root.display());
    let copies: Vec<String> = files
        .iter()
        .filter(|path| !path.ends_with(THE_READING))
        .flat_map(|path| {
            let text = read(path);
            let mut found = hand_comparisons(&text);
            found.extend(name_comparisons(&text));
            found
                .into_iter()
                .map(move |found| format!("{}: {found}", path.display()))
        })
        .collect();
    assert!(
        copies.is_empty(),
        "read the kind through Observation::is, not by hand: {copies:#?}"
    );
}

/// The reading that stands is found, so the test above would see a copy of it.
#[test]
fn the_reading_in_core_model_is_found() {
    let text = read(&crates().join(THE_READING));
    assert_eq!(
        hand_comparisons(&text).len(),
        1,
        "{:?}",
        hand_comparisons(&text)
    );
}

/// Either form of a copy put back into `mod-discovery` is found.
#[test]
fn a_copy_put_back_into_mod_discovery_is_found() {
    let text = read(&crates().join("mod-discovery/src/lib.rs"));
    assert!(hand_comparisons(&text).is_empty());
    let two = format!(
        "{text}\nfn copy(o: &Observation, (name, version): (&str, u32)) -> bool {{\n    o.kind\n        .as_ref()\n        .is_some_and(|k| k.name == name\n            && k.version == version)\n}}\n"
    );
    assert_eq!(
        hand_comparisons(&two).len(),
        1,
        "{:?}",
        hand_comparisons(&two)
    );
    let pair = format!(
        "{text}\nfn copy(o: &Observation) -> bool {{\n    o.kind\n        .as_ref()\n        .is_some_and(|k| (k.name.as_str(), k.version) == kinds::FAILURE)\n}}\n"
    );
    assert_eq!(
        hand_comparisons(&pair).len(),
        1,
        "{:?}",
        hand_comparisons(&pair)
    );
    let reversed = format!(
        "{text}\nfn copy(o: &Observation) -> bool {{\n    o.kind.as_ref().is_some_and(|k| kinds::FAILURE == (k.name.as_str(), k.version))\n}}\n"
    );
    assert_eq!(
        hand_comparisons(&reversed).len(),
        1,
        "{:?}",
        hand_comparisons(&reversed)
    );
    let accessor = format!(
        "{text}\nfn copy(o: &Observation, (name, version): (&str, u32)) -> bool {{\n    o.kind\n        .as_ref()\n        .is_some_and(|k| k.name.as_str() == name && k.version == version)\n}}\n"
    );
    assert_eq!(
        hand_comparisons(&accessor).len(),
        1,
        "{:?}",
        hand_comparisons(&accessor)
    );
}

/// Each form of a reading by the name alone that `simulator`'s recorder held, put back into
/// `mod-discovery`, is found; a constant's name built into a kind, or its version, is not.
#[test]
fn a_reading_by_the_name_alone_put_back_into_mod_discovery_is_found() {
    let text = read(&crates().join("mod-discovery/src/lib.rs"));
    assert!(name_comparisons(&text).is_empty());
    for (form, copy, expected) in [
        (
            "a match guard",
            "fn copy(kind: &str) -> u8 {\n    match kind {\n        k if k == kinds::NEIGHBOR.0 => 1,\n        _ => 0,\n    }\n}\n",
            &["==kinds::NEIGHBOR.0"][..],
        ),
        (
            "the field",
            "fn copy(o: &Observation) -> bool {\n    o.kind\n        .as_ref()\n        .is_some_and(|k| k.name == core_model::kinds::NEIGHBOR.0)\n}\n",
            &["==kinds::NEIGHBOR.0"],
        ),
        (
            "an if chain by ==",
            "fn copy(kind: &str) -> u8 {\n    if kind == kinds::SYSTEM.0 { 1 } else { 0 }\n}\n",
            &["==kinds::SYSTEM.0"],
        ),
        (
            "an if chain by !=",
            "fn copy(kind: &str) -> bool {\n    kind != kinds::REACHABLE.0 && kind != kinds::NET_ADDRESS.0\n}\n",
            &["!=kinds::REACHABLE.0", "!=kinds::NET_ADDRESS.0"],
        ),
        (
            "the constant first",
            "fn copy(kind: &str) -> bool {\n    kinds::FAILURE.0 == kind\n}\n",
            &["kinds::FAILURE.0=="],
        ),
    ] {
        let found = name_comparisons(&format!("{text}\n{copy}"));
        assert_eq!(found, expected, "{form}");
    }
    let built = format!(
        "{text}\nfn copy() -> Kind {{\n    Kind::of(kinds::FAILURE.0, kinds::FAILURE.1)\n}}\nfn version(k: &Kind) -> bool {{\n    k.version == kinds::FAILURE.1\n}}\n"
    );
    assert!(
        name_comparisons(&built).is_empty(),
        "{:?}",
        name_comparisons(&built)
    );
}
