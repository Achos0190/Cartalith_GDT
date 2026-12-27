"""mut_j.py: named mutants of the joined tree. Each builds the library into the shared target, runs the keep probe and its gate; restores in finally."""
import os, subprocess, shutil
X = "C:/cw/exitc/cartalith-native/"; C = X + "crates/cartalith-godot/src/"
M = [("typed_flag_lost_by_a_regenerate", C + "regen_bridge.rs", "self.world_name_typed = k.world_name.1;", "self.world_name_typed = false;"),
     ("waiting_provinces_not_saved", C + "project_bridge.rs", "away_provinces: civ.places.away.provinces.clone(),", "away_provinces: Vec::new(),")]
env = dict(os.environ, CARGO_TARGET_DIR="C:/cw/exitc-target", PYTHONIOENCODING="utf-8", REGEN_KEEP_OUT="C:/cw/os_s/rk/m_keep")
B = "C:/Program Files/Git/bin/bash.exe"
def go(name):
    if subprocess.run("cargo build -q -p cartalith-godot -j 3", shell=True, cwd=X, env=env, capture_output=True).returncode: return print(name, "BUILD_ERROR")
    shutil.copy("C:/cw/exitc-target/debug/cartalith_godot.dll", "C:/cw/os_s/j/target/debug/")
    p = subprocess.run([B, "rk.sh", "m_keep", "C:/cw/os_s/j/godot-project"], cwd="C:/cw/os_s", env=env, capture_output=True, text=True, encoding="utf-8").stdout
    g = subprocess.run("cargo test -q -p cartalith-godot -j 3 --test regen_keep_gate -- --ignored", shell=True, cwd=X, env=env, capture_output=True, text=True, encoding="utf-8", errors="replace")
    t = g.stdout + g.stderr; red = [l.strip() for l in t.splitlines() if l.strip().endswith("--- FAILED") or l.startswith("    ") and "_" in l and " " not in l.strip()]
    r = [l for l in t.splitlines() if "test result" in l]
    print(name, "|", p.split("\n")[0], "|", r[-1:] , sorted(set(red)), flush=True)
for name, path, a, b in M:
    s = open(path, encoding="utf-8", newline="").read(); assert s.count(a) == 1, name
    try:
        open(path, "w", encoding="utf-8", newline="").write(s.replace(a, b)); go(name)
    finally:
        open(path, "w", encoding="utf-8", newline="").write(s)
go("control, restored")
