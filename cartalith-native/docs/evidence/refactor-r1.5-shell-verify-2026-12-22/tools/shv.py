"""Run the verifier's probe (or any scene/script) on a run copy: scratch APPDATA, own process only, window lock (0.2 s poll) when windowed.
shv.py <copy> <form> <leg> [--head] [--tag T] [--scene S] [--script S] [-- extra user args]"""
import json, os, pathlib, shutil, subprocess, sys, time
GODOT = r"C:\Users\Vincent\Godot\4.8-stable\Godot_v4.8-stable_win64_console.exe"
LOCK = pathlib.Path("C:/cw/.win_lock"); T = pathlib.Path("C:/cw/shv")
FORMS = {"desktop": ["--vp", "1600x900"], "tablet": ["--vp", "1280x800", "--force-touch"], "phone": ["--vp", "1080x2340", "--density", "2.8125", "--force-touch"]}
def go(copy, form, leg, head=False, tag="", scene="_shv_probe.tscn", script=None, extra=(), timeout=480, user=None, res=None, quiet=False, bare=False, nolock=False):
    proj = T / copy / "godot-project"
    if scene == "_shv_probe.tscn" and not script:
        for f in ("_shv_probe.gd", "_shv_probe.tscn"):
            b = (T / "tools" / f).read_bytes()
            if not (proj / f).exists() or (proj / f).read_bytes() != b: (proj / f).write_bytes(b)
    name = f"{copy}_{leg}_{form}{'_' + tag if tag else ''}"
    out = T / "mine" / name; shutil.rmtree(out, ignore_errors=True); out.mkdir(parents=True)
    sc = T / "scr_mine" / name; shutil.rmtree(sc, ignore_errors=True)
    for d in ("a", "t"): (sc / d).mkdir(parents=True)
    env = dict(os.environ, APPDATA=str(sc / "a"), LOCALAPPDATA=str(sc / "a"), TEMP=str(sc / "t"), TMP=str(sc / "t"), CARTALITH_CONFIG_PATH=str(sc / "a/cartalith_settings.cfg"))
    cmd = [GODOT] + (["--headless"] if head else []) + (res or []) + ["--path", str(proj)] + (["--script", "res://" + script] if script else ["res://" + scene])
    u = [] if bare else FORMS[form] + (user if user is not None else ["--leg", leg, "--out", str(out)]) + list(extra)
    if u: cmd += ["--"] + u
    owner = f"shv-{name}-{os.getpid()}"
    if not head and not nolock:
        while True:
            try: LOCK.mkdir(); (LOCK / "owner").write_text(owner); break
            except FileExistsError: time.sleep(0.2)
    t = time.time()
    try:
        with open(out / "log.txt", "wb") as lf:
            p = subprocess.Popen(cmd, stdout=lf, stderr=subprocess.STDOUT, env=env, cwd=proj)
            try: rc = p.wait(timeout)
            except subprocess.TimeoutExpired:
                subprocess.run(["taskkill", "/PID", str(p.pid), "/T", "/F"], capture_output=True); rc = "TIMEOUT"
    finally:
        if not head and not nolock and (LOCK / "owner").exists() and (LOCK / "owner").read_text() == owner: (LOCK / "owner").unlink(); LOCK.rmdir()
    txt = (out / "log.txt").read_text("utf-8", "replace")
    print(f"== {name} rc={rc} {time.time() - t:.0f}s script_errors={txt.count('SCRIPT ERROR')}", flush=True)
    if not quiet: print("\n".join(l[:400] for l in txt.splitlines() if l.startswith("SHV") or "SCRIPT ERROR" in l or "Parse Error" in l), flush=True)
    shutil.rmtree(sc, ignore_errors=True)
    return rc, txt
if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    a = sys.argv[1:]; extra = a[a.index("--") + 1:] if "--" in a else []; a = a[:a.index("--")] if "--" in a else a
    g = lambda k, d=None: a[a.index(k) + 1] if k in a else d
    go(a[0], a[1], a[2], "--head" in a, g("--tag", ""), extra=extra)
