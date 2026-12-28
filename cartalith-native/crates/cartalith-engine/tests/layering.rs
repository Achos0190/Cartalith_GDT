//! **GT-layer: the crate-graph layering test** (`REFACTOR_PLAN.md` §2 GT-layer, §3.1 G0-j, 2026-12-21).
//!
//! The refactor splits `cartalith-godot` into `cartalith-render`, `cartalith-app` and glue
//! (`CRATE_GRAPH_TARGET.md` §2). This test is the standing check that the dependency graph keeps pointing down
//! while that happens, and that Godot-free code only leaves `cartalith-godot`, never arrives in it.
//!
//! **What it reads:** every `Cargo.toml` of the workspace (the root's and each `crates/*/Cargo.toml`), parsed by
//! [`parse_manifest`]. **Why a hand parser:** no TOML crate is in the workspace's lock file, and adding one is a
//! `Cargo.toml` edit this step may not make. The parser is minimal and **strict**: it handles exactly the shapes
//! the manifests use (`[dependencies]`, `[dev-dependencies]`, `[build-dependencies]`, `[target.<cfg>.…]`, dotted
//! `[dependencies.x]` tables, inline tables and `x.key = …` dotted keys, multi-line arrays and inline tables,
//! `package = "…"` renames, `[features]`) and **fails on a line it cannot classify**, so a manifest shape it does
//! not understand is a red test, never a silent gap.
//!
//! **Rules checked now** (the rank table [`RANKS`] is the one place the layering lives, per
//! `CRATE_GRAPH_TARGET.md` §4: where this and that document disagree, this is right):
//! 1. every workspace crate is ranked (and the directory name is the package name);
//! 2. a normal or build dependency on a workspace crate goes strictly down in rank;
//! 3. a dev-dependency goes strictly down too, **except the two edges in [`ALLOWED_UPWARD_DEV`]**
//!    (`cartalith-gpu` to `cartalith-engine` and `cartalith-civ`, the cycle step T9 removes). Each allowance must
//!    still be needed: a stale one is a failure, so removing the cycle forces removing the allowance, which turns
//!    the rule fully on;
//! 4. `cartalith-jsmath`, `cartalith-noise` and `cartalith-rng` have no workspace dependency;
//! 5. only `cartalith-godot` depends on the `godot` crate;
//! 6. only `cartalith-gpu` depends on `wgpu`;
//! 9. **`stage-trace`** (`G0-c`) is default-off in every crate: not in a `default` feature's closure, and no
//!    dependency entry enables it. Passes today because no crate defines the feature yet; the check is real (see
//!    its mutants) so the day lane A adds the feature a default-on one is caught.
//!
//! **Rules pending**, reported by [`workspace_layering_holds`] and not enforced: **7** (only `cartalith-render`
//! depends on the export codecs, from T3) and **8** (no test target `#[path]`-includes another target's source,
//! from T2). Rule 8's present state is held by [`path_includes_are_the_known_18`], which pins today's 18 includes
//! (`REFACTOR_PLAN.md` §4.4) so none is added and each is removed as its step lands.
//!
//! **The ratchet** ([`godot_free_lines_never_rise`]): Godot-free lines inside `cartalith-godot/src` may only fall
//! (`REFACTOR_PLAN.md` §4.1). The test applies §4.1's own definition of a Godot hit to each top-level item of each
//! source file, so mixed files and `lib.rs` are counted by their Godot-free parts, and pins each file's count.
//!
//! **Mutants** run in memory on the real manifests' text ([`mutated`]: one exact-once literal replacement) and
//! each must turn exactly its rule red against the green control.
//!
//! **Must never:** read the network or a file outside the repository, write anything, or accept a manifest line
//! it cannot classify.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};

// ---------------------------------------------------------------------------
// The rank table and the standing exceptions
// ---------------------------------------------------------------------------

/// `CRATE_GRAPH_TARGET.md` §2's target ranks, written out (the doc's table is prose; this is the rule). A crate
/// with a larger rank may depend on one with a smaller rank, never the reverse. `cartalith-render` (7) and
/// `cartalith-app` (8) do not exist yet (T3, T4-T5); they are ranked so their first `Cargo.toml` passes rule 1 and
/// is held to rule 2 from its first commit. `cartalith-godot` is 9 (its `Today` rank 7 in §1 is the pre-split one).
const RANKS: &[(&str, u8)] = &[
    ("cartalith-jsmath", 0),
    ("cartalith-noise", 0),
    ("cartalith-rng", 0),
    ("cartalith-trace", 0),
    ("cartalith-vault", 0),
    ("cartalith-spatial", 1),
    ("cartalith-urban", 1),
    ("cartalith-assets", 1),
    ("cartalith-llm", 1),
    ("cartalith-knowledge", 1),
    ("cartalith-llm-loopback", 2),
    ("cartalith-io", 2),
    ("cartalith-terrain", 2),
    ("cartalith-climate", 3),
    ("cartalith-hydrology", 3),
    ("cartalith-erosion", 3),
    ("cartalith-gpu", 4),
    ("cartalith-engine", 5),
    ("cartalith-civ", 6),
    ("cartalith-render", 7),
    ("cartalith-app", 8),
    ("cartalith-godot", 9),
];

/// The crates that depend on no workspace crate (rule 4): `CRATE_GRAPH_TARGET.md` §4 item 4.
const LEAVES: &[&str] = &["cartalith-jsmath", "cartalith-noise", "cartalith-rng"];

/// The two dev-dependency edges that point up today (`CRATE_GRAPH_TARGET.md` §1 item 1): `(crate, dependency,
/// step that removes it)`. `cartalith-gpu`'s manifest calls the cycle deliberate; T9 moves its two tests and two
/// examples to `cartalith-civ`. Each entry must still exist (see [`check`]).
const ALLOWED_UPWARD_DEV: &[(&str, &str, &str)] = &[("cartalith-gpu", "cartalith-engine", "T9"), ("cartalith-gpu", "cartalith-civ", "T9")];

/// The export codecs rule 7 reserves for `cartalith-render` (`CRATE_GRAPH_TARGET.md` §4 item 7; `image` stays in
/// assets and vault). Reported, not enforced, until T3.
const CODECS: &[&str] = &["png", "tiff", "jpeg-encoder", "pdf-writer", "moxcms"];

/// The feature name rule 9 keeps off by default (`REFACTOR_PLAN.md` G0-c).
const STAGE_TRACE: &str = "stage-trace";

fn rank(name: &str) -> Option<u8> {
    RANKS.iter().find(|(n, _)| *n == name).map(|&(_, r)| r)
}

// ---------------------------------------------------------------------------
// A strict, minimal Cargo.toml reader
// ---------------------------------------------------------------------------

/// Which dependency table an edge came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Normal,
    Dev,
    Build,
}

/// One declared dependency, after the `package = "…"` rename is resolved.
#[derive(Clone, Debug)]
struct Dep {
    kind: Kind,
    /// `Some(cfg)` inside `[target.<cfg>.…]`; the root manifest's `[workspace.dependencies]` is `Some("workspace")`.
    target: Option<String>,
    /// The key the manifest wrote.
    name: String,
    /// The package it resolves to (`package = "x"` if given, else the key). Rules read this, never the key, so a
    /// rename cannot hide an edge.
    pkg: String,
    /// The features the entry turns on.
    features: Vec<String>,
    /// `workspace = true` (written `x.workspace = true`, `{ workspace = true, … }` or `workspace = true` in a
    /// `[dependencies.x]` table): the entry inherits the root's `[workspace.dependencies]` entry of the same key,
    /// whose own `package = "…"` rename is the real package. [`resolve_inherited`] applies it; until then `pkg`
    /// is only the key.
    inherits: bool,
}

/// What the rules need from one manifest.
#[derive(Debug, Default)]
struct Manifest {
    /// `[package] name`, absent for the workspace root.
    package: Option<String>,
    deps: Vec<Dep>,
    /// `[features]`: name to its items, verbatim.
    features: BTreeMap<String, Vec<String>>,
}

/// Where the reader is in the file.
enum Section {
    /// A table whose content no rule reads (`[package]` is read for its name only; see [`parse_manifest`]).
    Ignored,
    Package,
    Features,
    /// `[dependencies]`-style table: each statement declares one dependency.
    Deps(Kind, Option<String>),
    /// `[dependencies.x]`-style table: each statement is one key of dependency `x`.
    DepTable(Kind, Option<String>, String),
}

/// Splits `s` at top-level occurrences of `sep` (outside `"…"` and `'…'`, and outside `[]` and `{}`).
fn split_top(s: &str, sep: char) -> Vec<String> {
    let (mut out, mut cur) = (Vec::new(), String::new());
    let (mut quote, mut depth) = (None::<char>, 0i32);
    let mut prev_escape = false;
    for c in s.chars() {
        match quote {
            Some(q) => {
                if q == '"' && c == '\\' && !prev_escape {
                    prev_escape = true;
                    cur.push(c);
                    continue;
                }
                if c == q && !prev_escape {
                    quote = None;
                }
                prev_escape = false;
                cur.push(c);
            }
            None => {
                if c == '"' || c == '\'' {
                    quote = Some(c);
                } else if c == '[' || c == '{' {
                    depth += 1;
                } else if c == ']' || c == '}' {
                    depth -= 1;
                }
                if c == sep && depth == 0 {
                    out.push(std::mem::take(&mut cur));
                } else {
                    cur.push(c);
                }
            }
        }
    }
    out.push(cur);
    out
}

/// `line` with a trailing `# comment` removed (a `#` inside quotes stays).
fn strip_comment(line: &str) -> &str {
    let mut quote = None::<char>;
    let mut prev_escape = false;
    for (i, c) in line.char_indices() {
        match quote {
            Some(q) => {
                if q == '"' && c == '\\' && !prev_escape {
                    prev_escape = true;
                    continue;
                }
                if c == q && !prev_escape {
                    quote = None;
                }
                prev_escape = false;
            }
            None => {
                if c == '"' || c == '\'' {
                    quote = Some(c);
                } else if c == '#' {
                    return &line[..i];
                }
            }
        }
    }
    line
}

/// How many `[`/`{` are still open at the end of `s` (outside quotes): a statement continues while it is positive.
fn open_depth(s: &str) -> i32 {
    let (mut quote, mut d) = (None::<char>, 0i32);
    let mut prev_escape = false;
    for c in s.chars() {
        match quote {
            Some(q) => {
                if q == '"' && c == '\\' && !prev_escape {
                    prev_escape = true;
                    continue;
                }
                if c == q && !prev_escape {
                    quote = None;
                }
                prev_escape = false;
            }
            None => match c {
                '"' | '\'' => quote = Some(c),
                '[' | '{' => d += 1,
                ']' | '}' => d -= 1,
                _ => {}
            },
        }
    }
    d
}

