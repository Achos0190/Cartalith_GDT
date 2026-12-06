"""rivertown.py WORKTREE TARGET OUT: copy WORKTREE's godot-project to C:/cw/jb_bis_root (own config/name, the owner's
untracked .import files and .godot), put TARGET's debug DLL beside it, and run `_rivertown_probe.tscn -- --quick` windowed
at 1600x1000 under a scratch APPDATA. Holds C:/cw/.win_lock (mkdir + owner file) only while Godot runs; never deletes a
lock it did not make. Prints the probe's PASS/FAIL lines."""
import os, pathlib, shutil, subprocess, sys, time
wt, target, out = sys.argv[1], sys.argv[2], sys.argv[3]
G = "C:/Users/<user>/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
R = pathlib.Path("C:/cw/jb_bis_root"); P = R / "godot-project"
SRC = pathlib.Path("C:/Users/<user>/Cartalith_GDT/cartalith-native/godot-project")
if P.exists(): shutil.rmtree(P)
shutil.copytree(pathlib.Path(wt) / "cartalith-native/godot-project", P)
shutil.copytree(SRC / ".godot", P / ".godot")
for f in SRC.rglob("*.import"):
    rel = f.relative_to(SRC)
    if rel.parts[0] == ".godot": continue
    d = P / rel
    if not d.exists(): d.parent.mkdir(parents=True, exist_ok=True); shutil.copy(f, d)
pg = P / "project.godot"; t = pg.read_text(encoding="utf-8")
import re; pg.write_text(re.sub(r'(?m)^config/name=.*$', 'config/name="CartalithJbBisect"', t), encoding="utf-8")
(R / "target/debug").mkdir(parents=True, exist_ok=True)
shutil.copy(pathlib.Path(target) / "debug/cartalith_godot.dll", R / "target/debug/cartalith_godot.dll")
app = R / "appdata"; shutil.rmtree(app, ignore_errors=True); app.mkdir()
env = dict(os.environ, APPDATA=str(app), LOCALAPPDATA=str(app), CARTALITH_CONFIG_PATH=str(app / "cfg.ini"))
pathlib.Path(out).mkdir(parents=True, exist_ok=True)
LOCK = pathlib.Path("C:/cw/.win_lock"); OWNER = LOCK / "owner_jb_bisect.txt"
while True:
    try: LOCK.mkdir(); break
    except FileExistsError: time.sleep(5)
try:
    OWNER.write_text("Ruling JB lane rivertown bisect (worktree %s, scratch C:/cw/jb_bis_root), pid %d, %s\n" % (wt, os.getpid(), time.ctime()))
    with open(pathlib.Path(out) / "log.txt", "w", encoding="utf-8") as fh:
        p = subprocess.Popen([G, "--path", str(P), "--resolution", "1600x1000", "_rivertown_probe.tscn", "--", "--out", out, "--quick"], stdout=fh, stderr=subprocess.STDOUT, env=env, cwd=str(P))
        try: rc = p.wait(1800)
        except subprocess.TimeoutExpired: p.kill(); rc = "watchdog"
finally:
    if OWNER.exists(): OWNER.unlink(); LOCK.rmdir()
print("exit", rc)
for l in open(pathlib.Path(out) / "log.txt", encoding="utf-8", errors="replace"):
    if "PASS" in l or "FAIL" in l or "RESULT" in l: print(l.rstrip()[:260])
