//! Crate layering check (`RUSTGIS_STUDY.md` section 6 and section 8; RustGIS's
//! `cargo xtask layers` is the model, done here as a plain `cargo test`).
//!
//! [`ALLOWED`] is the workspace's inter-crate dependency graph as it stood on
//! 2026-12-06, read from every `crates/*/Cargo.toml` (`CODEBASE_INVENTORY.md`
//! has the same graph in prose). The test fails when a crate gains a
//! `cartalith-*` dependency that is not listed, when a new crate appears that
//! the list does not know, or when a listed edge is gone (so the list never
//! goes stale). Adding an edge on purpose means editing [`ALLOWED`] in the same
//! change, where a reviewer sees it -- and, once refactor R1 writes
//! `CRATE_GRAPH_TARGET.md`, checking it against that target.
//!
//! Only normal dependencies (`[dependencies]` and `[target.'...'.dependencies]`)
//! are layering: dev-dependencies may reach upward for tests (the GPU crate's
//! tests use the engine) and are not checked. Hosted in `cartalith-rng`
//! because it has no dependencies of its own and builds in seconds; it reads
//! files only, never another crate's code.
//!
//! Must never parse more than it needs: plain text, one dependency per line,
//! the form every manifest here uses (`cartalith-x = { path = ... }`). A
//! `[dependencies.cartalith-x]` table header is also caught.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Every crate and the workspace crates it may depend on (normal dependencies
/// only). Read from the manifests on 2026-12-06; edit here, deliberately, to
/// add an edge.
const ALLOWED: &[(&str, &[&str])] = &[
    ("cartalith-app", &["cartalith-engine"]),
    ("cartalith-assets", &["cartalith-jsmath", "cartalith-noise"]),
    (
        "cartalith-civ",
        &[
            // R2 T2-d: the ocean currents and the wind of the civilisation pass (`pipeline::coarse_ocean_wind_fields`).
            "cartalith-climate",
            "cartalith-engine",
            "cartalith-erosion",
            "cartalith-hydrology",
            "cartalith-jsmath",
            "cartalith-noise",
            "cartalith-rng",
            "cartalith-terrain",
            "cartalith-urban",
            "cartalith-vault",
        ],
    ),
    ("cartalith-climate", &["cartalith-jsmath", "cartalith-noise", "cartalith-terrain"]),
    (
        "cartalith-engine",
        &[
            "cartalith-assets",
            "cartalith-climate",
            "cartalith-erosion",
            "cartalith-gpu",
            "cartalith-hydrology",
            "cartalith-io",
            "cartalith-jsmath",
            "cartalith-spatial",
            "cartalith-terrain",
        ],
    ),
    ("cartalith-erosion", &["cartalith-jsmath", "cartalith-noise", "cartalith-rng", "cartalith-terrain"]),
    (
        "cartalith-godot",
        &[
            "cartalith-app",
            "cartalith-assets",
            "cartalith-civ",
            "cartalith-climate",
            "cartalith-engine",
            "cartalith-gpu",
            "cartalith-hydrology",
            "cartalith-io",
            "cartalith-jsmath",
            "cartalith-knowledge",
            "cartalith-llm",
            "cartalith-noise",
            "cartalith-render",
            "cartalith-rng",
            "cartalith-spatial",
            "cartalith-terrain",
            "cartalith-trace",
            "cartalith-vault",
        ],
    ),
    ("cartalith-gpu", &["cartalith-jsmath", "cartalith-noise"]),
    ("cartalith-hydrology", &["cartalith-jsmath", "cartalith-terrain"]),
    ("cartalith-io", &["cartalith-spatial"]),
    ("cartalith-jsmath", &[]),
    ("cartalith-knowledge", &["cartalith-vault"]),
    ("cartalith-llm", &["cartalith-vault"]),
    ("cartalith-llm-loopback", &["cartalith-llm"]),
    ("cartalith-noise", &[]),
    (
        "cartalith-render",
        &[
            "cartalith-assets",
            "cartalith-civ",
            "cartalith-climate",
            "cartalith-engine",
            "cartalith-hydrology",
            "cartalith-io",
            "cartalith-jsmath",
            "cartalith-noise",
            "cartalith-spatial",
            "cartalith-terrain",
        ],
    ),
    ("cartalith-rng", &[]),
    ("cartalith-spatial", &["cartalith-jsmath"]),
    ("cartalith-terrain", &["cartalith-jsmath", "cartalith-noise", "cartalith-rng", "cartalith-spatial"]),
    ("cartalith-trace", &[]),
    ("cartalith-urban", &["cartalith-jsmath", "cartalith-rng"]),
    ("cartalith-vault", &[]),
];

