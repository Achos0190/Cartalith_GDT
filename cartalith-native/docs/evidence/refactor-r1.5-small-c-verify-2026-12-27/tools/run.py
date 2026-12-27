"""run.py ROOT TAG SCENE WxH -- probe args. One windowed Godot run with a fresh APPDATA under C:/cw/fx08c_v,
window lock held for this run only; stops only the process tree it started."""
import os, pathlib, shutil, subprocess, sys, time
V = pathlib.Path("C:/cw/fx08c_v"); G = "C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe"; L = pathlib.Path("C:/cw/.win_lock")
a = sys.argv[1:]; i = a.index("--") if "--" in a else len(a); head, extra = a[:i], a[i + 1:]
root, tag, scene, res = head[:4]
if (V / "skip" / tag).exists(): print(tag, "SKIPPED (time bound)"); sys.exit(0)
ad = V / "ad" / tag; shutil.rmtree(ad, ignore_errors=True); (ad / "a").mkdir(parents=True); (ad / "l").mkdir()
env = dict(os.environ, APPDATA=str(ad / "a"), LOCALAPPDATA=str(ad / "l"), CARTALITH_CONFIG_PATH=str(ad / "s.cfg"), RAYON_NUM_THREADS="3")
if os.environ.get("NO_CFG"): del env["CARTALITH_CONFIG_PATH"]
headless = "--headless" in head
cmd = [G, "--path", root + "/godot-project"] + (["--headless"] if headless else []) + [scene] + ([] if res == "-" else ["--resolution", res]) + (["--"] + extra if extra else [])
t0 = time.time()
locked = False
while not headless:
    try:
        L.mkdir(); locked = True; (L / "owner_fx08c_verify").write_text(str(os.getpid())); break
    except FileExistsError:
        if time.time() - t0 > 3000: print("LOCK BUSY", [p.name for p in L.iterdir()]); sys.exit(9)
        time.sleep(4)
try:
    with open(V / "logs" / (tag + ".log"), "wb") as f:
        p = subprocess.Popen(cmd, stdout=f, stderr=subprocess.STDOUT, env=env)
        print("pid", p.pid, end=" | ")
        try: rc = p.wait(int(os.environ.get("RUN_TIMEOUT", "420")))
        except subprocess.TimeoutExpired:
            subprocess.run(["taskkill", "/T", "/F", "/PID", str(p.pid)], capture_output=True); rc = "TIMEOUT"
finally:
    if locked: (L / "owner_fx08c_verify").unlink(); L.rmdir()
t = (V / "logs" / (tag + ".log")).read_text("utf-8", "replace").splitlines()
bad = [x for x in t if ("FAIL" in x or "SCRIPT ERROR" in x or "Parse Error" in x) and not x.startswith("PASS")]
print(tag, "exit", rc, "%.0fs" % (time.time() - t0), "| PASS", sum("PASS" in x for x in t), "FAIL", sum("FAIL" in x for x in t), "|", [x for x in t if x.startswith("RESULT")][-2:])
print("\n".join(x[:300] for x in bad[:int(os.environ.get("SHOW", "12"))]))
