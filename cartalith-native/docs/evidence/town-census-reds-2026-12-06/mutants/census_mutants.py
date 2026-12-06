"""Census-graded mutants of the adapter's wall rules and the generator branch (urban_water_cuts).
Each: apply an exact literal edit, build the DLL, copy it to C:/cw/census_mut_root, run the census on the worlds that
grade it, restore the file in finally. python -I census_mutants.py"""
import subprocess, os, shutil, pathlib
ROOT = "C:/cw/wt_census/cartalith-native"
C = ROOT + "/crates/cartalith-civ/src/urban_adapter.rs"
G = ROOT + "/crates/cartalith-urban/src/generate.rs"
GOD = "C:/Users/<user>/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
MR = pathlib.Path("C:/cw/census_mut_root")
OUT = pathlib.Path("C:/cw/census_runs/mut")
M = [
 ("A1 no routing round the drawn river", C, "        if ctx.water_cuts\n            && let Some(r) = cartalith_urban::wallhug::ring_round_water", "        if false\n            && let Some(r) = cartalith_urban::wallhug::ring_round_water", ["owner", "2048"]),
 ("A2 no water gate on a crossing run", C, "        if ctx.water_cuts\n            && let Some(ring) = t.wall.ring.as_deref()", "        if false\n            && let Some(ring) = t.wall.ring.as_deref()", ["owner", "2048"]),
 ("G1 market piece not kept in the app", G, "if opts.bank_sites && opts.water_cuts {", "if false {", ["2048", "384a"]),
]
RUNS = {
 "owner": ["--seeds", "532187", "--gw", "2048", "--gh", "1311", "--params", "C:/cw/owner_repro/seed532187_params.txt", "--cell", "1478,1159", "--cell-min-housed", "90", "--max-quartered", "0", "--rows"],
 "2048": ["--seeds", "483920", "--gw", "2048", "--gh", "1536", "--max-quartered", "2", "--rows"],
 "384a": ["--seeds", "483920,83744", "--max-quartered", "6", "--rows"],
}
env = dict(os.environ, CARGO_TARGET_DIR="C:/cw/target_census")
genv = dict(os.environ, APPDATA="C:/cw/census_appdata", LOCALAPPDATA="C:/cw/census_appdata", CARTALITH_CONFIG_PATH="C:/cw/census_appdata/cfg.ini")
if not MR.exists():
    shutil.copytree("C:/cw/census_root/godot-project", MR / "godot-project")
    (MR / "target/debug").mkdir(parents=True)
    p = MR / "godot-project/project.godot"; p.write_text(p.read_text(encoding="utf-8").replace('config/name="CartalithCensusScratch"', 'config/name="CartalithCensusMutants"'), encoding="utf-8")
for name, f, old, new, runs in M:
    src = open(f, encoding="utf-8").read()
    assert src.count(old) == 1, (name, src.count(old))
    try:
        open(f, "w", encoding="utf-8", newline="").write(src.replace(old, new))
        b = subprocess.run(["cargo", "build", "-j", "4", "-p", "cartalith-godot"], cwd=ROOT, env=env, capture_output=True, text=True)
        if b.returncode != 0:
            print(name, "BUILD_ERROR", flush=True); continue
        shutil.copy("C:/cw/target_census/debug/cartalith_godot.dll", MR / "target/debug/cartalith_godot.dll")
        tag = name.split()[0]
        for r in runs:
            o = OUT / f"{tag}_{r}.txt"
            with open(o, "w", encoding="utf-8") as fh:
                rc = subprocess.run([GOD, "--headless", "--path", ".", "--script", "res://_towncensus_probe.gd", "--"] + RUNS[r], cwd=MR / "godot-project", env=genv, stdout=fh, stderr=subprocess.STDOUT).returncode
            fails = [l.strip()[:200] for l in open(o, encoding="utf-8", errors="replace") if "FAIL" in l]
            print(name, r, "exit", rc, fails, flush=True)
    finally:
        open(f, "w", encoding="utf-8", newline="").write(src)
b = subprocess.run(["cargo", "build", "-j", "4", "-p", "cartalith-godot"], cwd=ROOT, env=env, capture_output=True, text=True)
print("restored build", b.returncode)
