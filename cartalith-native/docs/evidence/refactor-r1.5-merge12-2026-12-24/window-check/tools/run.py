"""Run ONE windowed Godot probe in the c6b worktree under a scratch APPDATA and the shared window lock.
usage: python -I run.py <name> <timeout_s> <godot args incl. scene> [-- user args]
Writes C:/cw/c6b_chk/logs/<name>.log; prints one summary line. Releases only a lock its own acquire created."""
import os, pathlib, shutil, subprocess, sys, time
GODOT = r"C:\Users\Vincent\Godot\4.8-stable\Godot_v4.8-stable_win64_console.exe"
PROJ = r"C:\cw\c6b\cartalith-native\godot-project"
ROOT = pathlib.Path("C:/cw/c6b_chk"); LOCK = pathlib.Path("C:/cw/.win_lock")
name, to, rest = sys.argv[1], int(sys.argv[2]), sys.argv[3:]
headless = "--headless" in rest
scratch = ROOT / "scratch" / name
shutil.rmtree(scratch, ignore_errors=True)
for d in ("appdata", "temp"): (scratch / d).mkdir(parents=True)
(ROOT / "logs").mkdir(exist_ok=True)
env = dict(os.environ, APPDATA=str(scratch/"appdata"), LOCALAPPDATA=str(scratch/"appdata"), TEMP=str(scratch/"temp"),
           TMP=str(scratch/"temp"), CARTALITH_CONFIG_PATH=str(scratch/"appdata"/"cartalith_settings.cfg"))
owner = f"c6b-windowcheck-{name}-{os.getpid()}"
mine = False
if not headless:
    while True:
        try:
            LOCK.mkdir(); (LOCK/"owner").write_text(owner); mine = True; break
        except FileExistsError: time.sleep(5)
t0 = time.time(); status = "exit"
try:
    with open(ROOT/"logs"/f"{name}.log", "wb") as lf:
        p = subprocess.Popen([GODOT, "--path", PROJ] + rest, stdout=lf, stderr=subprocess.STDOUT, env=env, cwd=PROJ)
        (ROOT/"logs"/f"{name}.pid").write_text(str(p.pid))
        try: rc = p.wait(timeout=to)
        except subprocess.TimeoutExpired:
            subprocess.run(["taskkill", "/PID", str(p.pid), "/T", "/F"], capture_output=True); rc, status = -9, "TIMEOUT"
finally:
    if mine and (LOCK/"owner").exists() and (LOCK/"owner").read_text() == owner:
        (LOCK/"owner").unlink(); LOCK.rmdir()
txt = (ROOT/"logs"/f"{name}.log").read_text(errors="replace")
res = [l for l in txt.splitlines() if l.startswith("RESULT")]
se = sum(1 for l in txt.splitlines() if l.lstrip().startswith("SCRIPT ERROR"))
print(f"{name}: {status} rc={rc} wall={time.time()-t0:.0f}s script_errors={se} {res[-1:] }", flush=True)
shutil.rmtree(scratch, ignore_errors=True)
