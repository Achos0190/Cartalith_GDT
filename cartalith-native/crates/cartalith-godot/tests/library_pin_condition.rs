//! **The library's pin must never run in the editor** (FX-17, `docs/evidence/refactor-r1.5-exit-crash-verify-2026-12-23/`
//! README section 3 and fault V2).
//!
//! `GodotExtension::on_stage_init` keeps the library mapped to the end of the process on Windows
//! (`GetModuleHandleExW` with `GET_MODULE_HANDLE_EX_FLAG_PIN`), which stops the exit crash of 0xC0000005. The pin cannot be
//! undone, and the editor's extension hot-reload needs the old copy of the library to go away: pinned in the editor, a
//! reload **never replaces** the library in memory, and Godot still answers "reloaded" (status 0), so nothing says so. The
//! checker proved it by taking the condition out. No other check in the repository held that condition.
//!
//! This test reads the source, not the running editor (the reload itself needs two builds of the library and a headless
//! editor plugin, `tools/ed.py` and `tools/editor_plugin.gd.txt` of the checker's folder). It fails when **any** use of the
//! pin flag in `crates/cartalith-godot/src` is not inside an `if` whose condition has `!` before
//! `Engine::singleton().is_editor_hint()`, when no use is found (it would be reading the wrong place), and when the `use`
//! line and the call are not both under such an `if`. It cannot tell a condition that is true in the editor by other means
//! (say a `|| true`): that is a reviewer's job, and the text says so here.
//!
//! **Must never** pass because it found nothing: [`the_pin_is_found`] is checked first.

use std::path::Path;

/// Every `.rs` file under `dir`, as `(path, lines)`.
fn sources(dir: &Path, out: &mut Vec<(String, Vec<String>)>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            sources(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            let text = std::fs::read_to_string(&p).unwrap();
            out.push((p.display().to_string(), text.lines().map(str::to_owned).collect()));
        }
    }
}

/// True when `line` is an `if` that opens a block and says `!` before `Engine::singleton().is_editor_hint()` (spaces allowed).
fn guards_editor(line: &str) -> bool {
    let squeezed: String = line.split_whitespace().collect();
    squeezed.starts_with("if") && squeezed.ends_with('{')
        && (squeezed.contains("!godot::classes::Engine::singleton().is_editor_hint()") || squeezed.contains("!Engine::singleton().is_editor_hint()"))
}

/// A use of the flag in code, not in a comment.
fn uses_pin(line: &str) -> bool {
    !line.trim_start().starts_with("//") && line.contains("GET_MODULE_HANDLE_EX_FLAG_PIN")
}

/// The pin sites as `(file, line number, the nearest `if ... {` line above it)`.
fn sites() -> Vec<(String, usize, String)> {
    let mut files = Vec::new();
    sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut files);
    let mut v = Vec::new();
    for (f, lines) in &files {
        for (i, l) in lines.iter().enumerate().filter(|(_, l)| uses_pin(l)) {
            let above = lines[..i].iter().rev().find(|x| { let t = x.trim_start(); t.starts_with("if ") && x.trim_end().ends_with('{') }).cloned().unwrap_or_default();
            v.push((f.clone(), i + 1, above));
        }
    }
    v
}

/// The test looks at the right place: the pin is used (the import and the call), not nowhere.
fn the_pin_is_found() {
    let s = sites();
    assert!(s.len() >= 2, "the pin flag was not found twice (import and call) in crates/cartalith-godot/src: this test reads the wrong place, or the pin moved: {s:?}");
}

/// Every use of the pin is under an `if` that excludes the editor.
///
/// Protects: the editor's hot-reload (FX-17 section 3). Red by: taking `&& !...is_editor_hint()` out of the `if`, or its `!`.
#[test]
fn the_library_is_pinned_only_outside_the_editor() {
    the_pin_is_found();
    for (file, line, above) in sites() {
        assert!(guards_editor(&above), "{file}:{line} uses the pin flag under `{}`, which does not exclude the editor with `!Engine::singleton().is_editor_hint()`", above.trim());
    }
}
