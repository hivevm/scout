//! The architecture test: reads the workspace's dependency graph and the sources of the core,
//! and fails on each violation of the shape of the code.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DepKind {
    Normal,
    Dev,
    Build,
}

#[derive(Clone, Debug)]
struct Dep {
    name: String,
    kind: DepKind,
    features: Vec<String>,
}

#[derive(Clone, Debug)]
struct Krate {
    name: String,
    manifest: PathBuf,
    deps: Vec<Dep>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Role {
    Model,
    App,
    Module,
    Adapter,
    Wiring,
    Other,
}

fn role(name: &str) -> Role {
    match name {
        "core-model" => Role::Model,
        "core-app" => Role::App,
        "app" => Role::Wiring,
        _ if name.starts_with("mod-") => Role::Module,
        _ if name.starts_with("adapter-") => Role::Adapter,
        _ => Role::Other,
    }
}

fn is_core(name: &str) -> bool {
    matches!(role(name), Role::Model | Role::App | Role::Module)
}

/// Whether a core crate may depend on another core crate (ARC-ports-and-adapters §5, §6).
fn core_order_allows(from: &str, to: &str) -> bool {
    matches!(
        (role(from), role(to)),
        (Role::Module, Role::App | Role::Model) | (Role::App, Role::Model)
    )
}

/// Async runtimes other than tokio (ARC-synchronous-core §3).
const OTHER_RUNTIMES: &[&str] = &[
    "async-std",
    "smol",
    "async-executor",
    "async-global-executor",
    "glommio",
    "monoio",
    "actix-rt",
];

/// Each violation of the dependency rules, one line each.
fn dependency_violations(crates: &[Krate], allowlist: &BTreeSet<String>) -> Vec<String> {
    let members: BTreeSet<_> = crates.iter().map(|c| c.name.as_str()).collect();
    let mut found = Vec::new();
    for krate in crates {
        let from = krate.name.as_str();
        for dep in &krate.deps {
            let to = dep.name.as_str();
            if OTHER_RUNTIMES.contains(&to) {
                found.push(format!("{from} depends on the async runtime {to}"));
            }
            if !is_core(from) {
                continue;
            }
            if members.contains(to) {
                match role(to) {
                    Role::Adapter | Role::Wiring => {
                        found.push(format!("core crate {from} depends on {to}"));
                    }
                    Role::Other => {
                        found.push(format!(
                            "core crate {from} depends on {to}, which is not a core crate"
                        ));
                    }
                    Role::Module if role(from) == Role::Module => {
                        found.push(format!(
                            "domain module {from} depends on domain module {to}"
                        ));
                    }
                    _ if is_core(to) && !core_order_allows(from, to) => {
                        found.push(format!(
                            "core crate {from} depends on {to} against the order"
                        ));
                    }
                    _ => {}
                }
            } else if dep.kind == DepKind::Normal && !allowlist.contains(to) {
                found.push(format!(
                    "core crate {from} depends on {to}, which is off the allowlist"
                ));
            }
        }
        let names_adapter = krate.deps.iter().any(|d| role(&d.name) == Role::Adapter);
        let names_core_app = krate.deps.iter().any(|d| d.name == "core-app");
        if from != "app" && names_adapter && names_core_app {
            found.push(format!(
                "{from} wires an adapter to the core, which only app may"
            ));
        }
    }
    found
}

/// Each crate but `adapter-sqlite` that depends on rusqlite, and rusqlite without SQLite bundled
/// (API-sqlite-transaction-per-batch §1).
fn sqlite_violations(crates: &[Krate]) -> Vec<String> {
    let mut found = Vec::new();
    for krate in crates {
        for dep in krate.deps.iter().filter(|d| d.name == "rusqlite") {
            if krate.name != "adapter-sqlite" {
                found.push(format!("{} depends on rusqlite", krate.name));
            } else if !dep.features.iter().any(|f| f == "bundled") {
                found.push(format!(
                    "{} depends on rusqlite without bundled",
                    krate.name
                ));
            }
        }
    }
    found
}

/// Each crate whose manifest does not live under `crates/` (OPS-rust-toolchain §3).
fn placement_violations(crates: &[Krate], root: &Path) -> Vec<String> {
    let home = root.join("crates");
    crates
        .iter()
        .filter(|c| c.manifest.parent().and_then(Path::parent) != Some(home.as_path()))
        .map(|c| format!("crate {} does not live under crates/", c.name))
        .collect()
}

/// Strips line comments, block comments, and string literals well enough to find keywords.
fn code_only(source: &str) -> String {
    let mut out = String::with_capacity(source.len());
    let mut chars = source.chars().peekable();
    while let Some(c) = chars.next() {
        match (c, chars.peek()) {
            ('/', Some('/')) => {
                for next in chars.by_ref() {
                    if next == '\n' {
                        out.push('\n');
                        break;
                    }
                }
            }
            ('/', Some('*')) => {
                let mut last = ' ';
                for next in chars.by_ref() {
                    if last == '*' && next == '/' {
                        break;
                    }
                    last = next;
                }
            }
            ('\'', Some('"')) => {
                // The char literal of a quote, which opens no string.
                chars.next();
                out.push_str("''");
            }
            ('"', _) => {
                let mut escaped = false;
                for next in chars.by_ref() {
                    if next == '"' && !escaped {
                        break;
                    }
                    escaped = next == '\\' && !escaped;
                }
                out.push_str("\"\"");
            }
            _ => out.push(c),
        }
    }
    out
}

/// Each `async` and each `Future` in the code of one source file (ARC-synchronous-core §1).
fn async_violations(file: &str, source: &str) -> Vec<String> {
    let code = code_only(source);
    let mut found = Vec::new();
    for (number, line) in code.lines().enumerate() {
        let words: Vec<_> = line
            .split(|c: char| !(c.is_alphanumeric() || c == '_'))
            .filter(|w| !w.is_empty())
            .collect();
        for word in ["async", "Future", "IntoFuture"] {
            if words.contains(&word) {
                found.push(format!("{file}:{}: {word} in a core crate", number + 1));
            }
        }
    }
    found
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

fn workspace() -> Vec<Krate> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let output = std::process::Command::new(cargo)
        .args([
            "metadata",
            "--no-deps",
            "--offline",
            "--format-version",
            "1",
        ])
        .current_dir(workspace_root())
        .output()
        .expect("cargo metadata runs");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let metadata: Value = serde_json::from_slice(&output.stdout).unwrap();
    metadata["packages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|package| Krate {
            name: package["name"].as_str().unwrap().to_owned(),
            manifest: PathBuf::from(package["manifest_path"].as_str().unwrap()),
            deps: package["dependencies"]
                .as_array()
                .unwrap()
                .iter()
                .map(|dep| Dep {
                    name: dep["name"].as_str().unwrap().to_owned(),
                    features: dep["features"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|f| f.as_str().unwrap().to_owned())
                        .collect(),
                    kind: match dep["kind"].as_str() {
                        Some("dev") => DepKind::Dev,
                        Some("build") => DepKind::Build,
                        _ => DepKind::Normal,
                    },
                })
                .collect(),
        })
        .collect()
}

