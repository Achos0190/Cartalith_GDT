//! **No platform maths in world-shaping code** (`REFACTOR_PLAN.md` FX-10b/c, Ruling LE, 2026-12-22).
//!
//! One seed must give one world on every device. `f64::sin`, `exp`, `hypot`, `powf` and their kind call the
//! platform's C library, and Windows and Android round them differently; `cartalith-jsmath` is our own code and
//! gives the same bits everywhere. This test reads the sources of the crates in [`CRATES`] and fails on every std
//! call of [`BANNED`] that [`ALLOWED`] does not name with a reason.
//!
//! **To extend it** to another crate: add its folder to [`CRATES`], run the test, and switch or allow-list what it
//! prints. An entry of [`ALLOWED`] that no longer matches a call is an error too, so the list only shrinks.
//!
//! **Not banned:** `sqrt`, `mul_add`, `abs`, `floor`, `%` (IEEE-754 fixes their result), `to_radians` and
//! `to_degrees` (one multiplication), and `powi` (a fixed chain of multiplications in rustc's own runtime).
//!
//! **Must never:** pass because it read nothing ([`the_scan_reads_every_crate`]), or accept an entry without a reason.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// The crate folders held to the rule. Still to come: `cartalith-terrain`, `-erosion`, `-engine`, `-godot`, and
/// `-urban`, `-spatial`, `-noise` (FX-10b/c, second half).
const CRATES: &[&str] = &["cartalith-climate", "cartalith-hydrology", "cartalith-civ", "cartalith-assets"];

/// The `f64`/`f32` methods whose result the platform's library decides.
const BANNED: &[&str] = &[
    "sin", "cos", "tan", "sin_cos", "asin", "acos", "atan", "atan2", "sinh", "cosh", "tanh", "asinh", "acosh", "atanh", "exp",
    "exp2", "exp_m1", "ln", "ln_1p", "log", "log2", "log10", "powf", "hypot", "cbrt",
];

/// Calls that may stay: `(file, function, reason)`. The function is the nearest `fn` above the call; the entry covers
/// every banned call inside it. The reason must say why the result never reaches a world, a town layout or a save.
const ALLOWED: &[(&str, &str, &str)] = &[
    ("cartalith-civ/src/labels.rs", "arc_label_layout", "draw only: where a bowed label's glyphs are painted; the label stores its bow, not the glyphs"),
    ("cartalith-civ/src/labels.rs", "line_label_layouts", "draw only: which stretch of a line a label is painted along, worked out again for every frame"),
    ("cartalith-civ/src/labels.rs", "distance_to_line", "draw only: a helper of `place_along`"),
    ("cartalith-civ/src/labels.rs", "cumulative", "draw only: a helper of `line_label_layouts`"),
    ("cartalith-civ/src/labels.rs", "place_along", "draw only: glyph places and angles along a line, never stored"),
    ("cartalith-civ/src/way_audit.rs", "sample_way", "measurement only: the audit reads drawn roads for tests and censuses; nothing generates from it"),
    ("cartalith-civ/src/way_audit.rs", "near", "measurement only: the audit reads drawn roads for tests and censuses; nothing generates from it"),
    ("cartalith-civ/src/way_audit.rs", "bundle_stretches_with", "measurement only: the audit reads drawn roads for tests and censuses; nothing generates from it"),
    ("cartalith-civ/src/way_audit.rs", "nearest_other_way", "measurement only: the audit reads drawn roads for tests and censuses; nothing generates from it"),
    ("cartalith-civ/src/way_audit.rs", "water_samples", "measurement only: the audit reads drawn roads for tests and censuses; nothing generates from it"),
    ("cartalith-civ/src/way_audit.rs", "drawn_length", "measurement only: the audit reads drawn roads for tests and censuses; nothing generates from it"),
];

