"""One run of `_s3v_sf` in either copy. usage: sf.py <base|fix> <tag> <legs> [--headless] [form args]"""
import os, pathlib, shutil, subprocess, sys, time
sys.path.insert(0, "C:/cw/shellc/cartalith-native/tools"); import run_probe as r
which, tag, legs, *x = sys.argv[1:]; head = "--headless" in x; x = [q for q in x if q != "--headless"]
P = {"base": "C:/cw/s3v_run/cartalith-native/godot-project", "fix": "C:/cw/shf_run/fix/godot-project"}[which]
S = pathlib.Path("C:/cw/s3v_scr/sf")/f"{which}_{tag}"; shutil.rmtree(S, ignore_errors=True); (S/"a").mkdir(parents=True)
a = str(S/"a"); env = dict(os.environ, RAYON_NUM_THREADS="3", APPDATA=a, LOCALAPPDATA=a, TEMP=a, TMP=a, CARTALITH_CONFIG_PATH=a+"/cfg")
own = f"s3v-sf-{which}-{tag}-{os.getpid()}"
while not head:
    try: r.LOCK.mkdir(); (r.LOCK/"owner").write_text(own); break
    except FileExistsError: time.sleep(0.4)
try:
    with open(S/"run.log", "wb") as f:
        p = subprocess.Popen([r.GODOT, *(["--headless"] if head else []), "--path", P, "--resolution", "1600x900", "res://_s3v_sf.tscn", "--", "--out", str(S/"out"), "--legs", legs, *x], stdout=f, stderr=subprocess.STDOUT, env=env)
        try: rc = p.wait(timeout=520)
        except subprocess.TimeoutExpired: subprocess.run(["taskkill", "/PID", str(p.pid), "/T", "/F"], capture_output=True); rc = "TIMEOUT"
finally:
    if not head: r.release_lock(own)
print(f"##### {which} {tag} exit {rc}")
for l in (S/"run.log").read_text(encoding="utf-8", errors="replace").splitlines():
    if l.startswith(("SF FAIL", "SF RESULT", "NOTE", "===")) or "SCRIPT ERROR" in l or "Parse Error" in l: print(l[:700].encode("ascii", "replace").decode())
