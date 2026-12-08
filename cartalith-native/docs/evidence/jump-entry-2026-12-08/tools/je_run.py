"""Jump-entry route probe runner (2026-12-08). argv: tag root [mutant_old mutant_new]
Builds the scratch shell (fennara_drive.scratch_shell), applies an exact-literal mutant to its viewport_host.gd if given
(occurs once, else BUILD_ERROR), then drives tools/jump_entry_drive.gd on desktop with JE_OUT=C:/cw/je_frames/<tag>."""
import sys, os, pathlib
sys.path.insert(0, "C:/cw/jumpentry_wt/cartalith-native/tools")
import fennara_drive as fd
G = "C:/Users/Vincent/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
DLL = "C:/cw/jumpentry_wt/cartalith-native/target/debug/cartalith_godot.dll"
tag, root = sys.argv[1], sys.argv[2]
proj = fd.scratch_shell(DLL, root)
vh = proj / "shell" / "viewport_host.gd"
src = pathlib.Path("C:/cw/jumpentry_wt/cartalith-native/godot-project/shell/viewport_host.gd").read_text(encoding="utf-8")
if len(sys.argv) > 4:
    old, new = sys.argv[3], sys.argv[4]
    if src.count(old) != 1:
        print("BUILD_ERROR mutant literal occurs", src.count(old)); sys.exit(3)
    src = src.replace(old, new)
vh.write_text(src, encoding="utf-8", newline="\n")
os.environ["JE_OUT"] = f"C:/cw/je_frames/{tag}"
import time
env = {"APPDATA": f"{root}/appdata", "LOCALAPPDATA": f"{root}/localappdata", "CARTALITH_CONFIG_PATH": f"{root}/appdata/cartalith_settings.cfg"}
lock = pathlib.Path("C:/cw/.win_lock")
while True:   # fast poll (0.2 s): the lock is shared with other lanes' short runs
    try:
        lock.mkdir(); break
    except FileExistsError:
        time.sleep(0.2)
(lock / "owner").write_text(f"je_run.py pid {os.getpid()} root {root} tag {tag} {time.ctime()}")
try:
    st, lines = fd.drive(G, proj, "res://tools/jump_entry_drive.gd", "res://shell/app.tscn", fd.FORMS["desktop"], 1200, env, f"C:/cw/je_art/{tag}")
finally:
    (lock / "owner").unlink(missing_ok=True); lock.rmdir()
print(st.get("status"), st.get("error", ""))
print(*lines, sep="\n")
sys.exit(1 if any(l.startswith("FAIL") for l in lines) or st.get("status") != "completed" else 0)
