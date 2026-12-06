"""Named literal mutants for the water_cuts unit tests. python -I unit_mutants.py; restores each file in finally."""
import subprocess, os, sys
ROOT = "C:/cw/wt_census/cartalith-native"
U = ROOT + "/crates/cartalith-urban/src/"
M = [
 ("M1 market piece dropped", U+"cleanup.rs", "    prune_components(g, keep, also_largest);\n}", "    prune_components(g, keep, false);\n}", "a_market_cut_off"),
 ("M2 dry part never kept", U+"cleanup.rs", "    if cuts {\n        let ferried: HashSet", "    if false {\n        let ferried: HashSet", "a_street_cut_by_the_water"),
 ("M3 shoreline bridged", U+"cleanup.rs", '(!cuts || site.kind == "river" || site.kind == "riverthrough") && ', "", "a_bay_town_bridges"),
 ("M4 gate test inverted", U+"wallhug.rs", "g.dist(p) <= WATER_GATE_KEEP_M)) {\n                out.push", "g.dist(p) > WATER_GATE_KEEP_M)) {\n                out.push", "a_wall_run_still_over"),
 ("M5 stub floor 400 m", U+"cleanup.rs", "if to.dist(p) > STUB_MIN_M && to.dist(q) > 1e-6", "if to.dist(p) > 400.0 && to.dist(q) > 1e-6", "a_street_cut_by_the_water"),
]
env = dict(os.environ, CARGO_TARGET_DIR="C:/cw/target_census")
def run(filt):
    r = subprocess.run(["cargo", "test", "-j", "4", "-p", "cartalith-urban", "--lib", "--", filt], cwd=ROOT, env=env, capture_output=True, text=True)
    out = r.stdout + r.stderr
    if "error[" in out or "could not compile" in out: return "BUILD_ERROR"
    return "GREEN" if r.returncode == 0 and "1 passed" in out else "RED"
for name, f, old, new, filt in M:
    print("control", filt, run(filt), flush=True)
    src = open(f, encoding="utf-8").read()
    assert src.count(old) == 1, (name, src.count(old))
    try:
        open(f, "w", encoding="utf-8", newline="").write(src.replace(old, new))
        res = run(filt)
        print(name, "KILLED" if res == "RED" else ("SURVIVED" if res == "GREEN" else res), flush=True)
    finally:
        open(f, "w", encoding="utf-8", newline="").write(src)