/// `text` with comments, string and char literals blanked, so only code is searched. Line breaks stay.
/// Raw strings are handled for `r"…"` and `r#"…"#`, the two forms the workspace uses.
fn code_only(text: &str) -> String {
    let c: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    // Copies `n` characters as blanks, keeping line breaks.
    let blank = |out: &mut String, from: usize, to: usize| {
        for &ch in &c[from..to.min(c.len())] {
            out.push(if ch == '\n' { '\n' } else { ' ' });
        }
    };
    while i < c.len() {
        let start = i;
        let next = c.get(i + 1).copied();
        let ident_before = i > 0 && (c[i - 1].is_alphanumeric() || c[i - 1] == '_');
        if c[i] == '/' && next == Some('/') {
            while i < c.len() && c[i] != '\n' {
                i += 1;
            }
        } else if c[i] == '/' && next == Some('*') {
            i += 2;
            while i < c.len() && !(c[i] == '*' && c.get(i + 1) == Some(&'/')) {
                i += 1;
            }
            i += 2;
        } else if c[i] == 'r' && !ident_before && (next == Some('"') || (next == Some('#') && c.get(i + 2) == Some(&'"'))) {
            let hash = next == Some('#');
            i += if hash { 3 } else { 2 };
            while i < c.len() && !(c[i] == '"' && (!hash || c.get(i + 1) == Some(&'#'))) {
                i += 1;
            }
            i += if hash { 2 } else { 1 };
        } else if c[i] == '"' {
            i += 1;
            while i < c.len() && c[i] != '"' {
                i += if c[i] == '\\' { 2 } else { 1 };
            }
            i += 1;
        } else if c[i] == '\'' && (next == Some('\\') || c.get(i + 2) == Some(&'\'')) {
            // A char literal; a lone quote is a lifetime and falls through.
            i += if next == Some('\\') { 3 } else { 2 };
            while i < c.len() && c[i] != '\'' {
                i += 1;
            }
            i += 1;
        } else {
            out.push(c[i]);
            i += 1;
            continue;
        }
        blank(&mut out, start, i);
    }
    out
}

/// Every banned call in one file's text outside `#[cfg(test)]` items: `(line, enclosing function, std function)`.
fn banned_calls(text: &str) -> Vec<(usize, String, String)> {
    let code = code_only(text);
    let is_word = |ch: char| ch.is_alphanumeric() || ch == '_';
    let (mut found, mut current) = (Vec::new(), String::from("(top level)"));
    // Inside a test item: brace depth, and whether its first brace was seen.
    let mut test: Option<(i32, bool)> = None;
    for (n, line) in code.lines().enumerate() {
        let t = line.trim_start();
        if test.is_none() && (t.starts_with("#[cfg(test") || t.starts_with("#[cfg(all(test")) {
            test = Some((0, false));
        }
        if let Some((depth, opened)) = test.as_mut() {
            for ch in line.chars() {
                match ch {
                    '{' => (*depth, *opened) = (*depth + 1, true),
                    '}' => *depth -= 1,
                    _ => {}
                }
            }
            if (*opened && *depth <= 0) || (!*opened && t.trim_end().ends_with(';')) {
                test = None;
            }
            continue;
        }
        // `fn name`, as a word of its own.
        for (at, _) in line.match_indices("fn ") {
            if !line[..at].ends_with(is_word) {
                let name: String = line[at + 3..].trim_start().chars().take_while(|&ch| is_word(ch)).collect();
                if !name.is_empty() {
                    current = name;
                }
            }
        }
        for f in BANNED {
            // `x.sin()`, at a line start too, and the path form `f64::sin`.
            let method = line.match_indices(&format!(".{f}(")).count();
            let path = ["f64::", "f32::"]
                .iter()
                .flat_map(|p| {
                    let needle = format!("{p}{f}");
                    line.match_indices(&needle).map(|(at, m)| at + m.len()).collect::<Vec<_>>()
                })
                .filter(|&end| !line[end..].starts_with(is_word))
                .count();
            found.extend((0..method + path).map(|_| (n + 1, current.clone(), f.to_string())));
        }
    }
    found
}

