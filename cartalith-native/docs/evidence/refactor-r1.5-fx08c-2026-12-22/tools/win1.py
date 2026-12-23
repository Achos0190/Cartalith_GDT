"""One probe scene on this lane's project copy: windowed under the shared lock (`none` = headless, for logic only), its log to stdout.
usage: win1.py <scene or script.gd> <desktop|tablet|phone|phone393|none> <tag> [args]   env F8C_PROJ: another project copy"""
import os, pathlib, shutil, subprocess, sys
sys.path.insert(0, "C:/cw/fx08c/cartalith-native/tools"); import run_probe as r
def take(owner):
    # `run_probe.take_lock` with a shorter wait: at its 5 s a waiter never gets in between the runs of another lane's queue.
    import time
    while True:
        try: r.LOCK.mkdir(); (r.LOCK / "owner").write_text(owner); return
        except (FileExistsError, PermissionError): time.sleep(0.3)
r.take_lock = take
if sys.argv[1] == "run_probe":   # run_probe <probe> <form> <project copy> <out root>: that runner's own run
    r.PROJ, r.BASE, r.SCRATCH = sys.argv[4], pathlib.Path(sys.argv[5]), pathlib.Path("C:/cw/f8c_scr/gui_app"); r.run(sys.argv[2], sys.argv[3], "", 900); sys.exit()
n, form, tag, *extra = sys.argv[1:]
F = {"desktop": ["--vp", "1600x900"], "tablet": ["--vp", "1280x800", "--force-touch"], "phone": ["--vp", "1080x2340", "--density", "2.8125", "--force-touch"], "phone393": ["--vp", "393x852", "--force-touch"], "land": ["--vp", "852x393", "--force-touch"], "tab1000": ["--vp", "1000x700", "--force-touch"]}
head = form.startswith("none"); F = F[form[5:] or "desktop"] if head else F[form]
P = os.environ.get("F8C_PROJ", "C:/cw/f8c_run/cartalith-native/godot-project")
S = pathlib.Path("C:/cw/f8c_scr/runs") / f"{n}_{form}_{tag}".replace(":", "-"); shutil.rmtree(S, ignore_errors=True); (S / "appdata").mkdir(parents=True)
a = str(S / "appdata"); env = dict(os.environ, RAYON_NUM_THREADS="3", APPDATA=a, LOCALAPPDATA=a, TEMP=a, TMP=a, CARTALITH_CONFIG_PATH=a + "/cfg")
own = f"f8c-{n}-{form}-{os.getpid()}"
if not head: r.take_lock(own)
try:
    with open(S / "run.log", "wb") as f:
        p = subprocess.Popen([r.GODOT, *(["--headless"] if head else ["--resolution", "1600x900"]), "--path", P, *(["--script", n] if n.endswith(".gd") else [f"res://{n}.tscn"]), "--", *F, *[x.replace("@OUT", str(S)) for x in extra]], stdout=f, stderr=subprocess.STDOUT, env=env)
        try: rc = p.wait(timeout=12)
        except subprocess.TimeoutExpired:   # a scene whose script does not parse never ends, and would hold the lock
            if b"Parse Error" in (S / "run.log").read_bytes(): subprocess.run(["taskkill", "/PID", str(p.pid), "/T", "/F"], capture_output=True)
        try: rc = p.wait(timeout=950)
        except subprocess.TimeoutExpired: subprocess.run(["taskkill", "/PID", str(p.pid), "/T", "/F"], capture_output=True); rc = "TIMEOUT"
finally:
    if not head: r.release_lock(own)
print((S / "run.log").read_text(encoding="utf-8", errors="replace").encode("ascii", "replace").decode()); print("exit", rc)
