"""Named mutants of the toe and edge fix (2026-12-21): each literal replaced alone (it must occur once), the dissect
tests run, the file restored in `finally`. py -I vtoe_mut.py <worktree>/cartalith-native  (CARGO_TARGET_DIR set)."""
import subprocess, sys
root = sys.argv[1]
p = f"{root}/crates/cartalith-terrain/src/belt/dissect.rs"
M = [
    ("toe: E as D1's gate again", "!edge && f64::from(field[i]) >= inp.sea && fade[i] > 0.0",
     "!edge && f64::from(inp.env_m[i]) > E_TOE_M && f64::from(field[i]) >= inp.sea && fade[i] > 0.0"),
    ("toe: the toe's fall dropped from the share", "map(|(a, b)| a * b)", "map(|(a, _b)| *a)"),
    ("toe: every cell the belt's ground", "fall(inp, |i| f64::from(inp.env_m[i]) > E_TOE_M)", "fall(inp, |i| f64::from(inp.env_m[i]) >= 0.0)"),
    ("edge: edges not called", "    edges(field, &mut out, &s, &free, w, inp);\n", "\n"),
    ("edge: inward column as the cell's own", "if inp.world { x } else { inward(x, gw) }", "x"),
    ("edge: the floor dropped", "(s[i] - f64::from(out[j])).max(s[i].min(inp.floor))", "(s[i] - f64::from(out[j]))"),
    ("edge: a world's side columns as edges", "if inp.world { x } else { inward(x, gw) }", "inward(x, gw)"),
    ("edge: an edge with no share carved", " || w[i] <= 0.0 ||", " ||"),
    ("edge: the creep's open rim dropped", " else if open(j) { h[i] }", ""),
    ("edge: a rim with no share opened", "&& w[j] > 0.0 && h[j] >= inp.sea;", "&& h[j] >= inp.sea;"),
    ("moat: slope_away not called", "    slope_away(&mut h, &s, &free, inp);\n", "\n"),
    ("moat: the let-down cap dropped", ".min(LET_DOWN_M_PER_KM / inp.m_per_unit * (FADE_KM - d[j]))", ""),
    ("moat: the floor dropped", "h[j] = (s[j] - need).max(s[j].min(inp.floor));", "h[j] = s[j] - need;"),
    ("moat: the counter-slope's clamp dropped", "(s[k] - s[j]).max(0.0)", "(s[k] - s[j])"),
    ("moat: 4-neighbours only", "neighbours(j, gw, gh, inp.world)\n            .map(|(k, _)| k)", "neighbours(j, gw, gh, inp.world)\n            .filter(|&(_, diag)| !diag)\n            .map(|(k, _)| k)"),
    ("moat: the cap in field units", "LET_DOWN_M_PER_KM / inp.m_per_unit *", "LET_DOWN_M_PER_KM *"),
    ("edge: a rim under the sea opened", "&& w[j] > 0.0 && h[j] >= inp.sea;", "&& w[j] > 0.0;"),
]
import os
if os.environ.get("ONLY"):
    M = [m for m in M if os.environ["ONLY"] in m[0]]
src = open(p, encoding="utf-8").read()
try:
    for name, a, b in M:
        assert src.count(a) == 1, (name, src.count(a))
        open(p, "w", encoding="utf-8", newline="\n").write(src.replace(a, b))
        r = subprocess.run(["cargo", "test", "-q", "-p", "cartalith-terrain", "--lib", "belt::dissect"], cwd=root, capture_output=True, text=True)
        out = r.stdout + r.stderr
        failed = [l.strip() for l in out.splitlines() if l.strip().endswith("FAILED") and "belt::" in l]
        status = "RED" if r.returncode != 0 else "SURVIVED"
        if "error[" in out:
            status = "BUILD ERROR"
        print(f"{status}: {name}: {sorted(set(failed))}", flush=True)
finally:
    open(p, "w", encoding="utf-8", newline="\n").write(src)
