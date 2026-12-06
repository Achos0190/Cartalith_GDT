"""Ruling JF Rust mutants: exact-literal replace (occurs once), BUILD_ERROR separate from SURVIVED, restore in finally."""
import subprocess, os, sys
ROOT = "C:/cw/jf_wt/cartalith-native"
P = ROOT + "/crates/cartalith-godot/src/params.rs"
B = ROOT + "/crates/cartalith-godot/src/bank_site.rs"
PM = ["--test", "params_mapping"]
LIB = ["--lib", "offer_key_suffix"]
MUTANTS = [
    ("rule-row filter dropped", P, "(matches!(v, Value::Bool(_)) || NUMERIC_RULES.contains(&k)) && saved_without(state, k)", "saved_without(state, k)", PM),
    ("absence negated", P, "NUMERIC_RULES.contains(&k)) && saved_without(state, k)", "NUMERIC_RULES.contains(&k)) && !saved_without(state, k)", PM),
    ("absent list ignored", P, ".filter(|&&(k, v)| absent.contains(&k) && get(p, k) == Some(v) && get(&app, k) != Some(v))", ".filter(|&&(k, v)| get(p, k) == Some(v) && get(&app, k) != Some(v))", PM),
    ("live value ignored", P, ".filter(|&&(k, v)| absent.contains(&k) && get(p, k) == Some(v) && get(&app, k) != Some(v))", ".filter(|&&(k, v)| absent.contains(&k) && get(&app, k) != Some(v))", PM),
    ("default-differs ignored", P, ".filter(|&&(k, v)| absent.contains(&k) && get(p, k) == Some(v) && get(&app, k) != Some(v))", ".filter(|&&(k, v)| absent.contains(&k) && get(p, k) == Some(v))", PM),
    ("jf suffix empty", B, '        "-jf"\n', '        ""\n', LIB),
    ("bank branch never", B, '    } else if rules.contains(&"civ.bank_sites") {', '    } else if false {', LIB),
]
env = dict(os.environ, CARGO_TARGET_DIR="C:/cw/jf_target")
for name, f, a, b, args in MUTANTS:
    src = open(f, encoding="utf-8", newline="").read()
    assert src.count(a) == 1, (name, src.count(a))
    try:
        open(f, "w", encoding="utf-8", newline="").write(src.replace(a, b))
        r = subprocess.run(["cargo", "test", "-p", "cartalith-godot", "-j", "4", *args], cwd=ROOT, env=env, capture_output=True, text=True, encoding="utf-8", errors="replace")
        out = r.stdout + r.stderr
        if "error[" in out or "could not compile" in out:
            v = "BUILD_ERROR"
        elif "test result: FAILED" in out or " FAILED" in out:
            v = "KILLED"
        else:
            v = "SURVIVED"
        print(f"{v:12} {name}", flush=True)
    finally:
        open(f, "w", encoding="utf-8", newline="").write(src)
