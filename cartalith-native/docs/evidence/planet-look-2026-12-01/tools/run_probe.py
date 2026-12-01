"""Runs one windowed probe scene in the scratch project under the window lock. argv: root scene [timeout_s] [dll]"""
import sys, os, pathlib, shutil, subprocess, time
root, scene = pathlib.Path(sys.argv[1]), sys.argv[2]
tmo = int(sys.argv[3]) if len(sys.argv) > 3 else 900
if len(sys.argv) > 4:
    shutil.copy(sys.argv[4], root / "target" / "debug" / "cartalith_godot.dll")
G = "C:/Users/Vincent/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
src = pathlib.Path("C:/cw/pl_wt/cartalith-native/godot-project")
proj = root / "godot-project"
for f in (scene + ".gd", scene + ".tscn"):
    shutil.copy(src / f, proj / f)
shutil.copy(src / "shell" / "viewport_host.gd", proj / "shell" / "viewport_host.gd")
env = dict(os.environ, APPDATA=str(root / "appdata"), LOCALAPPDATA=str(root / "localappdata"), CARTALITH_CONFIG_PATH=str(root / "appdata" / "cartalith_settings.cfg"))
lock = pathlib.Path("C:/cw/.win_lock")
while True:
    try:
        lock.mkdir(); break
    except FileExistsError:
        time.sleep(5)
(lock / "owner").write_text(f"planet-look probe pid {os.getpid()} {scene} {time.ctime()}")
try:
    r = subprocess.run([G, "--path", str(proj), "--resolution", "1600x900", "--rendering-driver", "opengl3", f"res://{scene}.tscn"], capture_output=True, text=True, env=env, timeout=tmo)
    print((r.stdout + r.stderr)[-4000:])
    print("rc", r.returncode)
except subprocess.TimeoutExpired as e:
    print("TIMEOUT", (e.stdout or b"")[-2000:])
finally:
    try: (lock / "owner").unlink()
    except OSError: pass
    lock.rmdir()
