# Named literal mutants for Ruling IY item 1 (B-FK1 at 54 m). Exact-once replace, restore in finally, BUILD_ERROR vs SURVIVED apart.
import subprocess, os, sys, pathlib
F = pathlib.Path("C:/cw/iy_wt/cartalith-native/crates/cartalith-godot/src/town_river_census.rs")
ENV = dict(os.environ, CARGO_TARGET_DIR="C:/cw/iy_target")
CWD = "C:/cw/iy_wt/cartalith-native"
orig = F.read_bytes()
def run(cmd, env=None):
    return subprocess.run(cmd, cwd=CWD, env=dict(ENV, **(env or {})), capture_output=True, text=True)
def mutate(old, new):
    t = orig.decode("utf-8")
    assert t.count(old) == 1, old
    F.write_bytes(t.replace(old, new).encode("utf-8"))
try:
    # M1: the bar back at 23 m: the pinned literal must go red.
    mutate("pub const FK1_REACH_M: f64 = 54.0;", "pub const FK1_REACH_M: f64 = 23.0;")
    r = run(["cargo", "test", "-j", "4", "-p", "cartalith-godot", "--lib", "b_fk1_is_restated"])
    print("M1 bar 54 -> 23:", "BUILD_ERROR" if "could not compile" in r.stderr else ("KILLED" if r.returncode != 0 else "SURVIVED"))
    # M2: the census compares against nothing (every harbour 'over'): the printed count must move off 2.
    F.write_bytes(orig)
    mutate("ix_landing_over += usize::from(fk1_gap > cs0::FK1_REACH_M);", "ix_landing_over += usize::from(fk1_gap > 0.0);")
    r = run(["cargo", "test", "-j", "4", "--release", "-p", "cartalith-godot", "--lib", "cs0_hazard_census", "--", "--ignored", "--nocapture", "--test-threads", "1"],
            {"CS0_DUMP": "C:/cw/iy_runs/w483920_2048.jsonl"})
    line = [l for l in r.stdout.splitlines() if l.startswith("CS0 quays")]
    print("M2 census bar -> 0 m:", "BUILD_ERROR" if "could not compile" in r.stderr else ("KILLED: " + line[0][-40:] if line and not line[0].endswith("over 54 m: 2") else "SURVIVED"))
finally:
    F.write_bytes(orig)
print("restored:", F.read_bytes() == orig)
