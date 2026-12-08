"""Rust mutants for LM-3..LM-6: each an exact literal replace that occurs once, the named tests run, the file restored in
`finally` byte for byte. BUILD_ERROR is reported apart from SURVIVED. Run from anywhere: python -I rust_mutants.py"""
import os, subprocess, pathlib
ROOT = pathlib.Path("C:/cw/wt_lm36/cartalith-native")
ENV = dict(os.environ, CARGO_TARGET_DIR="C:/cw/t_lm36")
G = "crates/cartalith-godot/src/"
MUTANTS = [
    ("range default loses its capitals (Ruling JL)", G + "label_bridge/style.rs", 'case: Some("upper".into()),', "case: None,", "cartalith-godot", "style"),
    ("an old labels.json writes style:null", G + "project_bridge.rs", '#[serde(default, skip_serializing_if = "Option::is_none")]\r\n    style: Option<label_bridge::style::StyleDoc>,', "#[serde(default)]\r\n    style: Option<label_bridge::style::StyleDoc>,", "cartalith-godot", "label_style_member"),
    ("a class size write does not restamp", G + "label_bridge.rs", "                lb.size = ty[lb.class.index()].size;\r\n            }\r\n        }", "            }\r\n        }", "cartalith-godot", "restamps"),
    ("a generated row's class ink counts as its own colour", G + "label_bridge/style_api.rs", "Some(_) => lb.color.as_deref().is_some_and(|c| c != class.ink),", "Some(_) => lb.color.is_some(),", "cartalith-godot", "class_ink"),
    ("other places repeat a placement", "crates/cartalith-civ/src/labels.rs", "&& !found.contains(&g)", "", "cartalith-civ", "other_places"),
    ("the line offset sign flips", "crates/cartalith-civ/src/labels.rs", "if let Some(g) = placed", "if let Some(g) = placed.map(|g| g.into_iter().map(|mut c| { c.y = 100.0 - c.y; c }).collect::<Vec<_>>())", "cartalith-civ", "positive_offset"),
    ("category under global", G + "label_bridge/style.rs", "let mut s = self.kind_style(kind).over(&self.global);", "let mut s = self.global.over(&self.kind_style(kind));", "cartalith-godot", "each_tier"),
    ("global ignored", G + "label_bridge/style.rs", "let mut s = self.kind_style(kind).over(&self.global);", "let mut s = self.kind_style(kind).over(&LabelStyle::default());", "cartalith-godot", "each_tier"),
    ("own font ignored", G + "label_bridge/style.rs", "font: if own_font { None } else { s.font },", "font: s.font,", "cartalith-godot", "each_tier"),
    ("an unlock leaves its records", G + "label_bridge/style.rs", "self.locks.remove(k);", "let _ = k;", "cartalith-godot", "a_lock_records"),
    ("a non-finite lock point is kept", G + "label_bridge/style.rs", "if p.0.is_finite() && p.1.is_finite() {", "if true {", "cartalith-godot", "a_lock_records"),
    ("prune keeps every lock", G + "label_bridge/style.rs", "self.locks.retain(|k, _| live.contains(k));", "self.locks.retain(|_, _| true);", "cartalith-godot", "a_lock_records"),

]
for name, rel, old, new, crate, filt in MUTANTS[6:]:
    p = ROOT / rel
    raw = p.read_bytes()
    text = raw.decode("utf-8")
    n = text.count(old)
    if n != 1:
        print(f"SKIP  {name}: literal occurs {n} times")
        continue
    try:
        p.write_bytes(text.replace(old, new).encode("utf-8"))
        r = subprocess.run(["cargo", "test", "-p", crate, "--lib", "--", filt], cwd=ROOT, env=ENV, capture_output=True, text=True)
        out = r.stdout + r.stderr
        if "could not compile" in out or "error[" in out:
            verdict = "BUILD_ERROR"
        elif "test result: FAILED" in out or "panicked" in out:
            verdict = "KILLED"
        elif "0 passed" in out and "running 0 tests" in out:
            verdict = "NO_TESTS"
        else:
            verdict = "SURVIVED"
        print(f"{verdict:12} {name}")
    finally:
        p.write_bytes(raw)
