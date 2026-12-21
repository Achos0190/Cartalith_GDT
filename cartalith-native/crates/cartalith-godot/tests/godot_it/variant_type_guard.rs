//! FX-06 (`REFACTOR_PLAN.md` §3.3): no unchecked `Variant::to` in the gdext binding.
//!
//! `Variant::to::<T>()` panics when the value is of another type, and a panic in a `#[func]` crosses the gdext
//! boundary (`cartalith-rust-conventions`). R0's census counted `unwrap`/`expect` and could not see this spelling.
//! A source scan because a `Variant` needs a running Godot, so `cargo test` cannot make the wrong-typed call itself;
//! `docs/evidence/refactor-r1.5-fx06-2026-12-21/tools/wrong_type_probe.gd` makes it in the real engine.

use std::path::{Path, PathBuf};

/// Lines whose `.to::<` reads a value this crate itself just wrote, so its type is known without a check.
/// `jp_hull_rows` reads back the `name` it put in the row two statements earlier.
const OWN_VALUE: &[&str] = &["cartalith_civ::jp_hull_io(&v.to::<GString>().to_string())"];

/// Every `.rs` file under `dir`, recursively.
fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).expect("read src") {
        let p = e.expect("entry").path();
        if p.is_dir() {
            rs_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// Protects: a wrong-typed value from GDScript is refused, never a panic. Each `.to::<` in `src/` must sit in a match
/// arm on the value's own type (`VariantType::` on its line or the line above); anything else must use `try_to`.
#[test]
fn every_variant_to_is_behind_a_type_check() {
    let mut files = Vec::new();
    rs_files(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut files);
    let (mut checked, mut bad) = (0, Vec::new());
    for f in &files {
        let src = std::fs::read_to_string(f).expect("read source");
        let mut above = "";
        for (i, l) in src.lines().enumerate() {
            let code = l.split("//").next().unwrap_or("");
            if code.contains(".to::<") {
                if code.contains("VariantType::") || above.contains("VariantType::") {
                    checked += 1;
                } else if !OWN_VALUE.iter().any(|o| code.contains(o)) {
                    bad.push(format!("{}:{}: {}", f.display(), i + 1, l.trim()));
                }
            }
            above = l;
        }
    }
    assert!(checked >= 20, "found only {checked} type-checked conversions (24 at FX-06): the scan is broken");
    assert!(bad.is_empty(), "unchecked Variant::to (panics on a wrong type; use try_to):\n{}", bad.join("\n"));
}
