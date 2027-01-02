//! The architecture test: reads the workspace's dependency graph and the sources of the core,
//! and fails on each violation of the shape of the code.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_json::Value;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum DepKind {
    #[default]
    Normal,
    Dev,
    Build,
}

#[derive(Clone, Debug, Default)]
struct Dep {
    name: String,
    kind: DepKind,
    features: Vec<String>,
    /// Where it comes from, such as `git+https://...?rev=...`; none for a member of the workspace.
    source: Option<String>,
    /// Its version requirement, such as `=1.2.3` or `^1`.
    req: String,
    /// Whether only a feature of the crate that names it enables it.
    optional: bool,
}

#[derive(Clone, Debug)]
struct Krate {
    name: String,
    manifest: PathBuf,
    deps: Vec<Dep>,
    /// Its own features by name, each with the values it lists, such as `adapter-snmp/fuzzing`.
    features: BTreeMap<String, Vec<String>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Role {
    Model,
    App,
    Module,
    Adapter,
    Wiring,
    /// Between the core and the protocol adapters (ARC-collector-between-core-and-protocols §1).
    Collector,
    /// Any other crate, such as `fuzz`, which no role rule binds.
    Other,
}

fn role(name: &str) -> Role {
    match name {
        "core-model" => Role::Model,
        "core-app" => Role::App,
        "app" => Role::Wiring,
        "collector" => Role::Collector,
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

/// Each violation of the dependency rules, one line each (ARC-ports-and-adapters, and for the
/// collector and its readers ARC-collector-between-core-and-protocols §2, §7).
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
            if role(from) == Role::Collector && matches!(role(to), Role::Adapter | Role::Wiring) {
                found.push(format!("collector {from} depends on {to}"));
            }
            if !is_core(from) {
                continue;
            }
            if members.contains(to) {
                match role(to) {
                    Role::Adapter | Role::Wiring => {
                        found.push(format!("core crate {from} depends on {to}"));
                    }
                    Role::Collector => {
                        found.push(format!("core crate {from} depends on the collector {to}"));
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
        let reads_for_collector = krate.deps.iter().any(|d| role(&d.name) == Role::Collector);
        let uses_core_app = krate
            .deps
            .iter()
            .any(|d| d.name == "core-app" && d.kind == DepKind::Normal);
        if role(from) == Role::Adapter && reads_for_collector && uses_core_app {
            found.push(format!(
                "reader {from} depends on core-app, which only its tests may"
            ));
        }
        let names_adapter = krate.deps.iter().any(|d| role(&d.name) == Role::Adapter);
        let names_core_app = krate.deps.iter().any(|d| d.name == "core-app");
        if !matches!(role(from), Role::Wiring | Role::Collector) && names_adapter && names_core_app
        {
            found.push(format!(
                "{from} wires an adapter to the core, which only app may"
            ));
        }
    }
    found
}

/// Each crate but `adapter-sqlite` that depends on rusqlite, and rusqlite without SQLite bundled
/// (API-subject-data-ends-after-absence §1).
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

/// The repository of IMEdge, which `proto-snmp` comes from (API-proto-snmp-on-the-release §2).
const IMEDGE: &str = "https://github.com/mbrigl/imedge";

/// The SNMP libraries only `adapter-snmp` may name (API-proto-snmp-on-the-release §1).
const SNMP_LIBRARIES: [&str; 2] = ["proto-snmp", "async-snmp"];

/// The rev of a git source of IMEdge pinned to one full commit hash, if it is one.
fn imedge_rev(source: &str) -> Option<&str> {
    let rev = source
        .strip_prefix("git+")?
        .strip_prefix(IMEDGE)?
        .strip_prefix("?rev=")?;
    (rev.len() == 40 && rev.bytes().all(|b| b.is_ascii_hexdigit())).then_some(rev)
}

/// Whether a version requirement is exact: `=` and a full version of three numbers.
fn is_exact(req: &str) -> bool {
    req.strip_prefix('=').is_some_and(|version| {
        let parts: Vec<&str> = version.split('.').collect();
        parts.len() == 3
            && parts
                .iter()
                .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
    })
}

/// Whether a line of a manifest sets `package = "async-snmp"`, on its own or in an inline table.
fn renames_to_async_snmp(line: &str) -> bool {
    let compact: String = line.chars().filter(|c| !c.is_whitespace()).collect();
    compact
        .split(['{', ',', '}'])
        .any(|part| matches!(part, "package=\"async-snmp\"" | "package='async-snmp'"))
}

/// Whether a `[patch]` table of the root manifest names async-snmp: under its name, as a key of
/// the table or as a table of its own, or under another key with `package = "async-snmp"`.
fn patches_async_snmp(manifest: &str) -> bool {
    let mut in_patch = false;
    for line in manifest.lines().map(str::trim) {
        if let Some(table) = line.strip_prefix('[') {
            let table = table.trim_end_matches(']').trim();
            let last = table.rsplit('.').next().map(|key| key.trim_matches('"'));
            if table.starts_with("patch.") && last == Some("async-snmp") {
                return true;
            }
            in_patch = table.starts_with("patch.");
        } else if in_patch
            && (line
                .split('=')
                .next()
                .map(|key| key.trim().trim_matches('"'))
                == Some("async-snmp")
                || renames_to_async_snmp(line))
        {
            return true;
        }
    }
    false
}

/// Each violation of the dependency rules of API-proto-snmp-on-the-release:
/// - a crate but `adapter-snmp` on an SNMP library (§1);
/// - proto-snmp not pinned by rev in IMEdge (§2);
/// - a patch of async-snmp under its name or under another key (§3);
/// - async-snmp other than a dev-dependency with an exact requirement (§4).
fn snmp_violations(crates: &[Krate], manifest: &str) -> Vec<String> {
    let mut found = Vec::new();
    for krate in crates {
        for dep in krate
            .deps
            .iter()
            .filter(|d| SNMP_LIBRARIES.contains(&d.name.as_str()))
        {
            let (from, to) = (krate.name.as_str(), dep.name.as_str());
            if from != "adapter-snmp" {
                found.push(format!("{from} depends on {to}"));
            } else if to == "proto-snmp" {
                if dep.source.as_deref().and_then(imedge_rev).is_none() {
                    found.push(format!(
                        "adapter-snmp takes proto-snmp from {:?}, not from {IMEDGE} by a rev",
                        dep.source
                    ));
                }
            } else if dep.kind != DepKind::Dev || !is_exact(&dep.req) {
                found.push(format!(
                    "adapter-snmp takes async-snmp as {:?} {}, not as a dev-dependency with an \
                     exact requirement",
                    dep.kind, dep.req
                ));
            }
        }
    }
    if patches_async_snmp(manifest) {
        found.push("the root Cargo.toml patches async-snmp".to_owned());
    }
    found
}

/// The source a lock file names for a package from crates.io.
const CRATES_IO: &str = "registry+https://github.com/rust-lang/crates.io-index";

/// The version and the source of each package async-snmp of a lock file.
fn locked_async_snmp(lock: &str) -> Vec<(String, Option<String>)> {
    let locked = lock.split("[[package]]").filter_map(|package| {
        let field = |key: &str| {
            package.lines().find_map(|line| {
                let value = line.strip_prefix(key)?.strip_prefix(" = \"")?;
                value.strip_suffix('"').map(str::to_owned)
            })
        };
        (field("name").as_deref() == Some("async-snmp"))
            .then(|| (field("version").unwrap_or_default(), field("source")))
    });
    locked.collect()
}

/// Each violation of the lock file's rules of API-proto-snmp-on-the-release:
/// - not exactly one async-snmp, or one not from crates.io (§3);
/// - a requirement of async-snmp other than `=` and the version of that one (§4).
fn lock_violations(crates: &[Krate], lock: &str) -> Vec<String> {
    let locked = locked_async_snmp(lock);
    let [(version, source)] = locked.as_slice() else {
        return vec![format!(
            "Cargo.lock holds {} packages async-snmp, not one",
            locked.len()
        )];
    };
    let mut found = Vec::new();
    if source.as_deref() != Some(CRATES_IO) {
        let source = source.as_deref().unwrap_or("no source");
        found.push(format!(
            "Cargo.lock takes async-snmp from {source}, not from crates.io"
        ));
    }
    let adapter = crates.iter().filter(|c| c.name == "adapter-snmp");
    for dep in adapter
        .flat_map(|c| &c.deps)
        .filter(|d| d.name == "async-snmp")
    {
        if dep.req != format!("={version}") {
            found.push(format!(
                "adapter-snmp requires async-snmp {}, but Cargo.lock holds {version}",
                dep.req
            ));
        }
    }
    found
}

/// Each violation of the rules of API-proto-snmp-on-the-release that `NOTICE` must keep:
/// - a `NOTICE` that names async-snmp (§6);
/// - a commit that `NOTICE` names by the words `at commit` other than the `rev` of the
///   dependency of `adapter-snmp` on proto-snmp, or none (§6, §7).
fn notice_violations(crates: &[Krate], notice: &str) -> Vec<String> {
    let mut found = Vec::new();
    if notice.contains("async-snmp") {
        found.push("NOTICE names async-snmp".to_owned());
    }
    let pinned = crates
        .iter()
        .filter(|c| c.name == "adapter-snmp")
        .flat_map(|c| &c.deps)
        .filter(|d| d.name == "proto-snmp")
        .find_map(|d| d.source.as_deref().and_then(imedge_rev))
        .unwrap_or("no commit");
    let words: Vec<&str> = notice.split_whitespace().collect();
    let named: Vec<&str> = words
        .windows(3)
        .filter(|w| w[..2] == ["at", "commit"])
        .map(|w| w[2])
        .collect();
    if named.is_empty() {
        found.push("NOTICE names no commit of proto-snmp".to_owned());
    }
    for commit in named.into_iter().filter(|commit| *commit != pinned) {
        found.push(format!(
            "NOTICE names commit {commit} of proto-snmp, but adapter-snmp pins {pinned}"
        ));
    }
    found
}

/// Each crate whose manifest does not live under `crates/` (OPS-rust-toolchain-gated-by-nuc §3).
fn placement_violations(crates: &[Krate], root: &Path) -> Vec<String> {
    let home = root.join("crates");
    crates
        .iter()
        .filter(|c| c.manifest.parent().and_then(Path::parent) != Some(home.as_path()))
        .map(|c| format!("crate {} does not live under crates/", c.name))
        .collect()
}

/// Each crate but `fuzz` that enables the feature `fuzzing` of `adapter-snmp`, by a dependency or
/// by a feature of its own, so a build of the workspace's other crates leaves the seam out
/// (OPS-rust-toolchain-gated-by-nuc §10).
fn fuzzing_violations(crates: &[Krate]) -> Vec<String> {
    let mut found = Vec::new();
    for krate in crates.iter().filter(|c| c.name != "fuzz") {
        let by_dep = krate
            .deps
            .iter()
            .any(|d| d.name == "adapter-snmp" && d.features.iter().any(|f| f == "fuzzing"));
        let by_feature = krate
            .features
            .values()
            .flatten()
            .any(|f| matches!(f.as_str(), "adapter-snmp/fuzzing" | "adapter-snmp?/fuzzing"));
        if by_dep || by_feature {
            found.push(format!(
                "{} enables the feature fuzzing of adapter-snmp, which only fuzz may",
                krate.name
            ));
        }
    }
    found
}

/// Each sign in the manifests that `core-app` could decode a payload outside its contract tests
/// (ARC-protobuf-schemas §5): prost as a normal dependency of `core-app` that is not optional, a
/// feature of `core-app` other than `contract` that enables prost (`dep:prost`, `prost`, or
/// `prost/...`), and a crate that enables the feature `contract` of `core-app` through a dependency
/// of any kind but dev, by the dependency or by a feature of its own. Whether a function decodes
/// stays with review.
fn payload_violations(crates: &[Krate]) -> Vec<String> {
    let mut found = Vec::new();
    for krate in crates {
        let from = krate.name.as_str();
        if from == "core-app" {
            if krate
                .deps
                .iter()
                .any(|d| d.name == "prost" && d.kind == DepKind::Normal && !d.optional)
            {
                found.push(
                    "core-app depends on prost, which only its feature contract may enable"
                        .to_owned(),
                );
            }
            for (name, values) in krate.features.iter().filter(|(n, _)| *n != "contract") {
                if values
                    .iter()
                    .any(|v| matches!(v.as_str(), "dep:prost" | "prost") || v.starts_with("prost/"))
                {
                    found.push(format!(
                        "core-app enables prost through the feature {name}, which only contract may enable"
                    ));
                }
            }
            continue;
        }
        let by_dep = krate.deps.iter().any(|d| {
            d.name == "core-app"
                && d.kind != DepKind::Dev
                && d.features.iter().any(|f| f == "contract")
        });
        let by_feature = krate
            .features
            .values()
            .flatten()
            .any(|f| matches!(f.as_str(), "core-app/contract" | "core-app?/contract"));
        if by_dep || by_feature {
            found.push(format!(
                "{from} enables the feature contract of core-app, which only a dev-dependency may"
            ));
        }
    }
    found
}

/// Strips line comments, block comments, and string literals well enough to find keywords.
fn code_only(source: &str) -> String {
    strip(source, false)
}

/// Strips line comments and block comments, and keeps string literals, well enough to find names.
fn without_comments(source: &str) -> String {
    strip(source, true)
}

/// Strips line comments and block comments, and string literals unless `strings` keeps them.
fn strip(source: &str, strings: bool) -> String {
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
                out.push('"');
                for next in chars.by_ref() {
                    if next == '"' && !escaped {
                        break;
                    }
                    escaped = next == '\\' && !escaped;
                    if strings {
                        out.push(next);
                    }
                }
                out.push('"');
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

/// The names of protocols and vendors that the core must not name (Q-4): the protocols of
/// discovery, and the vendors that `adapter-snmp` knows by their enterprise numbers.
const ADAPTER_NAMES: &[&str] = &[
    "snmp",
    "lldp",
    "cdp",
    "fdp",
    "edp",
    // The protocols of the spanning tree and of aggregation
    // (API-bridge-and-resolution-entries §34).
    "stp",
    "rstp",
    "mstp",
    "lacp",
    "pagp",
    "Cisco",
    "HP",
    "D-Link",
    "AVM",
    "Zyxel",
    "Extreme Networks",
    "Huawei",
    "Juniper",
    "Netgear",
    "TP-Link",
    "Fortinet",
    "Aruba",
    "MikroTik",
    "Arista",
    "Ubiquiti",
    "HPE",
];

/// The word parts of a text in lower case, split as `scripts/check-avoided-terms.sh` splits an
/// identifier: at each character that is not alphanumeric, between a lower case letter or a digit
/// and a capital, before the last capital of a run that a lower case letter follows, and between
/// letters and digits. So `lldp_port`, `D-Link`, and `LldpReport` are two parts each. A `v` before
/// a digit is a part of its own, so `cdpv2`, `CDPv2`, and `HPv2` are three parts each.
fn words(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let version = |i: usize| {
        matches!(chars.get(i), Some('v' | 'V'))
            && chars.get(i + 1).is_some_and(char::is_ascii_digit)
    };
    let mut parts = Vec::new();
    let mut part = String::new();
    for (i, &c) in chars.iter().enumerate() {
        if !c.is_alphanumeric() {
            if !part.is_empty() {
                parts.push(std::mem::take(&mut part));
            }
            continue;
        }
        if !part.is_empty() {
            let prev = chars[i - 1];
            let next_lower = chars.get(i + 1).is_some_and(|n| n.is_lowercase()) && !version(i + 1);
            let breaks = (c.is_uppercase() && (prev.is_lowercase() || prev.is_numeric()))
                || (c.is_uppercase() && prev.is_uppercase() && next_lower)
                || c.is_numeric() != prev.is_numeric()
                || version(i);
            if breaks {
                parts.push(std::mem::take(&mut part));
            }
        }
        part.extend(c.to_lowercase());
    }
    if !part.is_empty() {
        parts.push(part);
    }
    parts
}

/// Whether a line of code names one name of `ADAPTER_NAMES` in any case (Q-4). A name of one word
/// of four letters or more counts anywhere inside a word, as in `snmpv3` and `lldpd`; a shorter
/// name or a name of several words counts as a run of word parts, as in `HpSwitch` and `TpLink`,
/// or as one word part of its parts joined, as in `tplink` but not `ScopedLink`.
fn names(line: &str, name: &str) -> bool {
    let lower = name.to_lowercase();
    if lower.chars().count() >= 4 && lower.chars().all(char::is_alphanumeric) {
        line.to_lowercase().contains(&lower)
    } else {
        let wanted = words(name);
        let parts = words(line);
        parts.windows(wanted.len()).any(|w| w == wanted) || parts.contains(&wanted.concat())
    }
}

/// Each name of `ADAPTER_NAMES` in the code of one source file outside comments, a Rust or a
/// `.proto` file (Q-4).
fn name_violations(file: &str, source: &str) -> Vec<String> {
    let code = without_comments(source);
    let mut found = Vec::new();
    for (number, line) in code.lines().enumerate() {
        for name in ADAPTER_NAMES {
            if names(line, name) {
                found.push(format!("{file}:{}: {name} in a core crate", number + 1));
            }
        }
    }
    found
}

/// The file of the vendors that `adapter-snmp` knows, by their enterprise numbers.
const VENDORS_FILE: &str = "crates/adapter-snmp/src/vendors.rs";

/// Each vendor of `VENDORS` in the source of `VENDORS_FILE` that `ADAPTER_NAMES` lacks, and a
/// finding where the source holds no vendor that the case could read (Q-4).
fn vendor_violations(file: &str, source: &str) -> Vec<String> {
    let table = source
        .split_once("const VENDORS")
        .and_then(|(_, rest)| rest.split_once("];"))
        .map_or("", |(table, _)| table);
    let vendors: Vec<&str> = table
        .lines()
        .filter_map(|line| line.split('"').nth(1))
        .collect();
    if vendors.is_empty() {
        return vec![format!("{file}: no vendor of VENDORS was read")];
    }
    vendors
        .into_iter()
        .filter(|vendor| !ADAPTER_NAMES.contains(vendor))
        .map(|vendor| format!("{file}: the vendor {vendor} is not in ADAPTER_NAMES"))
        .collect()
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
            features: package["features"]
                .as_object()
                .unwrap()
                .iter()
                .map(|(name, values)| {
                    let values = values.as_array().unwrap().iter();
                    let values = values.map(|value| value.as_str().unwrap().to_owned());
                    (name.clone(), values.collect())
                })
                .collect(),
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
                    source: dep["source"].as_str().map(str::to_owned),
                    req: dep["req"].as_str().unwrap_or_default().to_owned(),
                    optional: dep["optional"].as_bool().unwrap_or_default(),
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

/// Each file under a directory, at any depth, whose name ends in the extension.
fn files_with(dir: &Path, extension: &str, found: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files_with(&path, extension, found);
        } else if path.extension().is_some_and(|ext| ext == extension) {
            found.push(path);
        }
    }
}

// Verifies: ARC-ports-and-adapters ARC-collector-between-core-and-protocols Q-4
// Verifies: OPS-rust-toolchain-gated-by-nuc API-subject-data-ends-after-absence
#[test]
fn the_workspace_keeps_the_dependency_rules() {
    let crates = workspace();
    assert!(
        crates.iter().any(|c| c.name == "core-model"),
        "the workspace was read"
    );
    assert!(
        crates.iter().any(|c| role(&c.name) == Role::Collector),
        "the workspace holds a crate of the role collector"
    );
    let mut found = dependency_violations(&crates, &allowlist());
    found.extend(placement_violations(&crates, &workspace_root()));
    found.extend(sqlite_violations(&crates));
    assert!(found.is_empty(), "{}", found.join("\n"));
}

// Verifies: Q-4
#[test]
fn the_core_names_no_protocol_or_vendor() {
    let mut files = Vec::new();
    for krate in workspace().iter().filter(|c| is_core(&c.name)) {
        let dir = krate.manifest.parent().unwrap();
        let before = files.len();
        files_with(&dir.join("src"), "rs", &mut files);
        assert!(
            files.len() > before,
            "{}: the sources were read",
            krate.name
        );
        if dir.join("build.rs").is_file() {
            files.push(dir.join("build.rs"));
        }
    }
    let build = workspace_root().join("crates/core-model/build.rs");
    assert!(
        files.contains(&build),
        "the build script of core-model was read"
    );
    let before = files.len();
    files_with(&workspace_root().join("schema"), "proto", &mut files);
    assert!(files.len() > before, "the schemas were read");
    let mut found = Vec::new();
    for file in files {
        let source = std::fs::read_to_string(&file).unwrap();
        found.extend(name_violations(&file.display().to_string(), &source));
    }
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
                files_with(&dir.join(sub), "rs", &mut files);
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
        features: BTreeMap::new(),
        deps: deps
            .iter()
            .map(|(n, k)| Dep {
                name: (*n).into(),
                features: Vec::new(),
                kind: *k,
                ..Dep::default()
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
        krate("collector", &[("core-app", Normal), ("core-model", Normal)]),
        krate(
            "adapter-r",
            &[
                ("collector", Normal),
                ("core-model", Normal),
                ("core-app", DepKind::Dev),
            ],
        ),
        krate(
            "app",
            &[
                ("core-app", Normal),
                ("mod-a", Normal),
                ("adapter-x", Normal),
                ("collector", Normal),
                ("adapter-r", Normal),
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
            ..Dep::default()
        });
    let allow = ["prost".to_owned(), "bytes".to_owned()].into();
    dependency_violations(&crates, &allow)
}

// Verifies: ARC-ports-and-adapters ARC-collector-between-core-and-protocols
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
        "tool",
        &[
            ("core-app", DepKind::Normal),
            ("adapter-x", DepKind::Normal),
        ],
    ));
    assert_eq!(
        dependency_violations(&crates, &["prost".to_owned()].into()),
        ["tool wires an adapter to the core, which only app may"]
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

// Verifies: OPS-rust-toolchain-gated-by-nuc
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
    crates.push(krate("tool", &[("tokio", DepKind::Normal)]));
    crates[1].deps.push(Dep {
        name: "tool".into(),
        features: Vec::new(),
        kind: DepKind::Normal,
        ..Dep::default()
    });
    assert_eq!(
        dependency_violations(&crates, &["prost".to_owned()].into()),
        ["core crate core-app depends on tool, which is not a core crate"]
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

// Verifies: ARC-collector-between-core-and-protocols
#[test]
fn a_core_crate_on_the_collector_fails() {
    assert_eq!(
        violations_with("core-app", "collector", DepKind::Normal),
        ["core crate core-app depends on the collector collector"]
    );
    assert_eq!(
        violations_with("mod-a", "collector", DepKind::Dev),
        ["core crate mod-a depends on the collector collector"]
    );
}

// Verifies: ARC-collector-between-core-and-protocols
#[test]
fn the_collector_on_an_adapter_or_app_fails() {
    assert_eq!(
        violations_with("collector", "adapter-r", DepKind::Normal),
        ["collector collector depends on adapter-r"]
    );
    assert_eq!(
        violations_with("collector", "app", DepKind::Dev),
        ["collector collector depends on app"]
    );
}

// Verifies: ARC-collector-between-core-and-protocols
#[test]
fn a_reader_with_a_normal_dependency_on_core_app_fails() {
    assert_eq!(
        violations_with("adapter-r", "core-app", DepKind::Normal),
        ["reader adapter-r depends on core-app, which only its tests may"]
    );
    assert!(violations_with("adapter-r", "core-app", DepKind::Dev).is_empty());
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

// Verifies: Q-4
#[test]
fn a_protocol_or_vendor_name_in_the_code_of_the_core_is_found_in_any_case() {
    let source = "\
pub fn f() -> &'static str {
    \"lldp\"
}
let lldp_port = SNMP;
let vendor = \"tp-link\";
let shape = \"extreme\";
let made = \"proto-a\";
let inside = \"slldpx\";
";
    assert_eq!(
        name_violations("f.rs", source),
        [
            "f.rs:2: lldp in a core crate",
            "f.rs:4: snmp in a core crate",
            "f.rs:4: lldp in a core crate",
            "f.rs:5: TP-Link in a core crate",
            "f.rs:8: lldp in a core crate",
        ]
    );
}

// Verifies: Q-4
#[test]
fn a_protocol_or_vendor_name_in_a_comment_of_the_core_passes() {
    let source = "\
//! Read by SNMP, as `proto-snmp` does.
/// The neighbours of LLDP and CDP.
pub fn f() {} // Cisco, after Net-SNMP
/* Zyxel
   Juniper */
";
    assert_eq!(name_violations("f.rs", source), Vec::<String>::new());
}

// Verifies: Q-4
#[test]
fn a_protocol_name_glued_to_letters_or_digits_in_the_code_of_the_core_is_found() {
    let source = "\
struct LldpReport;
fn snmp_target() -> SnmpTarget
let v = snmpv3;
const V: &str = SNMPv2c;
use lldpd;
let lldp_port = 1;
let vendor = \"D-Link\";
";
    assert_eq!(
        name_violations("f.rs", source),
        [
            "f.rs:1: lldp in a core crate",
            "f.rs:2: snmp in a core crate",
            "f.rs:3: snmp in a core crate",
            "f.rs:4: snmp in a core crate",
            "f.rs:5: lldp in a core crate",
            "f.rs:6: lldp in a core crate",
            "f.rs:7: D-Link in a core crate",
        ]
    );
}

// Verifies: Q-4
#[test]
fn a_short_or_several_word_name_in_the_code_of_the_core_is_found_by_its_word_parts() {
    let source = "\
struct HpSwitch;
let cdpCache = 1;
struct HPSwitch;
let cdp2 = 1;
struct TpLink;
let path = \"savedpath\";
";
    assert_eq!(
        name_violations("f.rs", source),
        [
            "f.rs:1: HP in a core crate",
            "f.rs:2: cdp in a core crate",
            "f.rs:3: HP in a core crate",
            "f.rs:4: cdp in a core crate",
            "f.rs:5: TP-Link in a core crate",
        ]
    );
}

// Verifies: Q-4
#[test]
fn a_several_word_vendor_name_written_as_one_lower_case_word_is_found() {
    let source = "\
mod tplink;
let dlink = 1;
struct Dlink;
const extremenetworks: u8 = 0;
";
    assert_eq!(
        name_violations("f.rs", source),
        [
            "f.rs:1: TP-Link in a core crate",
            "f.rs:2: D-Link in a core crate",
            "f.rs:3: D-Link in a core crate",
            "f.rs:4: Extreme Networks in a core crate",
        ]
    );
}

// Verifies: Q-4
#[test]
fn a_short_name_with_a_version_letter_behind_it_is_found() {
    let source = "\
let v = cdpv2;
const V: &str = CDPv2;
struct HPv2;
struct CDPV2;
";
    assert_eq!(
        name_violations("f.rs", source),
        [
            "f.rs:1: cdp in a core crate",
            "f.rs:2: cdp in a core crate",
            "f.rs:3: HP in a core crate",
            "f.rs:4: cdp in a core crate",
        ]
    );
}

// Verifies: Q-4 API-bridge-and-resolution-entries
#[test]
fn a_name_of_the_spanning_tree_or_of_aggregation_in_the_code_of_the_core_is_found() {
    let source = "\
struct StpState;
let stp_port = 1;
let mode = RSTP;
let ports = mstp_instances;
struct LacpPartner;
let partner = selflacpx;
let pagp = 1;
let spanning_tree = 1;
let step = \"stop\";
";
    assert_eq!(
        name_violations("f.rs", source),
        [
            "f.rs:1: stp in a core crate",
            "f.rs:2: stp in a core crate",
            "f.rs:3: rstp in a core crate",
            "f.rs:4: mstp in a core crate",
            "f.rs:5: lacp in a core crate",
            "f.rs:6: lacp in a core crate",
            "f.rs:7: pagp in a core crate",
        ]
    );
}

// Verifies: Q-4
#[test]
fn a_word_that_only_holds_the_letters_of_a_joined_name_passes() {
    let source = "\
pub struct ScopedLink;
fn links() -> Vec<ScopedLink>
";
    assert_eq!(name_violations("f.rs", source), Vec::<String>::new());
}

// Verifies: Q-4
#[test]
fn a_v_that_no_digit_follows_is_no_version_letter() {
    assert_eq!(
        name_violations("f.rs", "let hpvalue = 1;\n"),
        Vec::<String>::new()
    );
}

// Verifies: Q-4
#[test]
fn a_protocol_name_in_a_field_of_a_schema_is_found_but_not_in_its_comments() {
    let field = "message Neighbor {\n  string lldp_port = 1;\n}\n";
    assert_eq!(
        name_violations("n.proto", field),
        ["n.proto:2: lldp in a core crate"]
    );
    let comment =
        "message Neighbor {\n  // The port, as lldp_port names it.\n  string port = 1;\n}\n";
    assert_eq!(name_violations("n.proto", comment), Vec::<String>::new());
}

// Verifies: Q-4
#[test]
fn a_vendor_of_the_snmp_adapter_that_the_names_of_the_core_lack_fails() {
    let root = workspace_root();
    let source = std::fs::read_to_string(root.join(VENDORS_FILE)).unwrap();
    assert_eq!(
        vendor_violations(VENDORS_FILE, &source),
        Vec::<String>::new()
    );
    let added = source.replacen(
        "(47196, \"HPE\"),",
        "(47196, \"HPE\"),\n    (1, \"Acme\"),",
        1,
    );
    assert_ne!(added, source, "the copy holds the added vendor");
    assert_eq!(
        vendor_violations("vendors.rs", &added),
        ["vendors.rs: the vendor Acme is not in ADAPTER_NAMES"]
    );
}

// Verifies: API-subject-data-ends-after-absence
#[test]
fn rusqlite_outside_adapter_sqlite_or_without_bundled_fails() {
    let rusqlite = |name: &str, features: &[&str]| {
        let mut krate = krate(name, &[("core-app", DepKind::Normal)]);
        krate.deps.push(Dep {
            name: "rusqlite".into(),
            kind: DepKind::Normal,
            features: features.iter().map(|f| (*f).to_owned()).collect(),
            ..Dep::default()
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

// Verifies: API-proto-snmp-on-the-release
#[test]
fn the_workspace_keeps_the_snmp_library_in_its_adapter() {
    let manifest = std::fs::read_to_string(workspace_root().join("Cargo.toml")).unwrap();
    assert_eq!(
        snmp_violations(&workspace(), &manifest),
        Vec::<String>::new()
    );
}

const REV: &str = "8e01bff76fc28fafea54846c0938257d580d50f6";

/// An exact requirement, as the tests' own data.
const EXACT: &str = "=0.20.2";

fn snmp_adapter(proto: Option<&str>, async_kind: DepKind, async_req: &str) -> Krate {
    let mut adapter = krate("adapter-snmp", &[("core-model", DepKind::Normal)]);
    adapter.deps.push(Dep {
        name: "proto-snmp".into(),
        source: proto.map(str::to_owned),
        ..Dep::default()
    });
    adapter.deps.push(Dep {
        name: "async-snmp".into(),
        kind: async_kind,
        req: async_req.into(),
        source: Some("registry+https://github.com/rust-lang/crates.io-index".into()),
        ..Dep::default()
    });
    adapter
}

fn imedge_source(rev: &str) -> String {
    format!("git+{IMEDGE}?rev={rev}")
}

fn sound_snmp_adapter() -> Krate {
    snmp_adapter(Some(&imedge_source(REV)), DepKind::Dev, EXACT)
}

// Verifies: API-proto-snmp-on-the-release
#[test]
fn the_sound_snmp_adapter_passes() {
    let manifest = "[patch.crates-io]\nother = { path = \"x\" }\n\n[workspace.dependencies]\n\
                    async-snmp = \"=0.20.2\"\n";
    assert_eq!(
        snmp_violations(&[sound_snmp_adapter()], manifest),
        Vec::<String>::new()
    );
}

// Verifies: API-proto-snmp-on-the-release
#[test]
fn another_crate_on_an_snmp_library_fails() {
    let mut other = krate("adapter-x", &[("async-snmp", DepKind::Dev)]);
    other.deps.push(Dep {
        name: "proto-snmp".into(),
        ..Dep::default()
    });
    assert_eq!(
        snmp_violations(&[other], ""),
        [
            "adapter-x depends on async-snmp",
            "adapter-x depends on proto-snmp"
        ]
    );
}

// Verifies: API-proto-snmp-on-the-release
#[test]
fn proto_snmp_not_pinned_by_rev_in_imedge_fails() {
    for source in [
        Some("git+https://github.com/mbrigl/imedge?branch=main".to_owned()),
        Some(
            "git+https://example.org/imedge?rev=8e01bff76fc28fafea54846c0938257d580d50f6"
                .to_owned(),
        ),
        Some(imedge_source("8e01bff")),
        None,
    ] {
        let adapter = snmp_adapter(source.as_deref(), DepKind::Dev, EXACT);
        let found = snmp_violations(&[adapter], "");
        assert_eq!(found.len(), 1, "{source:?}: {found:?}");
        assert!(found[0].contains("not from"), "{found:?}");
    }
}

// Verifies: API-proto-snmp-on-the-release
#[test]
fn a_patch_of_async_snmp_under_its_name_fails() {
    for manifest in [
        "[workspace]\n\n[patch.crates-io]\nasync-snmp = { git = \"https://example.org/x\" }\n",
        "[patch.crates-io]\n\"async-snmp\" = { path = \"vendor/async-snmp\" }\n",
        "[patch.\"https://github.com/rust-lang/crates.io-index\"]\nasync-snmp = { path = \"x\" }\n",
        "[patch.crates-io.async-snmp]\npath = \"vendor/async-snmp\"\n",
        "[patch.crates-io.\"async-snmp\"]\npath = \"vendor/async-snmp\"\n",
    ] {
        assert_eq!(
            snmp_violations(&[sound_snmp_adapter()], manifest),
            ["the root Cargo.toml patches async-snmp"],
            "{manifest}"
        );
    }
}

// Verifies: API-proto-snmp-on-the-release
#[test]
fn a_dev_dependency_on_async_snmp_without_an_exact_requirement_fails() {
    for req in [
        "^0.20.2", "0.20.2", "=0.20", "=0.20.*", ">=0.20.2", "~0.20.2", "*", "",
    ] {
        let adapter = snmp_adapter(Some(&imedge_source(REV)), DepKind::Dev, req);
        assert_eq!(
            snmp_violations(&[adapter], ""),
            [format!(
                "adapter-snmp takes async-snmp as Dev {req}, not as a dev-dependency with an \
                 exact requirement"
            )],
            "{req}"
        );
    }
}

// Verifies: API-proto-snmp-on-the-release
#[test]
fn a_normal_or_build_dependency_on_async_snmp_fails() {
    for kind in [DepKind::Normal, DepKind::Build] {
        let adapter = snmp_adapter(Some(&imedge_source(REV)), kind, EXACT);
        assert_eq!(
            snmp_violations(&[adapter], ""),
            [format!(
                "adapter-snmp takes async-snmp as {kind:?} {EXACT}, not as a dev-dependency \
                 with an exact requirement"
            )],
            "{kind:?}"
        );
    }
}

// Verifies: API-proto-snmp-on-the-release
#[test]
fn a_patch_of_async_snmp_under_another_key_fails() {
    for manifest in [
        "[patch.crates-io]\nsnmp = { git = \"https://example.org/x\", package = \"async-snmp\" }\n",
        "[patch.crates-io]\nsnmp = {path=\"x\",package='async-snmp'}\n",
        "[patch.crates-io.snmp]\npath = \"vendor/async-snmp\"\npackage = \"async-snmp\"\n",
    ] {
        assert_eq!(
            snmp_violations(&[sound_snmp_adapter()], manifest),
            ["the root Cargo.toml patches async-snmp"],
            "{manifest}"
        );
    }
}

// Verifies: API-proto-snmp-on-the-release
#[test]
fn the_lock_file_holds_the_one_async_snmp_of_the_requirement() {
    let lock = std::fs::read_to_string(workspace_root().join("Cargo.lock")).unwrap();
    assert_eq!(lock_violations(&workspace(), &lock), Vec::<String>::new());
}

/// A lock file of the tests' own data, with a package of each name, version, and source given.
fn lock(packages: &[(&str, &str, &str)]) -> String {
    let mut lock = "version = 4\n".to_owned();
    for (name, version, source) in packages {
        lock.push_str(&format!(
            "\n[[package]]\nname = \"{name}\"\nversion = \"{version}\"\nsource = \"{source}\"\n\
             dependencies = [\n \"async-snmp\",\n]\n"
        ));
    }
    lock
}

// Verifies: API-proto-snmp-on-the-release
#[test]
fn the_sound_lock_file_passes() {
    let sound = lock(&[
        ("proto-snmp", "0.1.0", &imedge_source(REV)),
        ("async-snmp", "0.20.2", CRATES_IO),
    ]);
    assert_eq!(
        lock_violations(&[sound_snmp_adapter()], &sound),
        Vec::<String>::new()
    );
}

// Verifies: API-proto-snmp-on-the-release
#[test]
fn a_lock_file_with_no_async_snmp_fails() {
    let none = lock(&[("proto-snmp", "0.1.0", &imedge_source(REV))]);
    assert_eq!(
        lock_violations(&[sound_snmp_adapter()], &none),
        ["Cargo.lock holds 0 packages async-snmp, not one"]
    );
}

// Verifies: API-proto-snmp-on-the-release
#[test]
fn a_lock_file_with_two_async_snmp_fails() {
    let two = lock(&[
        ("async-snmp", "0.18.1", CRATES_IO),
        ("async-snmp", "0.20.2", CRATES_IO),
    ]);
    assert_eq!(
        lock_violations(&[sound_snmp_adapter()], &two),
        ["Cargo.lock holds 2 packages async-snmp, not one"]
    );
}

// Verifies: API-proto-snmp-on-the-release
#[test]
fn a_lock_file_with_async_snmp_from_a_git_source_fails() {
    let source = format!("{}#{REV}", imedge_source(REV));
    let git = lock(&[("async-snmp", "0.20.2", &source)]);
    assert_eq!(
        lock_violations(&[sound_snmp_adapter()], &git),
        [format!(
            "Cargo.lock takes async-snmp from {source}, not from crates.io"
        )]
    );
}

// Verifies: API-proto-snmp-on-the-release
#[test]
fn a_requirement_that_differs_from_the_lock_file_fails() {
    let locked = lock(&[("async-snmp", "0.20.2", CRATES_IO)]);
    let adapter = snmp_adapter(Some(&imedge_source(REV)), DepKind::Dev, "=0.20.1");
    assert_eq!(
        lock_violations(&[adapter], &locked),
        ["adapter-snmp requires async-snmp =0.20.1, but Cargo.lock holds 0.20.2"]
    );
}

// Verifies: API-proto-snmp-on-the-release
#[test]
fn the_notice_names_the_pinned_commit_and_no_async_snmp() {
    let notice = std::fs::read_to_string(workspace_root().join("NOTICE")).unwrap();
    assert_eq!(
        notice_violations(&workspace(), &notice),
        Vec::<String>::new()
    );
}

/// The origin of proto-snmp in a `NOTICE` of the tests' own data, at the commit given.
fn notice_at(commit: &str) -> String {
    format!(
        "proto-snmp\n  Origin:  https://github.com/mbrigl/imedge, crates/proto-snmp, at commit\n\
         \x20          {commit}\n  License: MIT\n  Its LICENSE at that commit states it.\n"
    )
}

// Verifies: API-proto-snmp-on-the-release
#[test]
fn a_notice_that_names_async_snmp_fails() {
    let notice = format!(
        "{}\n  It builds on async-snmp from crates.io.\n",
        notice_at(REV)
    );
    assert_eq!(
        notice_violations(&[sound_snmp_adapter()], &notice),
        ["NOTICE names async-snmp"]
    );
}

// Verifies: API-proto-snmp-on-the-release
#[test]
fn a_notice_whose_commit_differs_from_the_rev_fails() {
    let old = "7c7c62a78bce723f27b6debb0495f6bc2384ea23";
    assert_eq!(
        notice_violations(&[sound_snmp_adapter()], &notice_at(old)),
        [format!(
            "NOTICE names commit {old} of proto-snmp, but adapter-snmp pins {REV}"
        )]
    );
}

// Verifies: API-proto-snmp-on-the-release
#[test]
fn a_notice_that_names_no_commit_fails() {
    let notice = "proto-snmp\n  Origin:  https://github.com/mbrigl/imedge, crates/proto-snmp\n";
    assert_eq!(
        notice_violations(&[sound_snmp_adapter()], notice),
        ["NOTICE names no commit of proto-snmp"]
    );
}

/// The HTTP and TLS libraries only `adapter-rest` may name, in any kind
/// (API-rest-on-axum-with-tokens §1).
const HTTP_LIBRARIES: [&str; 6] = [
    "axum",
    "axum-server",
    "hyper",
    "tower",
    "rustls",
    "tokio-rustls",
];

/// The crypto provider of rustls the API must not build (API-rest-on-axum-with-tokens §3).
const AWS_LC: [&str; 2] = ["aws-lc-rs", "aws-lc-sys"];

/// Each crate but `adapter-rest` that depends on an HTTP or TLS library, and each package of the
/// lock file that is aws-lc-rs or aws-lc-sys.
fn rest_violations(crates: &[Krate], lock: &str) -> Vec<String> {
    let mut found = Vec::new();
    for krate in crates.iter().filter(|c| c.name != "adapter-rest") {
        for dep in krate
            .deps
            .iter()
            .filter(|d| HTTP_LIBRARIES.contains(&d.name.as_str()))
        {
            found.push(format!("{} depends on {}", krate.name, dep.name));
        }
    }
    for line in lock.lines() {
        if let Some(name) = line
            .strip_prefix("name = \"")
            .and_then(|rest| rest.strip_suffix('"'))
            .filter(|name| AWS_LC.contains(name))
        {
            found.push(format!("the dependency graph holds {name}"));
        }
    }
    found
}

// Verifies: API-rest-on-axum-with-tokens
#[test]
fn the_workspace_keeps_http_and_tls_in_the_rest_adapter_and_aws_lc_out() {
    let lock = std::fs::read_to_string(workspace_root().join("Cargo.lock")).unwrap();
    assert!(lock.contains("name = \"rustls\""), "the lock file was read");
    assert_eq!(rest_violations(&workspace(), &lock), Vec::<String>::new());
}

// Verifies: API-rest-on-axum-with-tokens
#[test]
fn an_http_library_outside_adapter_rest_or_aws_lc_in_the_graph_fails() {
    let rest = krate(
        "adapter-rest",
        &[("axum", DepKind::Normal), ("rustls", DepKind::Dev)],
    );
    assert!(rest_violations(std::slice::from_ref(&rest), "").is_empty());
    for library in HTTP_LIBRARIES {
        for kind in [DepKind::Normal, DepKind::Dev, DepKind::Build] {
            let app = krate("app", &[(library, kind)]);
            assert_eq!(
                rest_violations(&[rest.clone(), app], ""),
                [format!("app depends on {library}")]
            );
        }
    }
    let lock = "[[package]]\nname = \"aws-lc-rs\"\nversion = \"1.0.0\"\n\n[[package]]\nname = \"aws-lc-sys\"\n";
    assert_eq!(
        rest_violations(&[rest], lock),
        [
            "the dependency graph holds aws-lc-rs",
            "the dependency graph holds aws-lc-sys"
        ]
    );
}

// Verifies: OPS-rust-toolchain-gated-by-nuc
#[test]
fn only_fuzz_enables_the_seam_of_adapter_snmp() {
    assert_eq!(fuzzing_violations(&workspace()), Vec::<String>::new());
}

// Verifies: OPS-rust-toolchain-gated-by-nuc
#[test]
fn a_crate_but_fuzz_that_enables_the_seam_fails() {
    let on_seam = |name: &str| {
        let mut krate = krate(name, &[]);
        krate.deps.push(Dep {
            name: "adapter-snmp".into(),
            features: vec!["fuzzing".into()],
            ..Dep::default()
        });
        krate
    };
    assert!(fuzzing_violations(&[on_seam("fuzz")]).is_empty());
    assert!(fuzzing_violations(&[krate("app", &[("adapter-snmp", DepKind::Normal)])]).is_empty());
    let expected = ["app enables the feature fuzzing of adapter-snmp, which only fuzz may"];
    assert_eq!(fuzzing_violations(&[on_seam("app")]), expected);
    let mut by_feature = krate("app", &[("adapter-snmp", DepKind::Normal)]);
    by_feature
        .features
        .insert("seam".into(), vec!["adapter-snmp/fuzzing".into()]);
    assert_eq!(fuzzing_violations(&[by_feature]), expected);
}

/// The crate that alone may name the cipher of the credentials
/// (SEC-credentials-sealed-in-sqlite §1).
const SEALER: &str = "adapter-secrets-file";

/// Each crate but `adapter-secrets-file` that depends on chacha20poly1305, in any kind.
fn cipher_violations(crates: &[Krate]) -> Vec<String> {
    crates
        .iter()
        .filter(|krate| krate.name != SEALER)
        .flat_map(|krate| {
            krate
                .deps
                .iter()
                .filter(|dep| dep.name == "chacha20poly1305")
                .map(|_| format!("{} depends on chacha20poly1305", krate.name))
        })
        .collect()
}

// Verifies: SEC-credentials-sealed-in-sqlite
#[test]
fn the_workspace_keeps_the_cipher_of_the_credentials_in_its_adapter() {
    let crates = workspace();
    assert!(
        crates.iter().any(|c| c.name == SEALER),
        "the workspace was read"
    );
    assert_eq!(cipher_violations(&crates), Vec::<String>::new());
}

// Verifies: SEC-credentials-sealed-in-sqlite
#[test]
fn the_cipher_outside_adapter_secrets_file_fails_in_any_kind() {
    let sealer = krate(SEALER, &[("chacha20poly1305", DepKind::Normal)]);
    assert!(cipher_violations(std::slice::from_ref(&sealer)).is_empty());
    for kind in [DepKind::Normal, DepKind::Dev, DepKind::Build] {
        for name in ["core-app", "adapter-sqlite", "app"] {
            let other = krate(name, &[("chacha20poly1305", kind)]);
            assert_eq!(
                cipher_violations(&[sealer.clone(), other]),
                [format!("{name} depends on chacha20poly1305")],
                "{kind:?}"
            );
        }
    }
}

// Verifies: ARC-protobuf-schemas
#[test]
fn the_workspace_keeps_the_decoding_of_payloads_out_of_core_app() {
    let crates = workspace();
    assert!(
        crates.iter().any(|c| c
            .deps
            .iter()
            .any(|d| d.name == "core-app" && d.features.iter().any(|f| f == "contract"))),
        "an adapter enables the contract tests of core-app"
    );
    assert_eq!(payload_violations(&crates), Vec::<String>::new());
}

/// `core-app` with prost optional behind `contract`, and an adapter whose tests enable it.
fn sound_contract() -> Vec<Krate> {
    let mut core_app = krate("core-app", &[("core-model", DepKind::Normal)]);
    core_app.deps.push(Dep {
        name: "prost".into(),
        optional: true,
        ..Dep::default()
    });
    core_app
        .features
        .insert("contract".into(), vec!["dep:prost".into()]);
    let mut adapter = krate("adapter-m", &[("core-app", DepKind::Normal)]);
    adapter.deps.push(Dep {
        name: "core-app".into(),
        kind: DepKind::Dev,
        features: vec!["contract".into()],
        ..Dep::default()
    });
    vec![
        krate("core-model", &[("prost", DepKind::Normal)]),
        core_app,
        adapter,
    ]
}

// Verifies: ARC-protobuf-schemas
#[test]
fn the_sound_contract_workspace_passes() {
    assert_eq!(payload_violations(&sound_contract()), Vec::<String>::new());
}

// Verifies: ARC-protobuf-schemas
#[test]
fn prost_as_a_normal_dependency_of_core_app_fails() {
    let mut crates = sound_contract();
    crates[1].deps.push(Dep {
        name: "prost".into(),
        ..Dep::default()
    });
    assert_eq!(
        payload_violations(&crates),
        ["core-app depends on prost, which only its feature contract may enable"]
    );
}

// Verifies: ARC-protobuf-schemas
#[test]
fn an_adapter_that_enables_the_contract_but_as_a_dev_dependency_fails() {
    let expected =
        ["adapter-m enables the feature contract of core-app, which only a dev-dependency may"];
    for kind in [DepKind::Normal, DepKind::Build] {
        let mut crates = sound_contract();
        crates[2].deps.push(Dep {
            name: "core-app".into(),
            kind,
            features: vec!["contract".into()],
            ..Dep::default()
        });
        assert_eq!(payload_violations(&crates), expected, "{kind:?}");
    }
    for feature in ["core-app/contract", "core-app?/contract"] {
        let mut crates = sound_contract();
        crates[2]
            .features
            .insert("tests".into(), vec![feature.into()]);
        assert_eq!(payload_violations(&crates), expected, "{feature}");
    }
}

// Verifies: ARC-protobuf-schemas
#[test]
fn prost_enabled_by_another_feature_of_core_app_fails() {
    for (feature, value) in [
        ("default", "dep:prost"),
        ("default", "prost"),
        ("wire", "prost/std"),
    ] {
        let mut crates = sound_contract();
        crates[1]
            .features
            .insert(feature.into(), vec![value.into()]);
        assert_eq!(
            payload_violations(&crates),
            [format!(
                "core-app enables prost through the feature {feature}, which only contract may enable"
            )],
            "{feature} = [{value}]"
        );
    }
}

/// The name of each public function of the source whose result may be an error of the open: each
/// that opens an application.
fn openers(source: &str) -> Vec<String> {
    let code = code_only(source);
    code.split("pub fn ")
        .skip(1)
        .filter(|function| {
            function
                .split('{')
                .next()
                .is_some_and(|signature| signature.contains("OpenError"))
        })
        .map(|function| {
            function
                .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                .next()
                .unwrap_or_default()
                .to_owned()
        })
        .collect()
}

// Verifies: SEC-credentials-sealed-in-sqlite
/// The application opens one way, the way `scout serve` opens it: so every application a test
/// opens has its keyring discard through the gate of its runs (§13).
#[test]
fn one_constructor_opens_the_application_and_scout_serve_calls_it() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    files_with(&src, "rs", &mut files);
    let mut found = Vec::new();
    for file in &files {
        found.extend(openers(&std::fs::read_to_string(file).unwrap()));
    }
    assert_eq!(found, ["open"]);
    // One gate, and one keyring on it, whatever a second constructor would return (clause 13).
    let code: String = files
        .iter()
        .map(|file| code_only(&std::fs::read_to_string(file).unwrap()))
        .collect();
    assert_eq!(code.matches("Gate::new(").count(), 1, "one gate");
    assert_eq!(code.matches("Keyring::open(").count(), 1, "one keyring");
    let serve = code_only(&std::fs::read_to_string(src.join("serve.rs")).unwrap());
    assert!(
        serve.contains("App::open("),
        "scout serve opens no App::open"
    );
}

// Verifies: SEC-credentials-sealed-in-sqlite
#[test]
fn an_opener_is_found_but_not_in_comments_or_strings() {
    let source = "pub fn open(c: &Config) -> Result<Self, OpenError> {}\n\
                  // pub fn shown(c: &Config) -> Result<Self, OpenError> {}\n\
                  pub fn other() -> &'static str { \"OpenError\" }\n\
                  pub fn opened(\n    c: &Config,\n) -> Result<App, crate::OpenError> {}\n\
                  fn private() -> Result<Self, OpenError> {}\n";
    assert_eq!(openers(source), ["open", "opened"]);
}