/// Every `.rs` file under `dir`, test files (`tests.rs`, `*_tests.rs`, a `tests` folder) left out.
fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())).map(|e| e.unwrap().path()).collect();
    entries.sort();
    for p in entries {
        let name = p.file_name().unwrap().to_string_lossy().into_owned();
        if p.is_dir() {
            if name != "tests" {
                sources(&p, out);
            }
        } else if name.ends_with(".rs") && name != "tests.rs" && !name.ends_with("_tests.rs") {
            out.push(p);
        }
    }
}

/// `(crate-relative path such as "cartalith-civ/src/lib.rs", text)` of every source file of one crate.
fn crate_files(name: &str) -> Vec<(String, String)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
    let mut files = Vec::new();
    sources(&root.join(name).join("src"), &mut files);
    files
        .into_iter()
        .map(|p| {
            let rel = p.strip_prefix(&root).unwrap().to_string_lossy().replace('\\', "/");
            (rel, std::fs::read_to_string(&p).unwrap())
        })
        .collect()
}

/// Protects one seed, one world: a new `x.sin()` in a world-shaping module is caught when it is written, not when a
/// phone draws another coast.
#[test]
fn world_shaping_code_calls_no_platform_maths() {
    let mut used = BTreeSet::new();
    let mut bad = Vec::new();
    for name in CRATES {
        for (file, text) in crate_files(name) {
            for (line, func, call) in banned_calls(&text) {
                match ALLOWED.iter().position(|(f, g, _)| *f == file && *g == func) {
                    Some(k) => {
                        used.insert(k);
                    }
                    None => bad.push(format!("{file}:{line} [{func}] std `{call}`")),
                }
            }
        }
    }
    assert!(bad.is_empty(), "use the `cartalith_jsmath` helper, or add an ALLOWED entry with its reason:\n{}", bad.join("\n"));
    let stale: Vec<_> = ALLOWED.iter().enumerate().filter(|(k, _)| !used.contains(k)).map(|(_, e)| e).collect();
    assert!(stale.is_empty(), "ALLOWED entries that match no call any more, remove them: {stale:?}");
    assert!(ALLOWED.iter().all(|(_, _, why)| why.len() > 20), "every ALLOWED entry gives its reason");
}

/// Protects the test above from passing on nothing: each crate has files, and code with no std call left still has the
/// helper calls that replaced them.
#[test]
fn the_scan_reads_every_crate() {
    for name in CRATES {
        let files = crate_files(name);
        assert!(files.iter().any(|(_, t)| code_only(t).contains("js_")), "{name}: no helper call seen in {} files", files.len());
    }
}

/// Protects the scanner: it sees each call form, and nothing in comments, strings or test items.
#[test]
fn the_scanner_sees_calls_and_only_calls() {
    let hits = |s: &str| banned_calls(s).into_iter().map(|(l, f, c)| format!("{l}:{f}:{c}")).collect::<Vec<_>>();
    assert_eq!(hits("fn a() {\n    x.sin() + y\n        .powf(2.0)\n}"), ["2:a:sin", "3:a:powf"]);
    assert_eq!(hits("fn b(v: &[f64]) { v.iter().map(|x| x.ln()); }\nfn c() { f64::exp(1.0); g(f32::hypot) }"), ["1:b:ln", "2:c:exp", "2:c:hypot"]);
    assert_eq!(hits("// x.sin()\n/* x.cos() */ fn d() { p(\"x.exp()\", r#\"x.ln()\"#, '\"'); js_sin(x); x.sinc(); f64::expo(1.0); }"), Vec::<String>::new());
    assert_eq!(hits("#[cfg(test)]\nmod tests {\n    fn t() { x.sin(); }\n}\nfn e<'a>(x: &'a f64) { x.cos(); }"), ["5:e:cos"]);
}
