"""Runs planet_look_drive.gd in a scratch project (desktop 1600x900), holding C:/cw/.win_lock with an owner file.
argv: root tag jobs arms [timeout_s]"""
import sys, os, pathlib, shutil, time
sys.path.insert(0, "C:/cw/pl_wt/cartalith-native/tools")
import fennara_drive as fd
root, tag, jobs, arms = pathlib.Path(sys.argv[1]), sys.argv[2], sys.argv[3], sys.argv[4]
tmo = int(sys.argv[5]) if len(sys.argv) > 5 else 5400
G = "C:/Users/Vincent/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
(root / "godot-project" / "tools").mkdir(exist_ok=True)
shutil.copy("C:/cw/pl_wt/cartalith-native/docs/evidence/planet-look-2026-11-30/tools/planet_look_drive.gd.txt", root / "godot-project" / "tools" / "planet_look_drive.gd")
for _i in range(30):
    try:
        shutil.copy(os.environ["PL_DLL"], root / "target" / "debug" / "cartalith_godot.dll"); break
    except PermissionError:
        time.sleep(5)
out = pathlib.Path(f"C:/cw/pl_frames2/{tag}")
out.mkdir(parents=True, exist_ok=True)
env = {"APPDATA": str(root / "appdata"), "LOCALAPPDATA": str(root / "localappdata"),
       "CARTALITH_CONFIG_PATH": str(root / "appdata" / "cartalith_settings.cfg"),
       "PL_OUT": str(out), "PL_JOBS": jobs, "PL_ARMS": arms, "PL_GRID": "2048", "PL_VIEWS": sys.argv[6] if len(sys.argv) > 6 else ""}
lock = pathlib.Path("C:/cw/.win_lock")
while True:
    try:
        lock.mkdir(); break
    except FileExistsError:
        time.sleep(5)
(lock / "owner").write_text(f"planet-look lane pid {os.getpid()} root {root} tag {tag} {time.ctime()}")
try:
    st, lines = fd.drive(G, root / "godot-project", "res://tools/planet_look_drive.gd", "res://shell/app.tscn", fd.FORMS["desktop"], tmo, env, f"C:/cw/pl_art_{tag}")
finally:
    try: (lock / "owner").unlink()
    except OSError: pass
    lock.rmdir()
print(st.get("status"), st.get("error", ""))
print(*lines, sep="\n")