/// A key or header segment without its quotes.
fn unquote(s: &str) -> String {
    let s = s.trim();
    for q in ['"', '\''] {
        if let Some(inner) = s.strip_prefix(q).and_then(|r| r.strip_suffix(q)) {
            return inner.to_string();
        }
    }
    s.to_string()
}

/// Every quoted string inside `value` (an array's items, or one string).
fn strings_in(value: &str) -> Vec<String> {
    split_top(value.trim().trim_start_matches('[').trim_end_matches(']'), ',')
        .iter()
        .map(|p| p.trim())
        .filter(|p| !p.is_empty())
        .map(unquote)
        .collect()
}

/// The `[header]` text without its brackets, as path segments.
fn header_path(h: &str) -> Vec<String> {
    let inner = h.trim().trim_start_matches('[').trim_end_matches(']');
    split_top(inner, '.').iter().map(|s| unquote(s)).collect()
}

/// Reads one manifest. `Err` names the first line it cannot classify.
///
/// A statement is `key = value` (the value may span lines while a bracket is open). Inside a dependency table the
/// key is the dependency's name (`x`, or `x.workspace`/`x.path`… dotted); the value is a version string or an
/// inline table whose `package`, `features` and `optional` keys are read. Everything else a rule does not read
/// (versions, paths, `default-features`) is accepted without being interpreted.
fn parse_manifest(text: &str) -> Result<Manifest, String> {
    let mut m = Manifest::default();
    let mut section = Section::Ignored;
    let lines: Vec<&str> = text.lines().collect();
    // Dependency entries accumulate by (kind, target, name) so `x.path = …` plus `x.features = …` merge.
    let mut entries: BTreeMap<(Kind, Option<String>, String), DepEntry> = BTreeMap::new();
    let mut i = 0;
    while i < lines.len() {
        let raw = strip_comment(lines[i]).trim().to_string();
        let lineno = i + 1;
        i += 1;
        if raw.is_empty() {
            continue;
        }
        if raw.starts_with('[') {
            let p = header_path(&raw);
            let seg: Vec<&str> = p.iter().map(String::as_str).collect();
            let dep_kind = |s: &str| match s {
                "dependencies" => Some(Kind::Normal),
                "dev-dependencies" => Some(Kind::Dev),
                "build-dependencies" => Some(Kind::Build),
                _ => None,
            };
            section = match seg.as_slice() {
                ["package"] => Section::Package,
                ["lib"] | ["bin"] | ["example"] | ["test"] | ["bench"] => Section::Ignored,
                ["features"] => Section::Features,
                [k] if dep_kind(k).is_some() => Section::Deps(dep_kind(k).unwrap(), None),
                [k, name] if dep_kind(k).is_some() => Section::DepTable(dep_kind(k).unwrap(), None, name.to_string()),
                ["target", cfg, k] if dep_kind(k).is_some() => Section::Deps(dep_kind(k).unwrap(), Some(cfg.to_string())),
                ["target", cfg, k, name] if dep_kind(k).is_some() => Section::DepTable(dep_kind(k).unwrap(), Some(cfg.to_string()), name.to_string()),
                // The root manifest: `[workspace]`, `[workspace.package]`, `[workspace.lints…]` (R4-2) and the profiles
                // carry nothing a rule reads; `[workspace.dependencies]` is read as a dependency table.
                ["workspace", "dependencies"] => Section::Deps(Kind::Normal, Some("workspace".into())),
                ["workspace"] | ["workspace", "package"] | ["workspace", "lints", ..] | ["profile", ..] => Section::Ignored,
                _ => return Err(format!("line {lineno}: cannot classify the table header {raw:?}")),
            };
            continue;
        }
        // A statement: gather continuation lines while a bracket or brace is open.
        let mut stmt = raw;
        while open_depth(&stmt) > 0 && i < lines.len() {
            stmt.push(' ');
            stmt.push_str(strip_comment(lines[i]).trim());
            i += 1;
        }
        if open_depth(&stmt) != 0 {
            return Err(format!("line {lineno}: unbalanced brackets in {stmt:?}"));
        }
        let parts = split_top(&stmt, '=');
        if parts.len() < 2 {
            return Err(format!("line {lineno}: cannot classify {stmt:?} (no `key = value`)"));
        }
        let key = parts[0].trim().to_string();
        let value = parts[1..].join("=");
        let value = value.trim();
        match &section {
            Section::Ignored => {}
            Section::Package => {
                if key == "name" {
                    m.package = Some(unquote(value));
                }
            }
            Section::Features => {
                m.features.insert(unquote(&key), strings_in(value));
            }
            Section::Deps(kind, target) => {
                let kseg = split_top(&key, '.');
                let name = unquote(&kseg[0]);
                let e = entries.entry((*kind, target.clone(), name)).or_default();
                if kseg.len() > 1 {
                    // `x.package = "y"`, `x.features = [...]`, `x.path = "..."`: one key of the entry.
                    apply_key(e, unquote(&kseg[1]).as_str(), value);
                } else if value.starts_with('{') {
                    for kv in split_top(value.trim_start_matches('{').trim_end_matches('}'), ',') {
                        let kv = kv.trim();
                        if kv.is_empty() {
                            continue;
                        }
                        let p = split_top(kv, '=');
                        if p.len() < 2 {
                            return Err(format!("line {lineno}: cannot classify {kv:?} in an inline table"));
                        }
                        apply_key(e, unquote(&p[0]).as_str(), p[1..].join("=").trim());
                    }
                } else if !value.starts_with('"') && !value.starts_with('\'') {
                    return Err(format!("line {lineno}: unrecognised dependency value {value:?}"));
                }
            }
            Section::DepTable(kind, target, name) => {
                let e = entries.entry((*kind, target.clone(), name.clone())).or_default();
                apply_key(e, unquote(&key).as_str(), value);
            }
        }
    }
    for ((kind, target, name), (package, features, inherits)) in entries {
        let pkg = package.unwrap_or_else(|| name.clone());
        m.deps.push(Dep { kind, target, name, pkg, features, inherits });
    }
    Ok(m)
}

/// One dependency entry as the reader accumulates it: `(package, features, workspace = true)`.
type DepEntry = (Option<String>, Vec<String>, bool);

/// Records the keys of a dependency entry the rules read: `package`, `features` and `workspace`.
fn apply_key(e: &mut DepEntry, key: &str, value: &str) {
    match key {
        "package" => e.0 = Some(unquote(value)),
        "features" => e.1.extend(strings_in(value)),
        "workspace" => e.2 = value.trim() == "true",
        _ => {}
    }
}

/// Resolves every `workspace = true` dependency of `deps` through the root manifest's `[workspace.dependencies]`
/// (`root_deps`, [`Dep`]s of the root manifest) to the real package: the root entry's `package = "…"` if it has
/// one, else its key. **Why:** `foo = { package = "cartalith-spatial", path = … }` at the root plus
/// `foo.workspace = true` in a crate is an edge to `cartalith-spatial` that the crate's own text never names, and
/// the rules read `pkg`, not the key (verifier finding, 2026-12-21). **Must never** invent an edge: an entry with
/// no root counterpart (or no root table at all, as today) keeps its key as its package, the previous behaviour.
fn resolve_inherited(deps: &mut [Dep], root_deps: &[Dep]) {
    for d in deps.iter_mut().filter(|d| d.inherits) {
        if let Some(r) = root_deps.iter().find(|r| r.name == d.name) {
            d.pkg = r.pkg.clone();
        }
    }
}

// ---------------------------------------------------------------------------
// The rules, as a function over manifest text (so the mutants can run on copies in memory)
// ---------------------------------------------------------------------------

/// Checks `manifests` (`(directory name, text)` of each crate; the root is [`check_root`]'s). Returns one message
/// per violation, empty when every active rule holds.
fn check(manifests: &[(String, String)]) -> Vec<String> {
    check_in(manifests, None)
}

/// [`check`] with the root manifest's text, so a `workspace = true` dependency is resolved through the root's
/// `[workspace.dependencies]` to its real package ([`resolve_inherited`]). `None`, or a root that does not parse
/// (which [`check_root`] reports), resolves nothing.
fn check_in(manifests: &[(String, String)], root: Option<&str>) -> Vec<String> {
    let root_deps = root.and_then(|t| parse_manifest(t).ok()).map(|m| m.deps).unwrap_or_default();
    let mut v = Vec::new();
    let mut used_allowance = BTreeSet::new();
    for (dir, text) in manifests {
        let mut m = match parse_manifest(text) {
            Ok(m) => m,
            Err(e) => {
                v.push(format!("{dir}: {e}"));
                continue;
            }
        };
        resolve_inherited(&mut m.deps, &root_deps);
        let name = m.package.clone().unwrap_or_default();
        if &name != dir {
            v.push(format!("rule 1: directory {dir} holds package {name:?}"));
        }
        let Some(my) = rank(dir) else {
            v.push(format!("rule 1: {dir} has no rank in RANKS"));
            continue;
        };
        for d in &m.deps {
            let workspace_dep = d.pkg.starts_with("cartalith-");
            if workspace_dep {
                match rank(&d.pkg) {
                    None => v.push(format!("rule 1: {dir} depends on unranked {}", d.pkg)),
                    Some(theirs) => {
                        let down = theirs < my;
                        match d.kind {
                            Kind::Normal | Kind::Build if !down => {
                                v.push(format!("rule 2: {dir} (rank {my}) depends on {} (rank {theirs}), not strictly down", d.pkg))
                            }
                            Kind::Dev if !down => {
                                if let Some(&(c, dep, step)) = ALLOWED_UPWARD_DEV.iter().find(|&&(c, dep, _)| c == dir && dep == d.pkg) {
                                    used_allowance.insert((c, dep));
                                    let _ = step;
                                } else {
                                    v.push(format!("rule 3: {dir} (rank {my}) dev-depends on {} (rank {theirs}), not strictly down", d.pkg))
                                }
                            }
                            _ => {}
                        }
                    }
                }
                if LEAVES.contains(&dir.as_str()) {
                    v.push(format!("rule 4: leaf {dir} depends on {}", d.pkg));
                }
            }
            if d.pkg == "godot" && dir != "cartalith-godot" {
                v.push(format!("rule 5: {dir} depends on godot"));
            }
            if d.pkg == "wgpu" && dir != "cartalith-gpu" {
                v.push(format!("rule 6: {dir} depends on wgpu"));
            }
            if d.features.iter().any(|f| f == STAGE_TRACE) {
                v.push(format!("rule 9: {dir} enables {STAGE_TRACE} on {} in its manifest", d.pkg));
            }
        }
        // Rule 9, the feature side: nothing reachable from `default` turns the feature on.
        let mut seen = BTreeSet::new();
        let mut todo = vec!["default".to_string()];
        while let Some(f) = todo.pop() {
            if !seen.insert(f.clone()) {
                continue;
            }
            if f == STAGE_TRACE {
                v.push(format!("rule 9: {dir}'s default features reach {STAGE_TRACE}"));
                continue;
            }
            for item in m.features.get(&f).into_iter().flatten() {
                if let Some((_, tail)) = item.split_once('/') {
                    if tail == STAGE_TRACE {
                        v.push(format!("rule 9: {dir}'s feature {f} enables {item}, reachable from default"));
                    }
                } else if !item.starts_with("dep:") {
                    todo.push(item.clone());
                }
            }
        }
    }
    // An allowance for an edge that no longer exists must be removed: that is what turns rule 3 fully on at T9.
    let present: BTreeSet<&str> = manifests.iter().map(|(d, _)| d.as_str()).collect();
    for &(c, dep, step) in ALLOWED_UPWARD_DEV {
        if present.contains(c) && !used_allowance.contains(&(c, dep)) {
            v.push(format!("rule 3: the allowance {c} dev-depends on {dep} ({step}) is stale: remove it from ALLOWED_UPWARD_DEV"));
        }
    }
    v
}

