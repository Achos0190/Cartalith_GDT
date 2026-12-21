"""Verifier's own mutants of `slope_away` (section 18), each alone: exact literal, asserted to occur once, restored in
`finally`. py -I vmut18.py <worktree>/cartalith-native  (CARGO_TARGET_DIR from the environment)."""
import subprocess, sys, pathlib
root = pathlib.Path(sys.argv[1]); p = root / "crates/cartalith-terrain/src/belt/dissect.rs"
M = [
 ("equal-d neighbours read", ".filter(|&k| d[k] < d[j])", ".filter(|&k| d[k] <= d[j])"),
 ("no sort (index order)", "    past.sort_by(|&a, &b| d[a].total_cmp(&d[b]).then(a.cmp(&b)));\n", "\n"),
 ("outermost first", "d[a].total_cmp(&d[b])", "d[b].total_cmp(&d[a])"),
 ("non-ground cells carried", ".filter(|&i| free[i] && d[i] > 0.0", ".filter(|&i| d[i] > 0.0"),
 ("cap read at the neighbour", "(FADE_KM - d[j])", "(FADE_KM - d[k])"),
 ("pass stops at 10 km", "d[i] < FADE_KM).collect()", "d[i] < 0.5 * FADE_KM).collect()"),
 ("floored at the floor, not min(input, floor)", ".max(s[j].min(inp.floor))", ".max(inp.floor)"),
 ("let-down 40 m/km", "const LET_DOWN_M_PER_KM: f64 = 30.0;", "const LET_DOWN_M_PER_KM: f64 = 40.0;"),
 ("let-down 20 m/km", "const LET_DOWN_M_PER_KM: f64 = 30.0;", "const LET_DOWN_M_PER_KM: f64 = 20.0;"),
]
src = p.read_text(encoding="utf-8")
only = sys.argv[2:]
for name, a, b in M:
    if only and name not in only:
        continue
    assert src.count(a) == 1, (name, src.count(a))
    try:
        p.write_text(src.replace(a, b), encoding="utf-8", newline="")
        r = subprocess.run(["cargo", "test", "-q", "-p", "cartalith-terrain", "--lib", "belt::dissect"], cwd=root, capture_output=True, text=True)
        out = r.stdout + r.stderr
        fails = [l.strip() for l in out.splitlines() if l.strip().startswith("---- ") or "test result" in l]
        print(f"{'RED ' if r.returncode else 'SURVIVED'} {name}: {' | '.join(fails)[:400]}", flush=True)
    finally:
        p.write_text(src, encoding="utf-8", newline="")
assert p.read_text(encoding="utf-8") == src
print("restored")
