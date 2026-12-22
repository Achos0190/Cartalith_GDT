"""The neighbours' probes this lane's change could turn red, windowed on the lane's copy. usage: neigh.py <out> [name ...]"""
import os, pathlib, shutil, subprocess, sys, time
sys.path.insert(0, "C:/cw/fx08/cartalith-native/tools")
import run_probe as r
P = "C:/cw/fx08_run/cartalith-native/godot-project"
SH = "@S/shots"
RUNS = {
    "_gf8rock_probe": (["--resolution", "1600x900"], ["--out", SH]), "_llmparams_probe": (["--resolution", "1600x1000"], ["--shots", SH]),
    "_jprestore_probe": (["--resolution", "1600x1000"], []), "_legacyimport_probe": ([], []), "_measurestore_probe": ([], []),
    "_projpath_probe": (["--resolution", "1600x900"], ["--tag", "desktop"]), "_sp2journey_probe": ([], []),
    "_backnav_probe": (["--resolution", "393x852"], ["--force-touch"]), "_pc10modules_probe": (["--resolution", "1600x1000"], ["--phase", "main"]),
}
out = pathlib.Path(sys.argv[1]); out.mkdir(parents=True, exist_ok=True)
for n, (g, u) in RUNS.items():
    if len(sys.argv) > 2 and n not in sys.argv[2:]: continue
    S = out / n; shutil.rmtree(S, ignore_errors=True); (S / "appdata").mkdir(parents=True); (S / "shots").mkdir()
    a = str(S / "appdata"); env = dict(os.environ, APPDATA=a, LOCALAPPDATA=a, TEMP=a, TMP=a, CARTALITH_CONFIG_PATH=a + "/cfg")
    own = f"fx08-{n}-{os.getpid()}"; r.take_lock(own); t = time.time()
    try:
        with open(S / "run.log", "wb") as f:
            p = subprocess.Popen([r.GODOT, "--path", P, *g, f"res://{n}.tscn", "--", *[x.replace("@S", S.as_posix()) for x in u]], stdout=f, stderr=subprocess.STDOUT, env=env)
            try: rc = p.wait(timeout=900)
            except subprocess.TimeoutExpired:
                subprocess.run(["taskkill", "/PID", str(p.pid), "/T", "/F"], capture_output=True); rc = "TIMEOUT"
    finally: r.release_lock(own)
    L = (S / "run.log").read_text(errors="replace").splitlines()
    bad = [l for l in L if "FAIL" in l and "0 FAIL" not in l and "fail=0" not in l.lower() and "0 failed" not in l] + [l for l in L if "SCRIPT ERROR" in l]
    print(n, "exit", rc, f"{time.time()-t:.0f}s", "bad", len(bad), flush=True)
    for l in bad[:6]: print("   ", l[:260], flush=True)