fn allowlist() -> BTreeSet<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/allowlist.txt");
    std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .filter(|line| !line.starts_with('#') && !line.trim().is_empty())
        .map(|line| {
            let (name, reason) = line.split_once(" - ").expect("each entry names its reason");
            assert!(!reason.trim().is_empty(), "{name}: the reason is empty");
            name.trim().to_owned()
        })
        .collect()
}

fn rust_files(dir: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, found);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            found.push(path);
        }
    }
}

// Verifies: ARC-ports-and-adapters OPS-rust-toolchain API-sqlite-transaction-per-batch
#[test]
fn the_workspace_keeps_the_dependency_rules() {
    let crates = workspace();
    assert!(
        crates.iter().any(|c| c.name == "core-model"),
        "the workspace was read"
    );
    let mut found = dependency_violations(&crates, &allowlist());
    found.extend(placement_violations(&crates, &workspace_root()));
    found.extend(sqlite_violations(&crates));
    assert!(found.is_empty(), "{}", found.join("\n"));
}

// Verifies: ARC-synchronous-core
#[test]
fn the_core_holds_no_async_code() {
    let mut found = Vec::new();
    for krate in workspace().iter().filter(|c| is_core(&c.name)) {
        let mut files = Vec::new();
        let dir = krate.manifest.parent().unwrap();
        for sub in ["src", "build.rs"] {
            if dir.join(sub).is_file() {
                files.push(dir.join(sub));
            } else {
                rust_files(&dir.join(sub), &mut files);
            }
        }
        for file in files {
            let source = std::fs::read_to_string(&file).unwrap();
            found.extend(async_violations(&file.display().to_string(), &source));
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

fn krate(name: &str, deps: &[(&str, DepKind)]) -> Krate {
    Krate {
        name: name.into(),
        manifest: PathBuf::from(format!("/w/crates/{name}/Cargo.toml")),
        deps: deps
            .iter()
            .map(|(n, k)| Dep {
                name: (*n).into(),
                features: Vec::new(),
                kind: *k,
            })
            .collect(),
    }
}

/// A sound workspace, to which each case adds one violation.
fn sound() -> Vec<Krate> {
    use DepKind::Normal;
    vec![
        krate(
            "core-model",
            &[("prost", Normal), ("protox", DepKind::Build)],
        ),
        krate("core-app", &[("core-model", Normal)]),
        krate("mod-a", &[("core-app", Normal), ("core-model", Normal)]),
        krate("mod-b", &[("core-app", Normal)]),
        krate("adapter-x", &[("core-app", Normal), ("tokio", Normal)]),
        krate(
            "app",
            &[
                ("core-app", Normal),
                ("mod-a", Normal),
                ("adapter-x", Normal),
            ],
        ),
    ]
}

fn violations_with(name: &str, dep: &str, kind: DepKind) -> Vec<String> {
    let mut crates = sound();
    crates
        .iter_mut()
        .find(|c| c.name == name)
        .unwrap()
        .deps
        .push(Dep {
            name: dep.into(),
            features: Vec::new(),
            kind,
        });
    let allow = ["prost".to_owned(), "bytes".to_owned()].into();
    dependency_violations(&crates, &allow)
}

// Verifies: ARC-ports-and-adapters
#[test]
fn the_sound_workspace_passes() {
    let allow = ["prost".to_owned()].into();
    assert_eq!(
        dependency_violations(&sound(), &allow),
        Vec::<String>::new()
    );
}

// Verifies: ARC-ports-and-adapters
#[test]
fn a_core_crate_on_an_adapter_or_app_fails() {
    assert_eq!(
        violations_with("core-app", "adapter-x", DepKind::Normal),
        ["core crate core-app depends on adapter-x"]
    );
    assert_eq!(
        violations_with("mod-a", "app", DepKind::Dev),
        ["core crate mod-a depends on app"]
    );
}

// Verifies: ARC-ports-and-adapters
#[test]
fn a_core_crate_against_the_order_fails() {
    assert_eq!(
        violations_with("core-model", "core-app", DepKind::Normal),
        ["core crate core-model depends on core-app against the order"]
    );
    assert_eq!(
        violations_with("core-app", "mod-a", DepKind::Normal),
        ["core crate core-app depends on mod-a against the order"]
    );
}

// Verifies: ARC-ports-and-adapters
#[test]
fn a_domain_module_on_another_fails() {
    assert_eq!(
        violations_with("mod-a", "mod-b", DepKind::Normal),
        ["domain module mod-a depends on domain module mod-b"]
    );
}

// Verifies: ARC-ports-and-adapters ARC-protobuf-schemas
#[test]
fn a_core_crate_on_a_crate_off_the_allowlist_fails() {
    assert_eq!(
        violations_with("mod-b", "rusqlite", DepKind::Normal),
        ["core crate mod-b depends on rusqlite, which is off the allowlist"]
    );
    assert!(violations_with("mod-b", "proptest", DepKind::Dev).is_empty());
    assert!(violations_with("core-model", "prost-build", DepKind::Build).is_empty());
}

// Verifies: ARC-ports-and-adapters
#[test]
fn a_crate_but_app_that_wires_an_adapter_to_the_core_fails() {
    let mut crates = sound();
    crates.push(krate(
        "collector",
        &[
            ("core-app", DepKind::Normal),
            ("adapter-x", DepKind::Normal),
        ],
    ));
    assert_eq!(
        dependency_violations(&crates, &["prost".to_owned()].into()),
        ["collector wires an adapter to the core, which only app may"]
    );
}

// Verifies: ARC-synchronous-core
#[test]
fn another_async_runtime_fails_anywhere() {
    assert_eq!(
        violations_with("adapter-x", "smol", DepKind::Normal),
        ["adapter-x depends on the async runtime smol"]
    );
}

// Verifies: ARC-synchronous-core
#[test]
fn async_code_in_the_core_is_found_but_not_in_comments_or_strings() {
    let source = "// async in a comment\nlet s = \"async\";\n/* Future */\npub async fn f() {}\nfn g() -> impl Future<Output = ()> {}\n";
    assert_eq!(
        async_violations("f.rs", source),
        [
            "f.rs:4: async in a core crate",
            "f.rs:5: Future in a core crate"
        ]
    );
}

// Verifies: OPS-rust-toolchain
#[test]
fn a_crate_outside_crates_fails() {
    let mut crates = sound();
    crates[0].manifest = PathBuf::from("/w/core-model/Cargo.toml");
    assert_eq!(
        placement_violations(&crates, Path::new("/w")),
        ["crate core-model does not live under crates/"]
    );
}

// Verifies: ARC-ports-and-adapters
#[test]
fn a_core_crate_on_a_member_that_is_no_core_crate_fails() {
    let mut crates = sound();
    crates.push(krate("collector", &[("tokio", DepKind::Normal)]));
    crates[1].deps.push(Dep {
        name: "collector".into(),
        features: Vec::new(),
        kind: DepKind::Normal,
    });
    assert_eq!(
        dependency_violations(&crates, &["prost".to_owned()].into()),
        ["core crate core-app depends on collector, which is not a core crate"]
    );
}

// Verifies: ARC-ports-and-adapters
#[test]
fn an_adapter_that_wires_another_adapter_to_the_core_fails() {
    let mut crates = sound();
    crates.push(krate(
        "adapter-y",
        &[
            ("core-app", DepKind::Normal),
            ("adapter-x", DepKind::Normal),
        ],
    ));
    assert_eq!(
        dependency_violations(&crates, &["prost".to_owned()].into()),
        ["adapter-y wires an adapter to the core, which only app may"]
    );
}

// Verifies: ARC-synchronous-core
#[test]
fn a_quote_in_a_char_literal_hides_no_async_code() {
    let source = "let q = '\"';\npub async fn f() {}\n";
    assert_eq!(
        async_violations("f.rs", source),
        ["f.rs:2: async in a core crate"]
    );
}

// Verifies: API-sqlite-transaction-per-batch
#[test]
fn rusqlite_outside_adapter_sqlite_or_without_bundled_fails() {
    let rusqlite = |name: &str, features: &[&str]| {
        let mut krate = krate(name, &[("core-app", DepKind::Normal)]);
        krate.deps.push(Dep {
            name: "rusqlite".into(),
            kind: DepKind::Normal,
            features: features.iter().map(|f| (*f).to_owned()).collect(),
        });
        krate
    };
    assert!(sqlite_violations(&[rusqlite("adapter-sqlite", &["bundled"])]).is_empty());
    assert_eq!(
        sqlite_violations(&[rusqlite("adapter-sqlite", &[])]),
        ["adapter-sqlite depends on rusqlite without bundled"]
    );
    assert_eq!(
        sqlite_violations(&[rusqlite("adapter-store", &["bundled"])]),
        ["adapter-store depends on rusqlite"]
    );
}