/// The root manifest must parse (so an unclassifiable table shows up) and must enable `stage-trace` nowhere.
fn check_root(text: &str) -> Vec<String> {
    match parse_manifest(text) {
        Err(e) => vec![format!("root Cargo.toml: {e}")],
        Ok(m) => m.deps.iter().filter(|d| d.features.iter().any(|f| f == STAGE_TRACE)).map(|d| format!("rule 9: [workspace.dependencies] enables {STAGE_TRACE} on {}", d.pkg)).collect(),
    }
}

/// `text` with `old` replaced by `new`, which must occur exactly once (a mutant that did not apply is a test
/// that proves nothing: `MISTAKES.md`, "Mutation-test").
fn mutated(text: &str, old: &str, new: &str) -> String {
    assert_eq!(text.matches(old).count(), 1, "the mutant's anchor {old:?} must occur exactly once");
    text.replacen(old, new, 1)
}

// ---------------------------------------------------------------------------
// The real tree
// ---------------------------------------------------------------------------

/// `cartalith-native/`, found from this crate's manifest directory (`crates/cartalith-engine`).
fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().and_then(Path::parent).expect("crates/<crate>/ has a workspace root two levels up").to_path_buf()
}

/// Every `crates/*/Cargo.toml` as `(directory name, text)`, sorted by directory.
fn read_manifests() -> Vec<(String, String)> {
    let mut v: Vec<(String, String)> = std::fs::read_dir(workspace_root().join("crates"))
        .expect("crates/")
        .filter_map(|e| e.ok())
        .filter(|e| e.path().join("Cargo.toml").is_file())
        .map(|e| (e.file_name().to_string_lossy().into_owned(), std::fs::read_to_string(e.path().join("Cargo.toml")).expect("read manifest")))
        .collect();
    v.sort();
    v
}

fn read_root() -> String {
    std::fs::read_to_string(workspace_root().join("Cargo.toml")).expect("root Cargo.toml")
}

/// Protects: GT-layer's graph half. The rules marked active in the module doc hold on today's tree, and the two
/// manifests' shapes are read, not skipped: all 20 crates parse and carry their known edges (a parser that read
/// nothing would pass every rule). Prints the pending rules' present state.
#[test]
fn workspace_layering_holds() {
    let ms = read_manifests();
    assert!(ms.len() >= 20, "found only {} crate manifests under crates/: the scan is broken, not the tree clean", ms.len());
    let root = read_root();
    let mut v = check_in(&ms, Some(&root));
    v.extend(check_root(&root));
    assert!(v.is_empty(), "layering violations:\n  {}", v.join("\n  "));

    // The parse is real: a few edges known from the manifests must be seen.
    let parsed: BTreeMap<&str, Manifest> = ms.iter().map(|(d, t)| (d.as_str(), parse_manifest(t).expect("parses"))).collect();
    let has = |c: &str, kind: Kind, pkg: &str| parsed[c].deps.iter().any(|d| d.kind == kind && d.pkg == pkg);
    assert!(has("cartalith-engine", Kind::Normal, "cartalith-terrain"));
    assert!(has("cartalith-gpu", Kind::Dev, "cartalith-engine"), "the T9 cycle edge must be seen, or rule 3 reads nothing");
    assert!(has("cartalith-gpu", Kind::Normal, "wgpu"));
    assert!(has("cartalith-godot", Kind::Normal, "godot"));
    // `[target.'cfg(windows)'.dependencies]` is read: windows-sys is declared there.
    assert!(parsed["cartalith-godot"].deps.iter().any(|d| d.pkg == "windows-sys" && d.target.as_deref() == Some("cfg(windows)")));

    // Pending rule 7: who depends on an export codec today (T3 moves them to cartalith-render).
    let codec_users: BTreeSet<String> =
        parsed.iter().flat_map(|(c, m)| m.deps.iter().filter(|d| CODECS.contains(&d.pkg.as_str())).map(move |d| format!("{c}:{}", d.pkg))).collect();
    println!("PENDING rule 7 (T3): export codecs depended on outside cartalith-render: {codec_users:?}");
    // Pending rule 8 is reported by `path_includes_are_the_known_18`.
}

// ---------------------------------------------------------------------------
// Mutants: each must turn exactly its rule red against the green control
// ---------------------------------------------------------------------------

/// The real manifests with `dir`'s text passed through `f`, checked.
fn check_with(dir: &str, f: impl Fn(&str) -> String) -> Vec<String> {
    let ms: Vec<(String, String)> = read_manifests().into_iter().map(|(d, t)| if d == dir { (d.clone(), f(&t)) } else { (d, t) }).collect();
    check_in(&ms, Some(&read_root()))
}

/// Whether some violation message contains every word of `want`.
fn has_msg(v: &[String], want: &[&str]) -> bool {
    v.iter().any(|m| want.iter().all(|w| m.contains(w)))
}

/// Protects: the control is green (every mutant below is graded against it; `MISTAKES.md`).
#[test]
fn control_is_green() {
    assert!(check_in(&read_manifests(), Some(&read_root())).is_empty());
}

/// Protects: rule 2 and its three declaration forms. An upward normal edge, written as an inline table, as a
/// `[target.<cfg>.dependencies]` entry, as a dotted `[dependencies.x]` table, and through a `package = "…"`
/// rename, is each caught.
#[test]
fn an_upward_normal_edge_fails_in_every_form() {
    let inline = check_with("cartalith-terrain", |t| mutated(t, "[dependencies]", "[dependencies]\ncartalith-climate = { path = \"../cartalith-climate\" }"));
    assert!(has_msg(&inline, &["rule 2", "cartalith-terrain", "cartalith-climate"]), "{inline:?}");
    let target = check_with("cartalith-hydrology", |t| format!("{t}\n[target.'cfg(windows)'.dependencies]\ncartalith-civ = {{ path = \"../cartalith-civ\" }}\n"));
    assert!(has_msg(&target, &["rule 2", "cartalith-hydrology", "cartalith-civ"]), "{target:?}");
    let dotted = check_with("cartalith-terrain", |t| format!("{t}\n[dependencies.cartalith-engine]\npath = \"../cartalith-engine\"\n"));
    assert!(has_msg(&dotted, &["rule 2", "cartalith-terrain", "cartalith-engine"]), "{dotted:?}");
    let dotted_key = check_with("cartalith-terrain", |t| mutated(t, "[dependencies]", "[dependencies]\ncartalith-engine.path = \"../cartalith-engine\""));
    assert!(has_msg(&dotted_key, &["rule 2", "cartalith-terrain", "cartalith-engine"]), "{dotted_key:?}");
    // Same rank is not "strictly down": terrain and io are both rank 2.
    let same_rank = check_with("cartalith-terrain", |t| mutated(t, "[dependencies]", "[dependencies]\ncartalith-io = { path = \"../cartalith-io\" }"));
    assert!(has_msg(&same_rank, &["rule 2", "cartalith-terrain", "cartalith-io"]), "{same_rank:?}");
    let renamed = check_with("cartalith-terrain", |t| mutated(t, "[dependencies]", "[dependencies]\nfoo = { package = \"cartalith-engine\", path = \"../cartalith-engine\" }"));
    assert!(has_msg(&renamed, &["rule 2", "cartalith-terrain", "cartalith-engine"]), "a package rename must not hide an edge: {renamed:?}");
    let multiline = check_with("cartalith-terrain", |t| mutated(t, "[dependencies]", "[dependencies]\ncartalith-civ = {\n    path = \"../cartalith-civ\",\n}"));
    assert!(has_msg(&multiline, &["rule 2", "cartalith-civ"]), "{multiline:?}");
}

/// Protects: rule 2 through a **workspace rename** (verifier finding, 2026-12-21). The root declares
/// `foo = { package = "cartalith-engine", … }` in `[workspace.dependencies]` and `cartalith-terrain` inherits it
/// with `foo.workspace = true`, in each of the three spellings (dotted key, inline table, `[dependencies.foo]`
/// table) and as a dev-dependency (rule 3): each is an upward edge the crate's own text never names. Controls
/// (graded against green): the same inheritance with no root table, or a root entry that resolves to a package
/// below terrain, stays green, so the resolution invents no edge. The real root has no
/// `[workspace.dependencies]` today, so the root text is the real one with the table appended.
#[test]
fn an_inherited_workspace_rename_is_resolved_to_its_package() {
    let root = format!("{}\n[workspace.dependencies]\nfoo = {{ package = \"cartalith-engine\", path = \"crates/cartalith-engine\" }}\nlow = {{ package = \"cartalith-rng\", path = \"crates/cartalith-rng\" }}\n", read_root());
    let run = |root: Option<&str>, f: &dyn Fn(&str) -> String| {
        let ms: Vec<(String, String)> = read_manifests().into_iter().map(|(d, t)| if d == "cartalith-terrain" { (d.clone(), f(&t)) } else { (d, t) }).collect();
        check_in(&ms, root)
    };
    let dotted = |t: &str| mutated(t, "[dependencies]", "[dependencies]\nfoo.workspace = true");
    let inline = |t: &str| mutated(t, "[dependencies]", "[dependencies]\nfoo = { workspace = true, features = [\"x\"] }");
    let table = |t: &str| format!("{t}\n[dependencies.foo]\nworkspace = true\n");
    for (what, f) in [("dotted key", &dotted as &dyn Fn(&str) -> String), ("inline table", &inline), ("dependency table", &table)] {
        let v = run(Some(&root), f);
        assert!(has_msg(&v, &["rule 2", "cartalith-terrain", "cartalith-engine"]), "{what}: an inherited rename must not hide an edge: {v:?}");
    }
    let dev = run(Some(&root), &|t| mutated(t, "[dev-dependencies]", "[dev-dependencies]\nfoo.workspace = true"));
    assert!(has_msg(&dev, &["rule 3", "cartalith-terrain", "cartalith-engine"]), "{dev:?}");
    // Controls: no root table (today's tree), and a root entry that resolves downward, are green.
    assert!(run(None, &dotted).is_empty(), "with no root to resolve through the key is the package, as before");
    assert!(run(Some(&read_root()), &dotted).is_empty(), "a root without [workspace.dependencies] resolves nothing");
    // cartalith-rng is rank 0-ish, below terrain: an inherited rename to it is a legal edge.
    let down = run(Some(&root), &|t| mutated(t, "[dependencies]", "[dependencies]\nlow.workspace = true"));
    assert!(down.is_empty(), "a rename to a lower rank must stay green: {down:?}");
}

