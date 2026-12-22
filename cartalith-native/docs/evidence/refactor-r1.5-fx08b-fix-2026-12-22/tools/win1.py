"""One windowed probe scene on the lane's copy, prints its log. usage: win1.py <scene name, or script.gd> <desktop|tablet|phone|none> [args]"""
import os, pathlib, shutil, subprocess, sys
sys.path.insert(0, "C:/cw/fx08/cartalith-native/tools"); import run_probe as r
n, form, *extra = sys.argv[1:]
F = {"desktop": ["--vp", "1600x900"], "tablet": ["--vp", "1280x800", "--force-touch"], "phone": ["--vp", "1080x2340", "--density", "2.8125", "--force-touch"], "none": []}[form]
S = pathlib.Path("C:/cw/fx08_scr/w1") / f"{n}_{form}"; shutil.rmtree(S, ignore_errors=True); (S / "appdata").mkdir(parents=True)
a = str(S / "appdata"); env = dict(os.environ, RAYON_NUM_THREADS="3", APPDATA=a, LOCALAPPDATA=a, TEMP=a, TMP=a, CARTALITH_CONFIG_PATH=a + "/cfg")
own = f"fx08-{n}-{form}-{os.getpid()}"; r.take_lock(own)
try:
    with open(S / "run.log", "wb") as f:
        p = subprocess.Popen([r.GODOT, "--path", "C:/cw/fx08_run/cartalith-native/godot-project", "--resolution", "1600x900", *(["--script", n] if n.endswith(".gd") else [f"res://{n}.tscn"]), "--", *F, *extra], stdout=f, stderr=subprocess.STDOUT, env=env)
        try: rc = p.wait(timeout=900)
        except subprocess.TimeoutExpired: subprocess.run(["taskkill", "/PID", str(p.pid), "/T", "/F"], capture_output=True); rc = "TIMEOUT"
finally: r.release_lock(own)
print((S / "run.log").read_text(encoding="utf-8", errors="replace").encode("ascii", "replace").decode()); print("exit", rc)
