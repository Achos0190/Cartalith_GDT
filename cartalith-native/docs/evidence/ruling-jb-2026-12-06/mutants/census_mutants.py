"""Ruling JB census-graded mutants: each an exact literal edit (asserted once), a DLL built into C:/cw/target_jb and
copied to C:/cw/jb_mut_root, the census run on the world that grades it, the file restored in `finally`, and the
final build restored at the end.  python -I census_mutants.py"""
import subprocess, os, shutil, pathlib, re
ROOT = "C:/cw/wt_jb/cartalith-native"
TM = ROOT + "/crates/cartalith-godot/src/town_measures.rs"
GN = ROOT + "/crates/cartalith-urban/src/generate.rs"
UA = ROOT + "/crates/cartalith-civ/src/urban_adapter.rs"
GOD = "C:/Users/<user>/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
MR = pathlib.Path("C:/cw/jb_mut_root"); OUT = pathlib.Path("C:/cw/jb_runs/mut")
RUNS = {
 "384": ["--seeds", "912345", "--cell", "21,105", "--rows"],
 "1311": ["--seeds", "912345", "--gw", "2048", "--gh", "1311", "--cell", "406,1091", "--rows"],
}
M = [
 ("C1 street tolerance 0 m", TM, "pub(crate) const STREET_ON_WATERLINE_M: f64 = 1.0;", "pub(crate) const STREET_ON_WATERLINE_M: f64 = 0.0;", "384"),
 ("C2 no far-edge strokes from generate", GN, "opts.water_edges.then_some(opts.drawn_rivers.as_slice())", "opts.water_edges.then_some(opts.drawn_rivers.as_slice()).filter(|_| false)", "384"),
 ("C3 no sea split from generate", GN, "crate::wallhug::wall_off_water(&mut wall_state, &site, opts.water_edges);", "crate::wallhug::wall_off_water(&mut wall_state, &site, false);", "1311"),
 ("C4 islet market rules not withheld", UA, "    let islet = islet_town(ctx);\n", "    let islet = false && islet_town(ctx);\n", "1311"),
]
env = dict(os.environ, CARGO_TARGET_DIR="C:/cw/target_jb")
genv = dict(os.environ, APPDATA="C:/cw/jb_appdata", LOCALAPPDATA="C:/cw/jb_appdata", CARTALITH_CONFIG_PATH="C:/cw/jb_appdata/cfg.ini")
if not MR.exists():
    shutil.copytree("C:/cw/jb_root/godot-project", MR / "godot-project")
    (MR / "target/debug").mkdir(parents=True)
    p = MR / "godot-project/project.godot"; p.write_text(p.read_text(encoding="utf-8").replace('config/name="CartalithJbScratch"', 'config/name="CartalithJbMutants"'), encoding="utf-8")
def census(tag, run):
    o = OUT / f"{tag}_{run}.txt"
    with open(o, "w", encoding="utf-8") as fh:
        rc = subprocess.run([GOD, "--headless", "--path", ".", "--script", "res://_towncensus_probe.gd", "--"] + RUNS[run], cwd=MR / "godot-project", env=genv, stdout=fh, stderr=subprocess.STDOUT).returncode
    lines = [l.rstrip() for l in open(o, encoding="utf-8", errors="replace")]
    return rc, [l[:220] for l in lines if "FAIL" in l], [l[:300] for l in lines if re.search(r"TOWN     on  #(7|116|200|10) ", l)]
def build():
    return subprocess.run(["cargo", "build", "-j", "4", "-p", "cartalith-godot"], cwd=ROOT, env=env, capture_output=True, text=True).returncode
for run in RUNS:
    shutil.copy("C:/cw/jb_root/target/debug/cartalith_godot.dll", MR / "target/debug/cartalith_godot.dll")
    print("control", run, *census("control", run), sep="\n  ", flush=True)
for name, f, old, new, run in M:
    raw = open(f, encoding="utf-8", newline="").read(); s = raw.replace("\r\n", "\n")
    assert s.count(old) == 1, (name, s.count(old))
    try:
        m = s.replace(old, new)
        open(f, "w", encoding="utf-8", newline="").write(m.replace("\n", "\r\n") if "\r\n" in raw else m)
        if build() != 0:
            print(name, "BUILD_ERROR", flush=True); continue
        shutil.copy("C:/cw/target_jb/debug/cartalith_godot.dll", MR / "target/debug/cartalith_godot.dll")
        print(name, *census(name.split()[0], run), sep="\n  ", flush=True)
    finally:
        open(f, "w", encoding="utf-8", newline="").write(raw)
print("restored build", build())
