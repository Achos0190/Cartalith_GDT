//! Refactor gate harness (R0 baseline, 2026-12-21): dumps every field of the app's parameter table
//! (`cartalith_engine::params::defaults()`) and of the engine's own `WorldParams::defaults()` as `key=value` lines, plus every
//! `params::PARAMS` key read back through `params::get`, plus `NOT_OFFERED`. It protects the proof gate "every Sec.7p switch
//! reads the same": a refactor step must leave the three dumps byte-identical. It asserts nothing about any value (a dump, not
//! a pin); the only assertion is that the dumps are non-empty and every PARAMS key has a getter (never a silently empty dump).
//! Run: `cargo test --release -p cartalith-godot --test switch_dump -- --ignored --nocapture --test-threads 1`
//! The output lines start with `DUMPA|` (app defaults, Debug), `DUMPE|` (engine defaults, Debug), `DUMPK|` (PARAMS via get),
//! `DUMPN|` (NOT_OFFERED). Filter with `grep '^DUMP'` and compare the files with diff.
//!
//! Landed as gate GT-switch at `REFACTOR_PLAN.md` step G0-a (R2-0, 2026-12-21), byte for byte the R0 scratch test
//! (`docs/evidence/refactor-r0-2026-12-21/baseline/switch_dump_test.rs.txt`) plus this paragraph, until T1 (2026-12-28) made the table a module of the engine. The gate: for each tag,
//! `grep -o 'DUMPA|.*' log | sed 's/^DUMPA|//' | sha256sum` (LF line ends; `grep -o` because libtest prints the first
//! line after `test switch_dump ... `) must equal that folder's `6_dump_sha256.txt` (A = app defaults, E = engine
//! defaults, N = not-offered, K = the table). In R1.5's block D only the step's own new switch key may differ.

use cartalith_engine::params;

/// Debug of a struct with `{:#?}` is multi-line; flatten it to `path=value` lines by tracking nesting, so a diff names the field.
fn flatten(tag: &str, dbg: &str) {
    let mut stack: Vec<String> = Vec::new();
    for raw in dbg.lines() {
        let t = raw.trim();
        if t.ends_with('{') || t.ends_with('[') || t.ends_with('(') {
            let name = t.trim_end_matches(['{', '[', '(']).trim().trim_end_matches(':').trim().to_string();
            stack.push(name);
        } else if t == "}" || t == "]" || t == ")" || t == "}," || t == "]," || t == ")," {
            stack.pop();
        } else {
            let path: Vec<&str> = stack.iter().map(|s| s.as_str()).filter(|s| !s.is_empty()).collect();
            println!("{tag}|{}.{}", path.join("."), t.trim_end_matches(','));
        }
    }
}

#[test]
#[ignore = "baseline dump: prints every default switch/value; asserts nothing about them"]
fn switch_dump() {
    let app = params::defaults();
    let eng = cartalith_engine::WorldParams::defaults(0, 0, 0); // the same (gw, gh, seed) `params::defaults()` itself starts from
    flatten("DUMPA", &format!("{app:#?}"));
    flatten("DUMPE", &format!("{eng:#?}"));
    assert!(!params::PARAMS.is_empty());
    for s in params::PARAMS {
        let a = params::get(&app, s.key).unwrap_or_else(|| panic!("no getter for {}", s.key));
        let e = params::get(&eng, s.key).unwrap_or_else(|| panic!("no getter for {}", s.key));
        println!("DUMPK|{}|app={:?}|engine={:?}|kind={:?}|min={}|max={}", s.key, a, e, s.kind, s.min, s.max);
    }
    for k in params::NOT_OFFERED {
        println!("DUMPN|{k}");
    }
}
