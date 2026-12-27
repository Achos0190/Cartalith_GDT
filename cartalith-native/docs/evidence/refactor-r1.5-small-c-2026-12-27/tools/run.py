"""run.py TAG SCENE WxH|- [--headless] [--nolock] -- probe args. One Godot run in C:/cw/fx08c_s with a fresh APPDATA; window lock per windowed run; kills only its own tree."""
import os, pathlib, shutil, subprocess, sys, time
S = pathlib.Path("C:/cw/fx08c_s"); G = "C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe"; L = pathlib.Path("C:/cw/.win_lock")
a = sys.argv[1:]; i = a.index("--") if "--" in a else len(a); head, extra = a[:i], a[i + 1:]
tag, scene, res = head[:3]; headless = "--headless" in head
ad = S / "ad" / tag
if os.environ.get("KEEP_AD") is None: shutil.rmtree(ad, ignore_errors=True)
(ad / "a").mkdir(parents=True, exist_ok=True); (ad / "l").mkdir(exist_ok=True)
env = dict(os.environ, APPDATA=str(ad / "a"), LOCALAPPDATA=str(ad / "l"), CARTALITH_CONFIG_PATH=str(ad / "s.cfg"), RAYON_NUM_THREADS="3")
if os.environ.get("NO_CFG"): del env["CARTALITH_CONFIG_PATH"]  # probes that read user://cartalith_settings.cfg itself; APPDATA is still the fresh one
cmd = [G, "--path", str(S / "godot-project")] + (["--headless"] if headless else []) + ([scene] if scene != "-" else []) + ([] if res == "-" else ["--resolution", res]) + (["--"] + extra if extra else [])
locked = False
if not headless:
    t0 = time.time()
    while True:
        try: L.mkdir(); (L / "owner_fx08c").write_text(str(os.getpid())); locked = True; break
        except FileExistsError:
            if time.time() - t0 > 480: print("LOCK BUSY", [p.name for p in L.iterdir()]); sys.exit(9)
            time.sleep(5)
try:
    with open(S / "logs" / (tag + ".log"), "wb") as f:
        p = subprocess.Popen(cmd, stdout=f, stderr=subprocess.STDOUT, env=env)
        try: rc = p.wait(int(os.environ.get("RUN_TIMEOUT", "420")))
        except subprocess.TimeoutExpired: subprocess.run(["taskkill", "/T", "/F", "/PID", str(p.pid)], capture_output=True); rc = "TIMEOUT"
finally:
    if locked: (L / "owner_fx08c").unlink(); L.rmdir()
t = (S / "logs" / (tag + ".log")).read_text("utf-8", "replace").splitlines()
bad = [x for x in t if "FAIL" in x or "SCRIPT ERROR" in x or "Parse Error" in x or "ABORT" in x]
print(tag, "exit", rc, "| PASS", sum("PASS" in x for x in t), "FAIL", sum("FAIL " in x for x in t), "|", [x for x in t if x.startswith("RESULT")][-2:])
print("\n".join(x[:400] for x in bad[:25]))