/// The `cartalith-*` normal dependencies named in one manifest's text.
fn normal_workspace_deps(manifest: &str) -> BTreeSet<String> {
    let mut deps = BTreeSet::new();
    let mut in_deps = false;
    for line in manifest.lines().map(str::trim) {
        if let Some(header) = line.strip_prefix('[') {
            let header = header.trim_end_matches(']');
            // `[dependencies.cartalith-x]`: a dependency as its own table.
            if let Some(name) = header.strip_prefix("dependencies.").filter(|n| n.starts_with("cartalith-")) {
                deps.insert(name.to_string());
            }
            in_deps = header == "dependencies" || (header.starts_with("target.") && header.ends_with(".dependencies"));
            continue;
        }
        if in_deps && line.starts_with("cartalith-") {
            if let Some(name) = line.split(['=', '.', ' ']).next() {
                deps.insert(name.to_string());
            }
        }
    }
    deps
}

/// Protects: the workspace's crate layering. Fails on any inter-crate
/// dependency edge (or new crate) not in `ALLOWED`, and on a listed edge that
/// no longer exists.
#[test]
fn workspace_crate_graph_matches_the_allow_list() {
    let crates_dir = Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("crates/ directory");
    let mut actual: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for entry in std::fs::read_dir(crates_dir).expect("read crates/") {
        let manifest = entry.expect("dir entry").path().join("Cargo.toml");
        if let Ok(text) = std::fs::read_to_string(&manifest) {
            let name = manifest.parent().unwrap().file_name().unwrap().to_string_lossy().into_owned();
            actual.insert(name, normal_workspace_deps(&text));
        }
    }
    let allowed: BTreeMap<String, BTreeSet<String>> =
        ALLOWED.iter().map(|(c, d)| (c.to_string(), d.iter().map(|s| s.to_string()).collect())).collect();
    // Sanity: the reader found the workspace, not an empty directory.
    assert!(actual.len() >= 20 && actual["cartalith-godot"].contains("cartalith-engine"), "manifests not read: {actual:?}");

    let mut problems = Vec::new();
    for (krate, deps) in &actual {
        match allowed.get(krate) {
            None => problems.push(format!("new crate `{krate}` (depends on {deps:?}) is not in ALLOWED")),
            Some(ok) => {
                for d in deps.difference(ok) {
                    problems.push(format!("new edge `{krate}` -> `{d}` is not in ALLOWED"));
                }
                for d in ok.difference(deps) {
                    problems.push(format!("ALLOWED lists `{krate}` -> `{d}`, which the manifest no longer has"));
                }
            }
        }
    }
    for krate in allowed.keys().filter(|k| !actual.contains_key(*k)) {
        problems.push(format!("ALLOWED lists crate `{krate}`, which no longer exists"));
    }
    assert!(
        problems.is_empty(),
        "crate layering changed:\n  {}\nIf the change is deliberate, update ALLOWED in cartalith-native/crates/cartalith-rng/tests/rng_it/crate_layering.rs \
         (and check it against CRATE_GRAPH_TARGET.md once refactor R1 writes it).",
        problems.join("\n  ")
    );
}

/// Protects: the manifest reader -- normal and target dependencies count,
/// dev-dependencies and non-workspace crates do not, and the table form is caught.
#[test]
fn the_reader_sees_only_normal_workspace_dependencies() {
    let text = "[package]\nname = \"x\"\n[dependencies]\ncartalith-a = { path = \"../a\" }\nrayon = \"1\"\n\
                [target.'cfg(windows)'.dependencies]\ncartalith-b.path = \"../b\"\n\
                [dev-dependencies]\ncartalith-c = { path = \"../c\" }\n[dependencies.cartalith-d]\npath = \"../d\"\n";
    let got: Vec<String> = normal_workspace_deps(text).into_iter().collect();
    assert_eq!(got, ["cartalith-a", "cartalith-b", "cartalith-d"]);
}
