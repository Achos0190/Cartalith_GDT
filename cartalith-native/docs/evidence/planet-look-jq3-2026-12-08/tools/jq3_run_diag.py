"""JQ3 frame run: planet_look_drive.gd in a scratch shell project, desktop 1600x900, holding C:/cw/.win_lock.
argv: root tag jobs views [cap] [H]   -> JQ3_CAP / JQ3_H env for the DLL (scratch-only overrides of the two constants)"""
import sys, os, pathlib, shutil, time
sys.path.insert(0, "C:/cw/jq3_wt/cartalith-native/tools")
import fennara_drive as fd
root, tag, jobs, views = pathlib.Path(sys.argv[1]), sys.argv[2], sys.argv[3], sys.argv[4]
cap = sys.argv[5] if len(sys.argv) > 5 else ""
hh = sys.argv[6] if len(sys.argv) > 6 else ""
G = "C:/Users/Vincent/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
(root / "godot-project" / "tools").mkdir(exist_ok=True)
shutil.copy("C:/cw/jq3_tools/planet_look_drive_diag.gd.txt", root / "godot-project" / "tools" / "planet_look_drive.gd")
out = pathlib.Path(f"C:/cw/jq3_frames/{tag}")
out.mkdir(parents=True, exist_ok=True)
env = {"APPDATA": str(root / "appdata"), "LOCALAPPDATA": str(root / "localappdata"),
       "CARTALITH_CONFIG_PATH": str(root / "appdata" / "cartalith_settings.cfg"),
       "PL_OUT": str(out), "PL_JOBS": jobs, "PL_ARMS": (sys.argv[7] if len(sys.argv) > 7 else "base"), "PL_GRID": "2048", "PL_STEP": os.environ.get("JQ3_STEP", ""), "PL_VIEWS": views}
if cap: env["JQ3_CAP"] = cap
if hh: env["JQ3_H"] = hh
lock = pathlib.Path("C:/cw/.win_lock")
t0 = time.time()
while True:
    try:
        lock.mkdir(); break
    except FileExistsError:
        time.sleep(1)
print("lock waited", int(time.time() - t0), "s", flush=True)
(lock / "owner").write_text(f"jq3 planet-look frames pid {os.getpid()} root {root} tag {tag} {time.ctime()}")
try:
    st, lines = fd.drive(G, root / "godot-project", "res://tools/planet_look_drive.gd", "res://shell/app.tscn", fd.FORMS["desktop"], 5400, env, f"C:/cw/jq3_art_{tag}")
finally:
    try: (lock / "owner").unlink()
    except OSError: pass
    lock.rmdir()
print(st.get("status"), st.get("error", ""))
print(*lines, sep="\n")