/// Protects: rule 3. A new upward dev-dependency fails (not covered by the two T9 allowances), the same edge as
/// the allowed one from another crate fails, and removing an allowed edge turns the stale-allowance check red.
#[test]
fn an_upward_dev_edge_fails_and_a_stale_allowance_fails() {
    let up = check_with("cartalith-terrain", |t| mutated(t, "[dev-dependencies]", "[dev-dependencies]\ncartalith-engine = { path = \"../cartalith-engine\" }"));
    assert!(has_msg(&up, &["rule 3", "cartalith-terrain", "cartalith-engine"]), "{up:?}");
    let other = check_with("cartalith-hydrology", |t| format!("{t}\n[dev-dependencies]\ncartalith-civ = {{ path = \"../cartalith-civ\" }}\n"));
    assert!(has_msg(&other, &["rule 3", "cartalith-hydrology"]), "an allowance for gpu must not cover hydrology: {other:?}");
    // Remove gpu's dev edge on civ (a line of its `[dev-dependencies]`, written as the T9 step would): the allowance goes stale.
    let gpu = read_manifests().into_iter().find(|(d, _)| d == "cartalith-gpu").expect("gpu").1;
    let civ_line = gpu.lines().find(|l| l.trim_start().starts_with("cartalith-civ")).expect("gpu names civ in its dev-dependencies").to_string();
    let stale = check_with("cartalith-gpu", |t| mutated(t, &civ_line, ""));
    assert!(has_msg(&stale, &["rule 3", "stale", "cartalith-civ"]), "{stale:?}");
}

/// Protects: rule 4 (a leaf gaining any workspace dependency, here the same-rank `cartalith-rng`, so rule 2 also
/// fails; the leaf message is the one that must be there), rules 5 and 6 (`godot` and `wgpu` named outside their
/// crate) and rule 1 (a crate with no rank, a directory not named for its package).
#[test]
fn leaves_godot_wgpu_and_unranked_crates_are_held() {
    let leaf = check_with("cartalith-jsmath", |t| mutated(t, "[dependencies]", "[dependencies]\ncartalith-rng = { path = \"../cartalith-rng\" }"));
    assert!(has_msg(&leaf, &["rule 4", "cartalith-jsmath"]), "{leaf:?}");
    let godot = check_with("cartalith-engine", |t| mutated(t, "[dependencies]", "[dependencies]\ngodot = \"0.5\""));
    assert!(has_msg(&godot, &["rule 5", "cartalith-engine"]), "{godot:?}");
    let wgpu = check_with("cartalith-civ", |t| mutated(t, "[dependencies]", "[dependencies]\nwgpu = \"30\""));
    assert!(has_msg(&wgpu, &["rule 6", "cartalith-civ"]), "{wgpu:?}");
    let mut ms = read_manifests();
    ms.push(("cartalith-mystery".into(), "[package]\nname = \"cartalith-mystery\"\n".into()));
    assert!(has_msg(&check(&ms), &["rule 1", "cartalith-mystery"]));
    let mut ms = read_manifests();
    ms.push(("cartalith-render".into(), "[package]\nname = \"cartalith-render\"\n[dependencies]\ncartalith-godot = { path = \"../cartalith-godot\" }\n".into()));
    assert!(has_msg(&check(&ms), &["rule 2", "cartalith-render", "cartalith-godot"]), "a ranked crate that does not exist yet is held to rule 2 from its first manifest");
}

/// Protects: rule 9, so the check is real before lane A's feature exists. `stage-trace` named in `default`,
/// reached through another default feature, enabled by a `dep/stage-trace` feature item, and turned on by a
/// dependency entry's `features` (a manifest enabling it by default) is each caught; defining it off by default
/// is not.
#[test]
fn stage_trace_on_by_default_fails_and_off_by_default_passes() {
    let direct = check_with("cartalith-terrain", |t| format!("{t}\n[features]\ndefault = [\"stage-trace\"]\nstage-trace = []\n"));
    assert!(has_msg(&direct, &["rule 9", "cartalith-terrain"]), "{direct:?}");
    let indirect = check_with("cartalith-terrain", |t| format!("{t}\n[features]\ndefault = [\"tracing\"]\ntracing = [\n    \"stage-trace\",\n]\nstage-trace = []\n"));
    assert!(has_msg(&indirect, &["rule 9", "cartalith-terrain"]), "{indirect:?}");
    let through_dep = check_with("cartalith-engine", |t| format!("{t}\n[features]\ndefault = [\"t\"]\nt = [\"cartalith-terrain/stage-trace\"]\n"));
    assert!(has_msg(&through_dep, &["rule 9", "cartalith-engine"]), "{through_dep:?}");
    let entry = check_with("cartalith-engine", |t| mutated(t, "cartalith-terrain = { path = \"../cartalith-terrain\" }", "cartalith-terrain = { path = \"../cartalith-terrain\", features = [\"stage-trace\"] }"));
    assert!(has_msg(&entry, &["rule 9", "cartalith-engine", "cartalith-terrain"]), "{entry:?}");
    let off = check_with("cartalith-terrain", |t| format!("{t}\n[features]\ndefault = []\nstage-trace = []\n"));
    assert!(off.is_empty(), "an off-by-default stage-trace is the required shape: {off:?}");
    assert!(!check_root("[workspace]\nmembers = [\"crates/*\"]\n[workspace.dependencies]\nx = { path = \"y\", features = [\"stage-trace\"] }\n").is_empty());
}

/// Protects: the reader's strictness. A line it cannot classify, an unknown table and an unbalanced bracket are
/// errors, never skipped; the shapes the manifests use parse (comments, multi-line arrays, quoted keys, `cfg`
/// tables with inner double quotes).
#[test]
fn the_reader_refuses_what_it_cannot_classify() {
    assert!(parse_manifest("[package]\nname = \"a\"\nthis is not toml\n").is_err());
    assert!(parse_manifest("[mystery]\nx = 1\n").is_err());
    assert!(parse_manifest("[dependencies]\nx = [\n").is_err());
    assert!(parse_manifest("[dependencies]\nx = 3\n").is_err(), "a bare number is no dependency value");
    let ok = "[package]\nname = \"a\" # c\n[features]\ndefault = [\n  \"x\", # why\n]\n[target.'cfg(target_os = \"android\")'.dependencies]\n\"b-c\" = { version = \"1\", features = [\"f\"], optional = true }\n[dependencies]\nd.workspace = true\n";
    let m = parse_manifest(ok).expect("parses");
    assert_eq!(m.package.as_deref(), Some("a"));
    assert_eq!(m.features["default"], vec!["x".to_string()]);
    let b = m.deps.iter().find(|d| d.name == "b-c").expect("b-c");
    assert_eq!((b.target.as_deref(), b.features.clone()), (Some("cfg(target_os = \"android\")"), vec!["f".to_string()]));
    assert!(m.deps.iter().any(|d| d.name == "d"));
}

// ---------------------------------------------------------------------------
// Rule 8 (pending): the `#[path]` includes test targets make of another file's source
// ---------------------------------------------------------------------------

/// The 18 `#[path = ".../src/..."]` includes the test targets make today, as `(including file, included file)`
/// relative to `crates/` (`REFACTOR_PLAN.md` §4.4; `grep -rn '#\[path *= *"[^"]*src/' crates/*/tests`). **This list
/// may only shrink**: T1 removes the five `params.rs` ones, T3-a and T5 the rest as the modules move (26 until 2026-12-28,
/// when `ki_frames`, `mrb_belts`, `volcano_appearance` and the two
/// `mountain_relief` files became modules). Each entry
/// must still exist, so the test is red when a step removes an include without removing its line here, and
/// red when an include is added.
///
/// The three forms the includes take are `../src/` and `../../src/` (the including crate's own source) and
/// `../../cartalith-godot/src/` / `../../../cartalith-godot/src/` (cross-crate, from `cartalith-civ`). The one
/// own-crate include that stays is `cartalith-gpu`'s `timing_harness` (its `src/` file, not another crate's).
const KNOWN_PATH_INCLUDES: &[(&str, &str)] = &[
    ("cartalith-civ/tests/civ_it/main.rs", "cartalith-godot/src/params.rs"),
    ("cartalith-godot/tests/coast_detail.rs", "cartalith-godot/src/params.rs"),
    ("cartalith-godot/tests/params_it/main.rs", "cartalith-godot/src/params.rs"),
    ("cartalith-godot/tests/params_it/main.rs", "cartalith-godot/src/param_catalogue.rs"),
    ("cartalith-godot/tests/params_it/main.rs", "cartalith-godot/src/knowledge_service.rs"),
    ("cartalith-godot/tests/params_it/main.rs", "cartalith-godot/src/world_summary.rs"),
    ("cartalith-godot/tests/params_it/main.rs", "cartalith-godot/src/substrate.rs"),
    ("cartalith-godot/tests/params_it/main.rs", "cartalith-godot/src/geology_save.rs"),
    ("cartalith-godot/tests/params_it/main.rs", "cartalith-godot/src/river_straight.rs"),
    ("cartalith-godot/tests/params_it/main.rs", "cartalith-godot/src/river_realism.rs"),
    ("cartalith-godot/tests/params_mapping.rs", "cartalith-godot/src/params.rs"),
    ("cartalith-godot/tests/render_it/main.rs", "cartalith-godot/src/render.rs"),
    ("cartalith-godot/tests/render_it/main.rs", "cartalith-godot/src/pack.rs"),
    ("cartalith-godot/tests/render_it/main.rs", "cartalith-godot/src/export_stream.rs"),
    ("cartalith-godot/tests/render_it/main.rs", "cartalith-godot/src/export_options.rs"),
    ("cartalith-godot/tests/render_it/main.rs", "cartalith-godot/src/params.rs"),
    ("cartalith-godot/tests/render_it/main.rs", "cartalith-godot/src/paint_bridge.rs"),
    ("cartalith-gpu/tests/multi_gpu.rs", "cartalith-gpu/src/timing_harness.rs"),
];

