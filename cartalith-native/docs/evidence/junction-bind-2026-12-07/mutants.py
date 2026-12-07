"""Exact-literal mutants for the junction_nearest switch; each graded by the unit test against a green control."""
import subprocess, sys, os
ROOT = "C:/cw/rbw/wt/cartalith-native"
UA = ROOT + "/crates/cartalith-civ/src/urban_adapter.rs"
TEST = "at_a_junction_the_switch_binds_the_run_nearest_the_town"
MUTANTS = [
    ("M1 nearest key ignored", UA, "let near_first = if nearest {", "let near_first = if false {"),
    ("M2 switch not passed to the bind", UA, "um_water_ctx_box_smooth_in(w, px, py, to_sea, wm, hm, drawn, true, nearest);",
     "um_water_ctx_box_smooth_in(w, px, py, to_sea, wm, hm, drawn, true, false);"),
    ("M3 farther run first", UA, "run_dist_cells(a.1, at).total_cmp(&run_dist_cells(b.1, at))",
     "run_dist_cells(b.1, at).total_cmp(&run_dist_cells(a.1, at))"),
]
env = dict(os.environ, CARGO_TARGET_DIR="C:/cw/rbw/target")

def run():
    r = subprocess.run(["cargo", "test", "-j", "4", "-p", "cartalith-civ", "--lib", TEST], cwd=ROOT, env=env, capture_output=True, text=True)
    out = r.stdout + r.stderr
    if "could not compile" in out:
        return "BUILD_ERROR"
    return "GREEN" if "1 passed" in out and r.returncode == 0 else "RED"

print("control:", run())
for name, path, old, new in MUTANTS:
    src = open(path, encoding="utf-8").read()
    assert src.count(old) == 1, name
    try:
        open(path, "w", encoding="utf-8").write(src.replace(old, new))
        res = run()
        print(name, "->", "KILLED" if res == "RED" else ("SURVIVED" if res == "GREEN" else res))
    finally:
        open(path, "w", encoding="utf-8").write(src)
print("restored:", run())
