"""LM-1/LM-2 Rust mutants: exact literal replace (must occur once), BUILD_ERROR separate from SURVIVED, restore in finally."""
import subprocess, sys, os, hashlib
ROOT = r"C:/cw/lm_wt/cartalith-native"
LB = ROOT + "/crates/cartalith-godot/src/label_bridge.rs"
PB = ROOT + "/crates/cartalith-godot/src/project_bridge.rs"
M = [
 ("water-is-river", LB, "LabelClass::Water => LabelKind::Lake,", "LabelClass::Water => LabelKind::River,", "manager_tests"),
 ("no-range-guard", LB, "LabelClass::Landmark if ranges.iter().any(|(a, _)| *a == (x, y)) => LabelKind::Range,", "LabelClass::Landmark if false => LabelKind::Range,", "manager_tests"),
 ("no-merge", LB, "            if seen.insert(key.clone()) {\n                out.push(ManagerRow { key, kind: LabelKind::Settlement", "            if { seen.insert(key.clone()); true } {\n                out.push(ManagerRow { key, kind: LabelKind::Settlement", "manager_tests"),
 ("no-line-rule", LB, "Some(l) if !l.is_empty() => l,", "Some(l) if l.is_empty() => l,", "manager_tests"),
 ("no-province-rule", LB, "&& let Some(f) = province.filter(|f| *f > 0)", "&& let Some(f) = None::<i32>", "manager_tests"),
 ("render-hidden", LB, ".filter(|lb| !lb.hidden).map(|lb| (None, lb, false))", ".map(|lb| (None, lb, false))", "manager_tests"),
 ("pick-hidden", LB, ".filter(|&i| !self.labels[i].hidden)", ".filter(|&i| true || !self.labels[i].hidden)", "manager_tests"),
 ("reserve-hidden", LB, ".filter(|lb| !lb.name.is_empty() && !lb.hidden)", ".filter(|lb| !lb.name.is_empty())", "manager_tests"),
 ("show-files-override", LB, "} else if (hidden || self.overrides.contains_key(k.as_str()))", "} else if (true || self.overrides.contains_key(k.as_str()))", "manager_tests"),
 ("delete-ascending", LB, "idx.sort_unstable_by(|a, b| b.cmp(a));\n        idx.dedup();\n        let n = idx", "idx.sort_unstable_by(|a, b| a.cmp(b));\n        idx.dedup();\n        let n = idx", "manager_tests"),
 ("dto-always-hidden", PB, '#[serde(default, skip_serializing_if = "std::ops::Not::not")]\n    hidden: bool,\n}\n\n/// `annotations/icons.json`', '#[serde(default)]\n    hidden: bool,\n}\n\n/// `annotations/icons.json`', "a_hidden_hand_label_round_trips"),
]
only = sys.argv[1:]
env = dict(os.environ, CARGO_TARGET_DIR="C:/cw/lm_target")
res = []
for name, path, old, new, filt in M:
    if only and name not in only: continue
    raw = open(path, "rb").read()
    h0 = hashlib.sha256(raw).hexdigest()
    text = raw.decode("utf-8")
    crlf = "\r\n" in text and text.count("\r\n") * 2 > text.count("\n")
    o, n = old, new
    cnt = text.count(o)
    if cnt != 1 and crlf:
        o, n = old.replace("\n", "\r\n"), new.replace("\n", "\r\n"); cnt = text.count(o)
    if cnt != 1:
        res.append((name, "LITERAL_NOT_ONCE(%d)" % cnt)); print(res[-1], flush=True); continue
    try:
        open(path, "wb").write(text.replace(o, n).encode("utf-8"))
        r = subprocess.run(["cargo", "test", "-j", "4", "-p", "cartalith-godot", "--lib", filt], cwd=ROOT, env=env, capture_output=True, text=True, encoding="utf-8", errors="replace")
        out = r.stdout + r.stderr
        if "error[" in out or "could not compile" in out: v = "BUILD_ERROR"
        elif "test result: FAILED" in out or "FAILED" in out: v = "KILLED"
        elif "test result: ok" in out: v = "SURVIVED"
        else: v = "UNKNOWN"
    finally:
        open(path, "wb").write(raw)
    assert hashlib.sha256(open(path, "rb").read()).hexdigest() == h0
    res.append((name, v)); print(res[-1], flush=True)
print("DONE", res)