/// The gate-harness test files of `REFACTOR_PLAN.md` R2-0 (G0-a, G0-d), which land in another lane after this
/// one and may `#[path]`-include `cartalith-godot`'s own `src/` files (the switch dump includes `params.rs`). G0-b's
/// GT-world harness is not here: `cartalith-godot` is cdylib-only, so it landed as the `#[cfg(test)]` module
/// `src/world_digest.rs` and includes nothing (its lines are pinned in [`GODOT_FREE_CEILING`] instead).
/// Their includes are allowed, reported, and counted separately; T1 and the T5 steps rewrite them with the others,
/// and this list is deleted with them. **Why an allowance and not a pin:** this test cannot know which source
/// files three yet-unwritten tests will include, and a red test at the merge of those lanes would be a defect of
/// the order the lanes land in, not of the tree.
///
/// `cartalith-civ/tests/no_platform_maths.rs` joined on 2026-12-24: the guard of "one seed, one world on every device" (Ruling LE) makes its world
/// at the app's own settings (`params.rs`), as the switch dump does, and must be a program of its own. T1 moves `params.rs` and removes the include.
const GATE_HARNESS_TESTS: &[&str] = &[
    "cartalith-godot/tests/switch_dump.rs",
    "cartalith-godot/tests/resave_gate.rs",
    "cartalith-civ/tests/no_platform_maths.rs",
];

