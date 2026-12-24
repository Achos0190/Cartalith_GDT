"""Verify lane: Rust mutants of rules_question.rs. Exact literal, occurs once, restored in `finally`, restored file compared
with git. Usage: python -I rust_mut.py   (from anywhere; CARGO_TARGET_DIR=C:/cw/t8-target, -j 3)."""
import subprocess, pathlib, os, sys
ROOT = pathlib.Path("C:/cw/t8/cartalith-native")
F = ROOT / "crates/cartalith-godot/src/rules_question.rs"
MUTANTS = {
 "M1_by_hand_is_asked": ("self.loaded.iter().any(|(l, _)| l == k) && !self.by_hand.contains(k)", "self.loaded.iter().any(|(l, _)| l == k)"),
 "M2_answer_forgets": ("self.kept = boxes.iter().filter(|b| left.iter().any(|l| l == b.id))", "self.kept = boxes.iter().filter(|b| left.iter().any(|l| l == \"nothing\"))"),
 "M3_box_loses_a_rule": ('("borders", &["civ.border_friction"]),', '("borders", &[]),'),
 "M4_write_never_saves_kept": ("if !keys.is_empty() {\n                block.insert(name.to_string(), keys.into());", "if false {\n                block.insert(name.to_string(), keys.into());"),
}
orig_b = F.read_bytes()
orig = orig_b.decode("utf-8")
env = dict(os.environ, CARGO_TARGET_DIR="C:/cw/t8-target")
try:
    for name, (a, b) in MUTANTS.items():
        assert orig.count(a) == 1, (name, orig.count(a))
        F.write_bytes(orig.replace(a, b).encode("utf-8"))
        r = subprocess.run(["cargo", "test", "-p", "cartalith-godot", "--lib", "-j", "3", "rules_question", "--", "-q"], cwd=ROOT, env=env, capture_output=True, text=True)
        out = r.stdout + r.stderr
        res = [l for l in out.splitlines() if l.startswith("test result") or "FAILED" in l or "error[" in l or "panicked" in l]
        verdict = "BUILD_ERROR" if "error[" in out or "could not compile" in out else ("KILLED" if r.returncode != 0 else "SURVIVED")
        print(name, verdict, res[:4], flush=True)
finally:
    F.write_bytes(orig_b)  # bytes, not write_text: on Windows write_text turned LF into CRLF and left the file modified
    d = subprocess.run(["git", "diff", "--stat", "--", str(F)], cwd=ROOT, capture_output=True, text=True).stdout
    print("restored; git diff of file:", repr(d))
