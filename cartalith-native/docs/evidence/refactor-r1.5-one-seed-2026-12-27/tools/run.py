"""run.py TAG SCENE_OR_SCRIPT [--windowed WxH] [--proj P] -- probe args. One Godot run: fresh APPDATA, bounded, window lock only when
windowed; stops only the process tree it started. Log in logs/TAG.log."""
import os, pathlib, shutil, subprocess, sys, time
V = pathlib.Path("C:/cw/os_s"); G = "C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe"; L = pathlib.Path("C:/cw/.win_lock")
a = sys.argv[1:]; i = a.index("--") if "--" in a else len(a); head, extra = a[:i], a[i + 1:]
tag, scene = head[:2]
win = head[head.index("--windowed") + 1] if "--windowed" in head else None
proj = head[head.index("--proj") + 1] if "--proj" in head else str(V / "godot-project")
ad = V / "ad" / tag; shutil.rmtree(ad, ignore_errors=True); (ad / "a").mkdir(parents=True); (ad / "l").mkdir()
env = dict(os.environ, APPDATA=str(ad / "a"), LOCALAPPDATA=str(ad / "l"), CARTALITH_CONFIG_PATH=str(ad / "s.cfg"))
env.setdefault("RAYON_NUM_THREADS", "3")
cmd = [G, "--path", proj] + ([] if win else ["--headless"]) + (["--script", scene] if scene.endswith(".gd") else [scene]) + (["--resolution", win] if win else []) + (["--"] + extra if extra else [])
t0 = time.time(); locked = False; mine = L / "owner_os_seed"
while win:
    try:
        L.mkdir(); locked = True; mine.write_text(str(os.getpid())); break
    except FileExistsError:
        if time.time() - t0 > 3000: print("LOCK BUSY", [p.name for p in L.iterdir()]); sys.exit(9)
        time.sleep(4)
t0 = time.time()
try:
    with open(V / "logs" / (tag + ".log"), "wb") as f:
        p = subprocess.Popen(cmd, stdout=f, stderr=subprocess.STDOUT, env=env)
        try: rc = p.wait(int(os.environ.get("RUN_TIMEOUT", "500")))
        except subprocess.TimeoutExpired:
            subprocess.run(["taskkill", "/T", "/F", "/PID", str(p.pid)], capture_output=True); rc = "TIMEOUT"
finally:
    if locked: mine.unlink(); L.rmdir()
t = (V / "logs" / (tag + ".log")).read_text("utf-8", "replace").splitlines()
print(tag, "exit", rc, "%.0fs" % (time.time() - t0), "| FAIL", sum("FAIL" in x for x in t), "| SCRIPT ERROR", sum("SCRIPT ERROR" in x for x in t), "|", [x for x in t if "RESULT" in x][-1:])
print("\n".join(x[:400] for x in t if "FAIL" in x or "SCRIPT ERROR" in x)[:int(os.environ.get("SHOW", "1500"))])