/// `path` with `.` and `..` resolved lexically (the files exist, but a canonical path would add `\\?\` on Windows).
fn normalise(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// Every `.rs` file under `dir`, recursively.
fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.filter_map(|e| e.ok()) {
        let p = e.path();
        if p.is_dir() {
            rs_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// The values of the `#[path = "…"]` attributes in `text` that contain `src/`, found **anywhere on a line**, so
/// `#[cfg(test)] #[path = "../src/lib.rs"] mod x;` and two attributes on one line are seen (verifier finding,
/// 2026-12-21: the first version read only lines that began with `#[path`, so a same-line include made a 27th
/// without turning rule 8 red). A line that begins with `//` (a doc or plain comment that names the attribute) and
/// a trailing `//` comment are skipped. **Not read:** an attribute split across lines, and `cfg_attr(…, path = …)`;
/// neither is used in the tree, and the pin would show one only if it added an include on a read line.
fn path_attrs_in(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.lines() {
        let code = line.split("//").next().unwrap_or("");
        for seg in code.split("#[").skip(1) {
            let Some(rest) = seg.trim_start().strip_prefix("path") else { continue };
            let Some(rest) = rest.trim_start().strip_prefix('=') else { continue };
            let Some(rest) = rest.trim_start().strip_prefix('"') else { continue };
            let Some(len) = rest.find('"') else { continue };
            if rest[..len].contains("src/") {
                out.push(rest[..len].to_string());
            }
        }
    }
    out
}

/// Every `#[path = "…"]` attribute (see [`path_attrs_in`]) in every
/// test target under `crates/*/tests`, whose value contains `src/`, resolved against the including file's
/// directory and expressed relative to `crates/` with `/` separators: `(including file, included file)`.
fn scan_path_includes() -> Vec<(String, String)> {
    let crates = workspace_root().join("crates");
    let mut files = Vec::new();
    for e in std::fs::read_dir(&crates).expect("crates/").filter_map(|e| e.ok()) {
        rs_files(&e.path().join("tests"), &mut files);
    }
    let mut found = Vec::new();
    for f in files {
        found.extend(includes_in(&f, &std::fs::read_to_string(&f).expect("read test source"), &crates));
    }
    found.sort();
    found
}

/// The `(including file, included file)` pairs of one test file's `text` (`file` is its path, under `crates`),
/// both relative to `crates/` with `/` separators. A function over text so a test can feed it a mutant file.
fn includes_in(file: &Path, text: &str, crates: &Path) -> Vec<(String, String)> {
    let rel = |p: &Path| p.strip_prefix(crates).expect("under crates/").to_string_lossy().replace('\\', "/");
    path_attrs_in(text)
        .into_iter()
        .map(|target| (rel(file), rel(&normalise(&file.parent().expect("a file has a parent").join(target)))))
        .collect()
}

/// Two lists of `(including file, included file)` pairs, as [`include_diff`] returns them.
type IncludeDiff = (Vec<(String, String)>, Vec<(String, String)>);

/// `(added, stale)`: includes found that are not known, and known ones no longer found. A function over sets so a
/// test can feed it a mutant (an extra include; a removed one) without touching a source file.
fn include_diff(seen: &BTreeSet<(String, String)>, known: &BTreeSet<(String, String)>) -> IncludeDiff {
    (seen.difference(known).cloned().collect(), known.difference(seen).cloned().collect())
}

/// Protects: rule 8's reader (verifier finding, 2026-12-21). An include on the same line as another attribute,
/// two on one line, and one with spacing variants are each found; a comment that names the attribute, a trailing
/// comment and a value without `src/` are not. A same-line include added to a real-shaped test file is a 19th the
/// pin rejects, through [`includes_in`]'s own path (not just the set arithmetic).
#[test]
fn a_same_line_path_include_is_seen_and_a_comment_is_not() {
    assert_eq!(path_attrs_in("#[cfg(test)] #[path = \"../src/lib.rs\"] mod x;"), vec!["../src/lib.rs"]);
    assert_eq!(path_attrs_in("#[path=\"../src/a.rs\"] mod a; #[ path = \"../../src/b.rs\" ] mod b;"), vec!["../src/a.rs", "../../src/b.rs"]);
    assert_eq!(path_attrs_in("    #[path = \"../../../cartalith-godot/src/params.rs\"]\nmod params;"), vec!["../../../cartalith-godot/src/params.rs"]);
    assert!(path_attrs_in("//! names #[path = \"../src/lib.rs\"] in prose\nlet x = 1; // #[path = \"../src/lib.rs\"]\n#[path = \"helpers/mod.rs\"] mod h;").is_empty());
    // End to end: the 18 plus one same-line include is a 19th.
    let crates = workspace_root().join("crates");
    let file = crates.join("cartalith-godot/tests/params_mapping.rs");
    let known: BTreeSet<(String, String)> = KNOWN_PATH_INCLUDES.iter().map(|&(a, b)| (a.to_string(), b.to_string())).collect();
    let mut seen = known.clone();
    seen.extend(includes_in(&file, "#[cfg(test)] #[path = \"../src/lib.rs\"] mod x;\n", &crates));
    let (added, stale) = include_diff(&seen, &known);
    assert_eq!((added, stale.len()), (vec![("cartalith-godot/tests/params_mapping.rs".to_string(), "cartalith-godot/src/lib.rs".to_string())], 0));
}

/// Protects: rule 8's pending state. The test targets include exactly the 18 known source files in all three
/// forms (and cross-crate), none new and none stale; every included file exists; the count is printed as the
/// number the steps lower. Includes from the R2-0 gate-harness tests ([`GATE_HARNESS_TESTS`]) are allowed and listed.
#[test]
fn path_includes_are_the_known_18() {
    let found = scan_path_includes();
    let (harness, rest): (Vec<_>, Vec<_>) = found.into_iter().partition(|(f, _)| GATE_HARNESS_TESTS.contains(&f.as_str()));
    let known: BTreeSet<(String, String)> = KNOWN_PATH_INCLUDES.iter().map(|&(a, b)| (a.to_string(), b.to_string())).collect();
    let seen: BTreeSet<(String, String)> = rest.iter().cloned().collect();
    assert_eq!(known.len(), 18, "KNOWN_PATH_INCLUDES must list the 18 of REFACTOR_PLAN.md §4.4 until a step removes some");
    let (added, stale) = include_diff(&seen, &known);
    assert!(added.is_empty(), "new `#[path]` includes of another target's source (rule 8; none may be added): {added:?}");
    assert!(stale.is_empty(), "includes listed in KNOWN_PATH_INCLUDES that no longer exist: delete these lines (the list only shrinks): {stale:?}");
    for (_, target) in seen.iter().cloned().chain(harness.iter().cloned()) {
        assert!(workspace_root().join("crates").join(&target).is_file(), "an include names {target}, which is not a file");
    }
    let cross = seen.iter().filter(|(f, t)| f.split('/').next() != t.split('/').next()).count();
    println!("PENDING rule 8 (T2): {} `#[path]` includes in {} test files ({cross} cross-crate); gate-harness includes allowed: {}", seen.len(), seen.iter().map(|(f, _)| f).collect::<BTreeSet<_>>().len(), harness.len());
}

// ---------------------------------------------------------------------------
// The ratchet: Godot-free lines inside cartalith-godot/src may only fall
// ---------------------------------------------------------------------------

/// Whether a non-comment line is a Godot hit by `REFACTOR_PLAN.md` §4.1's own definition: `#[godot_api`,
/// `impl WorldGen`, `use godot`, `godot::`, `Gd<`, `GString`, `VarDictionary`, `Variant`, `Packed…Array`,
/// `godot_print`.
fn godot_hit(line: &str) -> bool {
    let t = line.trim_start();
    if t.starts_with("//") {
        return false;
    }
    ["#[godot_api", "impl WorldGen", "use godot", "godot::", "Gd<", "GString", "VarDictionary", "Variant", "godot_print"].iter().any(|k| line.contains(k))
        || line.find("Packed").is_some_and(|i| line[i..].contains("Array"))
}

/// The number of lines of `src` that sit in a top-level item with no Godot hit. A source file is cut into items at
/// every column-0 line that starts with a letter (an item's first line), taking the comment and attribute lines
/// just above it into that item; the closing `}` at column 0 stays with the item it closes. An item counts, in
/// full, when none of its lines is a Godot hit. A file with no column-0 item (an empty `mod tests;` file) is one item.
///
/// **Why per item and not per file:** §4.1 classifies whole files, but its mixed rows (`bank_site`, `urban_bridge`)
/// and `lib.rs` hold Godot-free code the refactor extracts, and a per-file count would call a 31 000-line `lib.rs`
/// "Godot". **Limit, stated:** a Godot-free item that mentions `Variant` in a string is counted as Godot (the
/// same hand-checked exception §4.1 makes for `fh_r2_baseline`), so the count is a lower bound; it only needs to
/// be stable, and it is.
fn godot_free_lines(src: &str) -> usize {
    let lines: Vec<&str> = src.lines().collect();
    let mut items: Vec<(usize, usize)> = Vec::new(); // (first line, one past last line)
    let mut start = 0usize;
    let mut seen_item = false;
    for (i, l) in lines.iter().enumerate() {
        let starts_item = l.chars().next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_');
        if !starts_item {
            continue;
        }
        if seen_item {
            // The comment and attribute lines directly above belong to this new item.
            let mut head = i;
            while head > start && {
                let p = lines[head - 1];
                p.starts_with("//") || p.starts_with("#[") || p.starts_with("#!")
            } {
                head -= 1;
            }
            items.push((start, head));
            start = head;
        }
        seen_item = true;
    }
    items.push((start, lines.len()));
    items.iter().filter(|&&(a, b)| !lines[a..b].iter().any(|l| godot_hit(l))).map(|&(a, b)| b - a).sum()
}

/// Per source file under `cartalith-godot/src`, its Godot-free line count (zero counts omitted), by path relative
/// to `src/` with `/` separators.
fn measure_godot_free() -> BTreeMap<String, usize> {
    let src = workspace_root().join("crates/cartalith-godot/src");
    let mut files = Vec::new();
    rs_files(&src, &mut files);
    assert!(files.len() >= 120, "found only {} files under cartalith-godot/src (REFACTOR_PLAN.md §4.1 counts 126 at R0): the scan is broken", files.len());
    files
        .iter()
        .filter_map(|f| {
            let n = godot_free_lines(&std::fs::read_to_string(f).expect("read source"));
            (n > 0).then(|| (f.strip_prefix(&src).expect("under src").to_string_lossy().replace('\\', "/"), n))
        })
        .collect()
}

/// The pinned ceilings: Godot-free lines per file of `cartalith-godot/src`, measured by [`godot_free_lines`] at
/// the tree this test landed on; the seven that had fallen since were lowered to the count of 2026-12-27. **Measurements, not targets**: they only come down, as steps T1 to T5 move the
/// code out (`REFACTOR_PLAN.md` §4.1's non-"godot" rows). A file not listed has a ceiling of zero, so a new
/// Godot-free file fails until its lines are justified here by an owner-approved step. Regenerate with
/// `LAYERING_PRINT=1 cargo test -p cartalith-engine --test layering godot_free_lines_never_rise -- --nocapture`.
const GODOT_FREE_CEILING: &[(&str, usize)] = &[
    ("adjust.rs", 1127),
    ("annotation_bridge.rs", 93),
    ("annotation_undo.rs", 636),
    ("asset_bridge.rs", 3267),
    ("asset_bridge_ap89_tests.rs", 380),
    ("asset_bridge_move_tests.rs", 183),
    ("asset_bridge_pins_tests.rs", 174),
    ("asset_store.rs", 515),
    ("asset_store_tests.rs", 327),
    // 664 + 243: R1.5 AK-1, the land digest (`field_digest`) and its tests: the atlas key follows the heights.
    ("bake_bridge.rs", 907),
    // 1900 + 1: FX-10d, the import of the maths helpers.
    ("bank_site.rs", 1901),
    // +7: R1.5 SW-1, a test asks for a seat on its own land and takes another seed, with the reasons.
    ("border_harness.rs", 599),
    ("bugsweep_seed707.rs", 212),
    ("campaign_bridge.rs", 12),
    ("chronos_bridge.rs", 123),
    ("city_state_bridge.rs", 418),
    ("city_state_bridge/tests.rs", 222),
    ("civ_military_bridge.rs", 706),
    ("civ_religion_bridge.rs", 279),
    ("civ_roster_bridge.rs", 1488),
    ("civ_tools_bridge.rs", 997),
    ("civ_trade_bridge.rs", 74),
    ("colour_import.rs", 646),
    ("colour_import_tests.rs", 704),
    ("colour_paint_bridge.rs", 59),
    // 269 + 1: R1.5 FX-08a (as `regen_keep.rs`).
    // + 1: R1.5 C-8 (as `lib.rs`).
    // + 27: R1.5 test holes (2026-12-27), a province's seat through `regen_keep::seat_now`, and its test.
    ("conflict_bridge.rs", 298),
    ("context_pick_bridge.rs", 1811),
    // Test-only: C-12's wiring through `compute_civilisation`, private to `lib.rs` (Ruling LC item 62).
    ("crater_keep_out_tests.rs", 114),
    ("device_stage_bench.rs", 351),
    ("ef9_bridge.rs", 236),
    // 410 + 13: R2-0 G0-b (REFACTOR_PLAN.md, Ruling LC item 12): the GT-world test harness's `#[cfg(test)]` shim `erode_with_recompute_for_tests`.
    ("erode_bridge.rs", 423),
    // 332 + 74: P-2 (2026-12-28), test-only: the live export's water and volcanoes, and the second (young-volcano) world.
    // 406 + 6: P-2 after its independent check (2026-12-28), test-only: the gate draws as the app exports.
    // 412 + 24: P-2, the recheck's gaps (2026-12-28), test-only: delta fans and the planet world.
    ("export_digest.rs", 436),
    ("export_options.rs", 457),
    // 2571 + 24: OG-11a's L-05 test, and `AtlasFields::build` taking its inputs one by one so that a test can call it.
    // + 2: R1.5 C-8 (as `lib.rs`).
    // + 5: the look census prints every row before it stops (Ruling LC item 47).
    // + 1: the re-baseline note of `across_date_line` (R1.5 look, second round).
    // 2603 + 4: R1.5, the softer relief (Ruling LC item 65), test-only: the note at a re-recorded row of the census.
    // 2607 + 4: R1.5, the softer relief mended, test-only: the note at the same row, whose look has steep snow's setting now.
    // +2: R1.5, the volcano and sea switch-on (2026-12-27): the note of the look census.
    ("export_raster.rs", 2613),
    // + 16: OG-11b (REFACTOR_PLAN.md): test-only, a volcano over the date line in the export session.
    // 2128 + 1: R1.5, the lava of each style (the owner, 2026-12-27: "The lava colouring should go with the style"): its tests.
    ("export_session.rs", 2129),
    ("export_stream.rs", 931),
    // +4 and +6: the re-record notes of the dome cap (Ruling LC item 35), comments only. +4 and +6 again: those of the seam
    // fixes and the maths calls (RX-07, RX-08, FX-10b/c; Ruling LC items 32 and 37).
    // +5 and +10: the re-record notes of R1.5 SW-1, comments only.
    // + 1: R1.5 C-8 (as `lib.rs`).
    // +3: R1.5 LC-32 and OG-11 switched on, the note of the planet rows.
    // +3: R1.5 SW-2, the note of the re-record.
    // +3: R1.5 C-7's switch-on, the note of its new pins (a test-only file).
    // +3: R1.5, the volcano and sea switch-on (2026-12-27): the note of its new pins.
    // +2: R1.5, the crater mend (2026-12-28): the same.
    ("fh_r2_baseline.rs", 1407),
    // +8: R1.5 LC-32 and OG-11 switched on, the notes of the planet rows.
    // + 2: FX-10d, the note on its re-recorded hashes.
    // +8: R1.5 SW-2, the notes of the re-record.
    // +7: the same.
    // +7: R1.5, the volcano and sea switch-on (2026-12-27): the notes of its new pins.
    // +4: R1.5, the crater mend (2026-12-28): the same.
    ("g1_baseline.rs", 1347),
    // 73 + 27: P-2, test-only: the young-volcano world.
    // 100 + 84: P-2 after its independent check (2026-12-28), test-only: the live set-up the gates share.
    // 184 + 102: P-2, the recheck's gaps (2026-12-28), test-only: the delta run and fans, the grid raster, the acid lake and the planet.
    ("gate_world.rs", 286),
    ("gen_watch.rs", 216),
    ("geojson_apply.rs", 893),
    ("geojson_bridge.rs", 78),
    // +11: R1.5 SW-1, a world records how its volcanoes were stamped (`WorldState::volcanoes_aged`, saved with the table).
    ("geology_save.rs", 467),
    ("icon_bridge.rs", 1938),
    ("icon_bridge/brush.rs", 5),
    ("icon_bridge/generate.rs", 151),
    ("icon_bridge/pick.rs", 2),
    // +3: R1.5 C-13: the height view over a settled sea floor, handed on to it and to the flow view.
    // 536 + 3: R1.5, the softer relief's `zoom_detail_hold` handed on, so the info tile shades the bumps the map draws.
    ("info_tile.rs", 542),
    // +1: as `info_tile.rs`.
    // 91 + 1: R1.5, the same.
    // 93 + 11: P-2, test-only: the second world.
    ("info_tile_digest.rs", 104),
    // 2439 + 8: R1.5 FX-08a (as `regen_keep.rs`).
    ("infra_tools_bridge.rs", 2447),
    ("journey_bridge.rs", 1290),
    ("junction_census.rs", 96),
    // 148 + 35: Test-only: a recovery run beside a living crater (C-12).
    ("junction_timeline_tests.rs", 183),
    // + 20: R1.5 test holes (2026-12-27), the same.
    ("knowledge_bridge.rs", 991),
    ("knowledge_service.rs", 404),
    // 2771 + 11: R1.5 FX-08a (as `regen_keep.rs`).
    // +14: R1.5 OG-11d (as `label_bridge/lake.rs`).
    // +23: R1.5 OG-11d (as `label_bridge/lake.rs`).
    // +10: R1.5 date-line names (REFACTOR_PLAN.md), the sides of a river over the line (as `label_bridge/lake.rs`).
    ("label_bridge.rs", 2829),
    ("label_bridge/auto.rs", 2),
    ("label_bridge/generate.rs", 154),
    // R1.5 OG-11d (REFACTOR_PLAN.md): the edits of generated lake labels follow their lake; they act on `LabelBridge`, which is here.
    // 725 + 27: R1.5 small-a, the test of the Reset of a lake label that deletes the older edit of the same spot.
    // 752 + 400: R1.5 date-line names, ranges, rivers and landmass labels settled by the lake mechanism, which is here,
    // and their tests (two thirds of the lines).
    ("label_bridge/lake.rs", 1152),
    ("label_bridge/line.rs", 13),
    ("label_bridge/manager.rs", 15),
    ("label_bridge/pick.rs", 2),
    ("label_bridge/style.rs", 725),
    ("label_bridge/style_api.rs", 119),
    ("landmark_bridge.rs", 374),
    ("landmark_bridge/rejects.rs", 77),
    // 311 + 2: R1.5 FX-08a (as `regen_keep.rs`).
    // + 1: R1.5 C-8 (as `lib.rs`).
    // +2: R1.5 OG-11d (as `label_bridge/lake.rs`).
    ("legacy_import.rs", 316),
    // 8706 + 4: R2-0 G0-b (REFACTOR_PLAN.md, Ruling LC item 12): the GT-world test harness's `#[cfg(test)] mod world_digest;` and its comment.
    // 8710 + 91: R1.5 FX-08a (as `regen_keep.rs`).
    // + 3: `mod seam_wiring_tests` and its note (RX-07, RX-08), test-only.
    // + 10: R1.5 SW-1, `port_candidates_move_onto_the_shore` gets a world of its own, test-only.
    // + 17: R1.5 C-8 (REFACTOR_PLAN.md): the rock a civilisation was placed on, on `CivData` and `KeptCiv`, and the one reader of it.
    // 8793 + 2: R1.5 one seed (as `regen_keep.rs`), where a named town has stood, and which journeys wait, through Auto-populate.
    // +54: R1.5 C-12 and C-13: the towns' rule at craters (`barred_sites`, `hamlet_ground` and their calls, 33), the volcano table the screen draws with as a
    // function a test can call (`WorldSource`, 14), its two test modules (4), and the currents and tides over a settled sea floor (`WorldState::sea_floor_settled`, 3).
    // + 2: R1.5 test holes (2026-12-27), the `mod seam_wiring_civ_tests` lines.
    ("lib.rs", 8851),
    ("llm_bridge.rs", 77),
    ("llm_keystore.rs", 234),
    ("llm_keystore_android.rs", 158),
    ("llm_models.rs", 50),
    ("llm_stream.rs", 227),
    // 3485 + 14: R1.5, the softer relief (Ruling LC item 65), test-only: two tests measure a stage on the relief from before it.
    // 3499 + 49: R1.5, the 3D view keeps half of the added fine relief close up (item 65): 16 of code beside the fade it changes, 33 of test.
    // 3548 - 10: the added fine relief is off again close up in 3D (Ruling LC item 66): the half and its furrow curve are gone.
    ("lod_bridge.rs", 3538),
    ("lod_sweep.rs", 927),
    // 169 + 14: P-2 after its independent check (2026-12-28), test-only: the tile gate draws the river and the valley.
    // 183 + 31: P-2, the recheck's gaps (2026-12-28), test-only: the grid raster, delta fans and the young-volcano world.
    ("lod_tile_bench.rs", 214),
    // +42: R1.5 C-5 (REFACTOR_PLAN.md): the snapshot carries whether the world's volcanoes were aged, its fingerprint reads
    // their years, and the test of it. The law itself is in `cartalith_terrain::volcano_age`.
    // +39: R1.5 SW-1, a world records how its volcanoes were stamped: `LithoSource::of`, and the test that the tiles follow the years.
    // +21: OG-11b (REFACTOR_PLAN.md): test-only, a volcano over the date line in the tiles.
    // +15: R1.5, the lava of each style (the owner, 2026-12-27: "The lava colouring should go with the style"): its tests.
    // +1: R1.5 C-13: the tiles read the settled sea floor.
    // 3914 + 1: R1.5, the same.
    ("lod_worker.rs", 3931),
    // +1: as `info_tile.rs`.
    ("measure_bridge.rs", 1177),
    // 587 + 2: R1.5 FX-08a (as `regen_keep.rs`).
    // 589 + 59: R1.5 date-line names, one name for the sides of a river or a range (`join_chains`, `share_range_names`)
    // and their tests; they stand beside the naming they share.
    // + 18: R1.5 test holes (2026-12-27), the seat through `seat_now`, and its test.
    ("name_style_bridge.rs", 666),
    ("ops_bridge.rs", 106),
    ("pack.rs", 1539),
    ("paint_bridge.rs", 2411),
    // +4: R1.5 SW-1, the three switches (REFACTOR_PLAN.md D-2).
    // +2: R1.5 LC-32 and OG-11 switched on, the two switches.
    // +4: R1.5 SW-2, its four switches.
    // +1: R1.5 C-4's switch-on.
    // +1: R1.5 C-7's.
    // +4: R1.5, the volcano and sea switch-on (2026-12-27): the four switches.
    ("param_catalogue.rs", 448),
    // Raised from 2867 by R1.5: the load rule of its fixes (`R15_FIXES`, `settle_fixes`; `REFACTOR_PLAN.md` D-2).
    // +32: R1.5 SW-1, the three switches' defaults, rows and lists.
    // +15: R1.5 LC-32 and OG-11 switched on, the two switches' defaults, rows and lists.
    // +25: R1.5 SW-2, its four switches' defaults, rows and lists.
    // +8: R1.5 C-4's switch-on, its default, row and lists.
    // +9: R1.5 C-7's, the same.
    // 2988 + 10: R1.5 one seed, `DEVICE_CHOICE`: the GPU choice goes with the rules a new world restarts from.
    // +28: R1.5, the volcano and sea switch-on (2026-12-27): the four switches' defaults, rows and lists.
    ("params.rs", 3026),
    ("peak_refit_harness.rs", 1089),
    ("poi_bridge.rs", 436),
    // R1.5 shell-small (Ruling LC item 43): the empty namespace struct of a new bridge file; the total stays under its ceiling.
    ("popout_close.rs", 7),
    ("print_gamut.rs", 662),
    ("print_gamut_tests.rs", 221),
    // 583 + 20: R1.5 world rename, the print title holds the longest (48-character) name, and its test.
    ("print_sheet.rs", 603),
    ("progress_bridge.rs", 8),
    // 9976 + 90: R2-0 G0-b (REFACTOR_PLAN.md, Ruling LC item 12): the GT-world test harness's `#[cfg(test)]` shim `save_and_reopen_for_tests` (`ReopenedForTests`).
    // 10066 + 461: R1.5 FX-08a (as `regen_keep.rs`).
    // 10527 + 22: R1.5 SW-1, a world records how its volcanoes were stamped: the save round trip of it.
    // + 15: R1.5 C-8 (as `lib.rs`): its member in the project file, and a test's view of that document. (Its own pin said + 10: five lines of
    // headroom under the pin of its branch, which the exact count of SW-1 had taken up.)
    // +5: R1.5 SW-2, test-only, a saved world's rock column, which the towns read.
    // +5: R1.5 OG-11d (as `label_bridge/lake.rs`).
    // +39: R1.5 OG-11d (as `label_bridge/lake.rs`).
    // +26: R1.5 one seed, the regions a note waits for, in the settlements document, and their test.
    // +22: R1.5 one seed, where a named town has stood, and which journeys wait, in the same document, and their check; of the regions
    // that are away only those something names.
    // +25: R1.5 C-13, a world records whether its sea floor was settled (`WorldState::sea_floor_settled`, saved with the substrate): the test that it survives saving and reopening.
    // + 19: R1.5 test holes (2026-12-27), a save after a deletion keeps every province: the bound and its test.
    // 10613 + 31: R1.5, the softer relief (Ruling LC item 65), test-only: a saved project and a saved look under it.
    // 10692 + 28: one test, what a saved look and a saved project do with the form in steep snow (Ruling LC item 65).
    // +1: R1.5, the volcano and sea switch-on (2026-12-27): a test's note.
    ("project_bridge.rs", 10765),
    // R1.5 FX-08a (REFACTOR_PLAN.md 4.5, Ruling LC items 3, 10, 12): the glue around it: the held data and the ids it names.
    // 177 + 8: R1.5 FX-08b: `not_there`, the words for a province or landmass that changed, beside the report rows that use them; it moves with
    // them (T2-d). What re-files the notes of a turned map went to `cartalith-vault` instead (`LinkStore::refile_marks`): it reads that crate's data only.
    // 185 + 13: R1.5 one seed, `journey_ends`: the towns that the saved journeys name.
    ("regen_bridge.rs", 198),
    // R1.5 FX-08a (REFACTOR_PLAN.md 4.5, Ruling LC items 3, 10, 12): what a same-seed regenerate keeps. Here because its rules read `CivData`, `PlaceExtras`,
    // `FactionRoster` and `SculptEditor`, which are still this crate's; it moves with them (T2-d).
    // 1462 + 2: R1.5 FX-08c (Ruling LC item 40): `Flag::at`, where a waiting settlement stood, so that the list beside the map can show it.
    // 1464 + 41: R1.5 one seed, `AwayRegions` and the landmasses' ids through a recompute; the ids it keeps are dealt here.
    // 1505 + 96: R1.5 one seed, an id never passes to another town, province or landmass (`match_places`, `PlaceRecord::earlier`,
    // `keep_landmass_ids`).
    // + 27: R1.5 test holes (2026-12-27), `seat_now` and `seated_provinces`; here because `PlaceRecord` is.
    ("regen_keep.rs", 1628),
    // R1.5 FX-08a (REFACTOR_PLAN.md 4.5, Ruling LC items 3, 10, 12): its unit tests.
    // 758 + 1: R1.5 FX-08c: its check.
    // 759 + 91: R1.5 one seed, their three tests.
    // 850 + 129: R1.5 one seed, the tests of that.
    // + 30: R1.5 test holes (2026-12-27), their test.
    ("regen_keep_tests.rs", 1009),
    // 0 + 329: R1.5 FX-08a, Ruling LC item 22: turning the marks along with a re-centred map.
    // +20: R1.5 OG-11d (as `label_bridge/lake.rs`).
    ("regen_turn.rs", 349),
    ("region_edit_bridge.rs", 39),
    // 16764 + 47: R1.5, the rich palette of Natural Vibrant (Ruling LC item 46).
    // 16811 + 60: R1.5, its sea by metres (item 47).
    // 16871 - 13: R1.5, calm plains, held amplitude, mottle fade (item 47).
    // 16858 + 73: R1.5, the pale coast edge (item 47).
    // +3: R1.5, the lava course, a fact of the world the flows drawn must read (the owner's lava check, 2026-12-27).
    // +27: R1.5, the lava of each style (the owner, 2026-12-27: "The lava colouring should go with the style"): the setting and its two questions.
    // +11: R1.5 C-13: the sea's colours over a settled floor (`Npr::sea_floor`), and the plain contour over lava in Tanaka relief.
    // 16931 + 47: R1.5, the softer relief's two settings (`tile_meso_match`, `zoom_detail_hold`), off.
    // 16978 + 13: R1.5, that relief on in Natural Vibrant and Satellite relief (item 65).
    // 16991 + 97: R1.5, the softer relief mended (Ruling LC item 65): steep snow keeps its form (`snow_form`), with its test.
    // +2: R1.5, the volcano and sea switch-on (2026-12-27): the lava of every style on, and its doc.
    ("render.rs", 17131),
    ("river_delta.rs", 2101),
    ("river_field.rs", 2001),
    ("river_leg_current_census.rs", 1283),
    ("river_meander.rs", 270),
    ("river_realism.rs", 854),
    ("river_straight.rs", 303),
    ("river_stroke.rs", 3411),
    ("rock_detail_bridge.rs", 55),
    // Test-only: C-8's wiring, the keep rule and the guard against a second rock.
    // 167 + 1: P-2 (2026-12-28), test-only: the row for the gates' copy of the screen's grid raster (`gate_world.rs`).
    ("rock_column_tests.rs", 168),
    // R1.5, the tick boxes of the newer rules before Generate (owner, 2026-12-24). Here because it reads `params.rs`, still this crate's; it moves with
    // it (T1).
    // 324 + 3: the rules in doubt, for the card (its check, 2026-12-24).
    ("rules_question.rs", 327),
    // + 72: R1.5 C-8 (as `lib.rs`): the panel and the layers read the civilisation's rock, the wildlife cache hashes it, and their tests.
    // 4351 + 16: R1.5 C-13: the height view over a settled sea floor.
    // +3: R1.5 C-13, a world records whether its sea floor was settled (`WorldState::sea_floor_settled`, saved with the substrate): the height view, the currents and the tides read it.
    ("sample_bridge.rs", 4370),
    // 1539 + 1: R1.5 FX-08a (as `regen_keep.rs`).
    ("sculpt_bridge.rs", 1540),
    ("sea_live_bridge.rs", 306),
    ("sea_site_census.rs", 677),
    // Test-only, R1.5 test holes (2026-12-27): the seam wraps `seam_wiring_tests.rs` could not hold (it drives `compute_civilisation`, still this crate's).
    ("seam_wiring_civ_tests.rs", 102),
    // Test-only: the app passes the seam fixes their `wrap` (RX-07, RX-08).
    // + 25: OG-11b (REFACTOR_PLAN.md): test-only, a volcano over the date line under the Sample panel, and the cone the other two share.
    ("seam_wiring_tests.rs", 137),
    ("selection.rs", 390),
    // 516 + 4: R1.5 FX-08a (as `regen_keep.rs`).
    ("story_bridge.rs", 520),
    // +8: R1.5 C-13, a world records whether its sea floor was settled (`WorldState::sea_floor_settled`, saved with the substrate): its key.
    ("substrate.rs", 424),
    ("timeline_bridge.rs", 1174),
    // 571 + 7: R1.5 FX-08a, the frozen-town warning.
    ("town_layout_bridge.rs", 578),
    // 320 + 27: R1.5 FX-08a, the frozen-town warning.
    ("town_layout_bridge/tests.rs", 347),
    ("town_layout_bridge/tests/census.rs", 244),
    ("town_measures.rs", 510),
    ("town_river_census.rs", 3931),
    ("town_water.rs", 214),
    ("trace_bridge.rs", 7),
    ("travel_bridge.rs", 1811),
    ("undo.rs", 1600),
    ("undo_group_bridge.rs", 154),
    ("urban_bridge.rs", 568),
    ("valley_shade.rs", 904),
    ("vault_bridge.rs", 517),
    ("vault_saf.rs", 167),
    // 1252 + 93: R1.5, the lava of each style (the owner, 2026-12-27: "The lava colouring should go with the style"): `style_lava`, most of it documentation.
    // 1345 + 41: R1.5: lava made clear in Night, Tanaka relief and the other ramps (the check of 2026-12-27), most of it documentation.
    // 1386 + 9: R1.5, acid water in a crater only (2026-12-28): the reason, and its test.
    ("volcano_look.rs", 1395),
    // Test-only: the screen's and the direct export's volcano table, private to `lib.rs` (the check of 2026-12-27).
    // +13: R1.5 C-13, a world records whether its sea floor was settled (`WorldState::sea_floor_settled`, saved with the substrate): the test of who reads it.
    ("volcano_wire_tests.rs", 59),
    ("wall_gap_census.rs", 162),
    ("way_census.rs", 1190),
    ("way_drag_window_census.rs", 157),
    ("way_join_census.rs", 531),
    ("world_art.rs", 315),
    // New: R2-0 G0-b (REFACTOR_PLAN.md, Ruling LC item 12): the GT-world test harness itself, a `#[cfg(test)]` module (cdylib-only crate, so not `tests/`).
    // 758 + 3: R1.5 FX-08a (as `regen_keep.rs`). + 52: R1.5 C-2, one digest line per parameter (`param_lines`) and its test, asked for by the preparation's review.
    // 813 + 6: R1.5 SW-1, a world records how its volcanoes were stamped: its line.
    // + 3: R1.5 C-8 (as `lib.rs`).
    // +6: R1.5 C-13, a world records whether its sea floor was settled (`WorldState::sea_floor_settled`, saved with the substrate): its line.
    ("world_digest.rs", 828),
    ("world_summary.rs", 129),
    // + 1: R1.5 C-8 (as `lib.rs`).
    ("zero_factions_tests.rs", 370),
];

/// The files whose Godot-free count is above their ceiling (a file with no ceiling has zero), as messages naming
/// the growth. A function over maps so a test can feed it a mutant.
fn growth(now: &BTreeMap<String, usize>, ceiling: &BTreeMap<&str, usize>) -> Vec<String> {
    now.iter()
        .filter_map(|(f, &n)| {
            let c = ceiling.get(f.as_str()).copied().unwrap_or(0);
            (n > c).then(|| format!("{f}: {c} -> {n} (+{})", n - c))
        })
        .collect()
}

/// Protects: the ratchet. Godot-free lines inside `cartalith-godot/src` never rise, per file and in total
/// (`REFACTOR_PLAN.md` G0-j), so extracted code does not drift back and no new Godot-free file lands in the glue
/// crate. A fall passes and is printed (the pin can then be lowered; an unlowered pin leaves headroom, which the
/// owner may ask to close). On failure the message names each file and its growth.
#[test]
fn godot_free_lines_never_rise() {
    let now = measure_godot_free();
    if std::env::var("LAYERING_PRINT").is_ok() {
        for (f, n) in &now {
            println!("    (\"{f}\", {n}),");
        }
    }
    let ceiling: BTreeMap<&str, usize> = GODOT_FREE_CEILING.iter().copied().collect();
    assert_eq!(ceiling.len(), GODOT_FREE_CEILING.len(), "a file is listed twice in GODOT_FREE_CEILING");
    let (total_now, total_ceiling): (usize, usize) = (now.values().sum(), ceiling.values().sum());
    let grew = growth(&now, &ceiling);
    let fell: Vec<String> = ceiling.iter().filter(|&(f, &c)| now.get(*f).copied().unwrap_or(0) < c).map(|(f, &c)| format!("{f}: {c} -> {}", now.get(*f).copied().unwrap_or(0))).collect();
    println!("RATCHET Godot-free lines in cartalith-godot/src: {total_now} now, ceiling {total_ceiling}, {} files; fell in {} files (pin may be lowered)", now.len(), fell.len());
    assert!(grew.is_empty(), "Godot-free lines rose in cartalith-godot/src (total {total_now} against a ceiling of {total_ceiling}):\n  {}", grew.join("\n  "));
}

/// Protects: the ratchet's measure itself, on source text of known shape: a Godot item is not counted, a free item
/// is, the comment lines above an item go with it, and a file with only free items counts every line. A mutant
/// that counted nothing, or everything, turns this red (and `godot_free_lines_never_rise` could not tell).
#[test]
fn the_godot_free_measure_counts_what_it_says() {
    let src = "//! module doc\nuse std::fmt;\n\n/// free\nfn a() {\n    1;\n}\n\n/// glue\n#[godot_api]\nimpl X {\n    fn f(&self) -> GString { todo!() }\n}\n\n// free again\nfn b() {}\n";
    // Items by the cut: [doc, use, blank] 3 lines free; [/// free, fn a, body, }, blank] 5 free; [/// glue,
    // #[godot_api], impl, fn f -> GString, }, blank before the next item's comment stays above it] 6 Godot;
    // [// free again, fn b] 2 free. 16 lines, 6 of them the glue item.
    assert_eq!(godot_free_lines(src), 10);
    assert!(godot_hit("    let v: Variant = x;") && godot_hit("    let a: PackedByteArray = b;") && !godot_hit("    // GString in a comment"));
    assert_eq!(godot_free_lines("fn only() {}\n"), 1);
    assert_eq!(godot_free_lines("fn g() -> GString { x }\n"), 0);
}

/// Protects: the two ratchets' own teeth, on mutants of the measured values (the real files are never edited).
/// One more Godot-free line in an existing file, and a new Godot-free file, each fail the line ratchet; a fall
/// passes; one new `#[path]` include and one removed one each fail rule 8's pin. Graded against the green
/// control (the real measurements pass).
#[test]
fn the_ratchets_fail_on_growth_and_on_a_new_include() {
    let ceiling: BTreeMap<&str, usize> = GODOT_FREE_CEILING.iter().copied().collect();
    let now = measure_godot_free();
    assert!(growth(&now, &ceiling).is_empty(), "the control (today's measurement) must pass");
    let (file, n) = now.iter().next().map(|(f, &n)| (f.clone(), n)).expect("a file");
    let mut one_more = now.clone();
    one_more.insert(file.clone(), n + 1);
    assert_eq!(growth(&one_more, &ceiling).len(), 1, "one more Godot-free line must fail");
    assert!(growth(&one_more, &ceiling)[0].contains(&file));
    let mut new_file = now.clone();
    new_file.insert("a_new_file.rs".into(), 1);
    assert_eq!(growth(&new_file, &ceiling).len(), 1, "a new Godot-free file has a ceiling of zero");
    let mut fell = now.clone();
    fell.insert(file, n.saturating_sub(1));
    assert!(growth(&fell, &ceiling).is_empty(), "a fall must pass");

    let known: BTreeSet<(String, String)> = KNOWN_PATH_INCLUDES.iter().map(|&(a, b)| (a.to_string(), b.to_string())).collect();
    let mut plus = known.clone();
    plus.insert(("cartalith-godot/tests/x.rs".into(), "cartalith-godot/src/params.rs".into()));
    let (added, stale) = include_diff(&plus, &known);
    assert_eq!((added.len(), stale.len()), (1, 0));
    let mut minus = known.clone();
    let first = minus.iter().next().cloned().expect("an include");
    minus.remove(&first);
    let (added, stale) = include_diff(&minus, &known);
    assert_eq!((added.len(), stale.len()), (0, 1));
}
