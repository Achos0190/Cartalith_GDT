"""Verifier's own named mutants of 81b2c2c3 (not the author's list). Each literal replaced alone (must occur once),
`cargo test -q -p cartalith-terrain --lib belt::dissect` run, file restored in `finally`.
py -I vmut2.py <worktree>/cartalith-native   (CARGO_TARGET_DIR set)"""
import os, subprocess, sys

root = sys.argv[1]
p = f"{root}/crates/cartalith-terrain/src/belt/dissect.rs"
M = [
    ("V1 product as min", "map(|(a, b)| a * b)", "map(|(a, b)| a.min(*b))"),
    ("V2 sea rim carved by edges", "|| w[i] <= 0.0 || s[i] < inp.sea {", "|| w[i] <= 0.0 {"),
    ("V3 inward row as own (top/bottom rows held)", "inward(y, gh));", "y);"),
    ("V4 rim's own cut not returned", "out[i] = (s[i] - v) as f32;", "out[i] = 0.0;"),
    ("V5 top row not open to creep", "let open = |j: usize| (j / gw == 0 || j / gw + 1 == gh ||", "let open = |j: usize| (j / gw + 1 == gh ||"),
    ("V6 ground threshold share > 0.3 (hard step inside the fall)", "!edge && f64::from(field[i]) >= inp.sea && fade[i] > 0.0", "!edge && f64::from(field[i]) >= inp.sea && fade[i] > 0.3"),
    ("V7 edge floored at the floor, not min(input, floor) (raises)", ".max(s[i].min(inp.floor));", ".max(inp.floor);"),
    ("V9 toe fall span doubled", "1.0 - smoothstep(0.0, FADE_KM, (dx * dx + dy * dy).sqrt() * c)", "1.0 - smoothstep(0.0, 2.0 * FADE_KM, (dx * dx + dy * dy).sqrt() * c)"),
    ("V10 open rim reads sea-level instead of own cell", "else if open(j) { h[i] }", "else if open(j) { inp.sea.max(h[j].min(h[i])) }"),
]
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
