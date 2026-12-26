"""Run the exported app copy under scratch APPDATA + window lock: python -I run2.py <name> <timeout> <exe> [args...] ; prints exit code and DRV lines."""
import os, pathlib, shutil, subprocess, sys, time
ROOT = pathlib.Path("C:/cw/c6b_chk"); LOCK = pathlib.Path("C:/cw/.win_lock")
name, to, exe, rest = sys.argv[1], int(sys.argv[2]), sys.argv[3], sys.argv[4:]
sc = ROOT / "scratch2" / name
shutil.rmtree(sc, ignore_errors=True)
for d in ("appdata", "temp"): (sc / d).mkdir(parents=True)
env = dict(os.environ, APPDATA=str(sc/"appdata"), LOCALAPPDATA=str(sc/"appdata"), TEMP=str(sc/"temp"), TMP=str(sc/"temp"),
           CARTALITH_CONFIG_PATH=str(sc/"appdata"/"cartalith_settings.cfg"))
owner = f"c6b-build-{name}-{os.getpid()}"; mine = False
while True:
    try: LOCK.mkdir(); (LOCK/"owner").write_text(owner); mine = True; break
    except FileExistsError: time.sleep(5)
t0 = time.time(); status = "exit"
try:
    with open(ROOT/"logs"/f"{name}.log", "wb") as lf:
        p = subprocess.Popen([exe] + rest, stdout=lf, stderr=subprocess.STDOUT, env=env, cwd=str(pathlib.Path(exe).parent))
        (ROOT/"logs"/f"{name}.pid").write_text(str(p.pid))
        try: rc = p.wait(timeout=to)
        except subprocess.TimeoutExpired:
            subprocess.run(["taskkill", "/PID", str(p.pid), "/T", "/F"], capture_output=True); rc, status = -9, "TIMEOUT"
finally:
    if mine and (LOCK/"owner").exists() and (LOCK/"owner").read_text() == owner:
        (LOCK/"owner").unlink(); LOCK.rmdir()
print(f"{name}: {status} rc={rc} wall={time.time()-t0:.1f}s")
for l in (ROOT/"logs"/f"{name}.log").read_text(errors="replace").splitlines():
    if l.startswith("DRV") or "ERROR" in l or "SCRIPT" in l: print(l[:300])
