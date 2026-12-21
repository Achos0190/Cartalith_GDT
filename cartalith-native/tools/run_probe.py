"""Run ONE Cartalith GUI probe on ONE form, windowed, under a scratch APPDATA and the shared window lock.

Moved here from `docs/evidence/refactor-r0-2026-12-21/baseline_gui/run_probe.py` at R2-0 step G0-f1 (REFACTOR_PLAN.md GT-frame,
GT-func). The probe table, form flags, lock protocol and result format are unchanged, so a run made with this file is
comparable with the R0 baseline by `tools/frame_gate.py`. ONLY the three locations below were made overridable, and the lock
owner string was renamed (`r0-laneP-...` to `frame-gate-run-probe-...`) and `--proj`, `--out-root` and `--scratch` were added and made
required or overridable; nothing else differs. NOT here: a `func_shape` entry for GT-func (the probe is `_func_shape_probe.tscn` and needs
`--out <file> --world <fixture>`); whoever wires GT-func adds it to `PROBES`.

Usage: python -I run_probe.py <probe> <form> [--tag T] [--timeout S] [--out-root DIR] [--proj DIR] [--scratch DIR]
   probe = a key of PROBES below; form = desktop | tablet | phone | headless
   --proj     the PROJECT COPY to run (env CARTALITH_GUI_PROJ), REQUIRED. A step passes its own copy of its own worktree's
              godot-project (with the untracked *.import files and its DLL, see MISTAKES "Run the shell from a copy"); R0's copy is
              `C:/cw/r0gui/godot-project`.
   --out-root where `frames/<probe>/<form>[_tag]/` and `logs/<probe>_<form>[_tag].{log,json}` are written (env CARTALITH_GUI_OUT);
              this is exactly the layout `frame_gate.py --ref/--run` reads. REQUIRED (R0's baseline folder was the old default
              and a run there would overwrite the reference).
   --scratch  per-run scratch APPDATA/TEMP root (env CARTALITH_GUI_SCRATCH).

What it does, and why (MISTAKES.md rows quoted in README.md):
  * runs the PROJECT COPY (`C:/cw/r0gui/godot-project`, own config/name, the DLL built from `C:/cw/r0`), never the owner's tree;
  * a fresh scratch APPDATA/LOCALAPPDATA/TEMP/TMP per run, so the owner's settings, worlds and Vault are never read or written;
  * `C:/cw/.win_lock` taken by `mkdir` plus an owner file, held only while a windowed Godot runs, released only if the owner file is ours;
  * a wall-clock bound in Python; on expiry only OUR OWN process tree is killed (taskkill /T on our PID), never by name;
  * frames go to `baseline_gui/frames/<probe>/<form>[_<tag>]/` and each is sha256'd into `result.json`.
It never sends a real OS click: the probes post input inside Godot.
"""
import hashlib, json, os, pathlib, shutil, subprocess, sys, time

GODOT = r"C:\Users\Vincent\Godot\4.8-stable\Godot_v4.8-stable_win64_console.exe"
# Defaults are R0's; each is overridable (see the docstring). The lock path is shared by every agent and must not change.
# No default project either: R0's copy was the old default, and a later step that forgot `--proj` would gate R0 against R0 and pass.
PROJ = os.environ.get("CARTALITH_GUI_PROJ") or None
# No default output root: R0's baseline folder was the old default, and a run that wrote there would silently replace the
# reference the gate compares against. `--out-root` / CARTALITH_GUI_OUT is required.
BASE = pathlib.Path(os.environ["CARTALITH_GUI_OUT"]) if os.environ.get("CARTALITH_GUI_OUT") else None
LOCK = pathlib.Path("C:/cw/.win_lock")
SCRATCH = pathlib.Path(os.environ.get("CARTALITH_GUI_SCRATCH", r"C:/cw/r0gui_runs"))

# form -> (godot args before `--`, user args for a probe that sizes itself with --resolution)
RES_FORMS = {
    "desktop": (["--resolution", "1600x900"], []),
    "tablet": (["--resolution", "1280x800"], ["--force-touch"]),
    "phone": (["--resolution", "393x852"], ["--force-touch"]),
}
# form -> user args for a probe that sizes a SubViewport with --vp
VP_FORMS = {
    "desktop": ["--vp", "1600x900"],
    "tablet": ["--vp", "1280x800", "--force-touch"],
    "phone": ["--vp", "1080x2340", "--density", "2.8125", "--force-touch"],
}
# declutter / townpins / ctxphone carry their own header-stated form flags (their bars were measured there).
HDR_VP_FORMS = {
    "desktop": ["--vp", "1600x900"],
    "tablet": ["--vp", "1700x1000", "--force-touch", "--density=1.0"],
    "phone": ["--vp", "1080x2340", "--force-touch", "--density", "2.625"],
}
# probe -> dict(scene, kind: res|vp|hdrvp|headless, out: ('--out'|'--shots'|None|'env:NAME'|'user'), extra: [...], forms: [...])
PROBES = {
    "viewerframe": dict(scene="_viewerframe_probe.tscn", kind="plain", out="--shots", extra=["--seed", "1200", "--grid", "512x384", "--ids", "0,1,2,3,4"], forms=["desktop"]),
    "declutter": dict(scene="_declutter_probe.tscn", kind="hdrvp", out="--out", tag=True, extra=[], forms=["desktop", "tablet", "phone"]),
    "newproj": dict(scene="_newproj_probe.tscn", kind="res", out="--out", extra=["--real-click", "1", "--settle-frames", "120"], forms=["desktop"]),
    "newworld_sync": dict(scene="_newworld_sync_probe.tscn", kind="vp", out=None, tag=True, extra=[], forms=["desktop", "tablet", "phone"]),
    "savereopen": dict(script="_savereopen_probe.gd", kind="headless", out=None, extra=[], forms=["headless"]),
    "pc1roster": dict(scene="_pc1roster_probe.tscn", kind="res", out=None, extra=[], forms=["desktop", "tablet"]),
    "factionhub": dict(scene="_factionhub_probe.tscn", kind="vp", out="env:FACTIONHUB_SHOT_DIR", extra=[], vpforms={**VP_FORMS, "phone": ["--force-touch", "--vp", "1080x2340"]}, forms=["desktop", "tablet", "phone"]),
    "civilcensus": dict(scene="_civilcensus_probe.tscn", kind="census", out="--out", extra=[], forms=["desktop", "phone"]),
    "exportdialog": dict(scene="_exportdialog_probe.tscn", kind="res", out="user", extra=[], forms=["desktop", "tablet", "phone"]),
    "vault": dict(scene="_vault_probe.tscn", kind="res", out=None, extra=[], forms=["desktop"]),
    "llmpanel": dict(scene="_llmpanel_probe.tscn", kind="res", out="--shots", extra=[], forms=["desktop", "tablet", "phone"]),
    "fgui2_walk": dict(scene="_fgui2_walk_probe.tscn", kind="vp", out="--out", extra=[], forms=["desktop", "tablet", "phone"]),
    "lmglyph": dict(scene="_lmglyph_probe.tscn", kind="res", out="--out", extra=[], forms=["desktop"]),
    "ctxphone": dict(scene="_ctxphone_probe.tscn", kind="hdrvp", out="env:CTXPHONE_SHOT_DIR", extra=[], forms=["phone"]),
    "townpins": dict(scene="_townpins_probe.tscn", kind="hdrvp", out="--out", tag=True, extra=[], forms=["desktop", "phone"]),
}


def take_lock(owner):
    while True:
        try:
            LOCK.mkdir()
            (LOCK / "owner").write_text(owner)
            return
        except FileExistsError:
            time.sleep(5)


def release_lock(owner):
    f = LOCK / "owner"
    if f.exists() and f.read_text() == owner:
        f.unlink()
        LOCK.rmdir()


def run(probe, form, tag="", timeout=1800):
    spec = PROBES[probe]
    name = f"{probe}_{form}{('_' + tag) if tag else ''}"
    scratch = SCRATCH / name
    shutil.rmtree(scratch, ignore_errors=True)
    for d in ("appdata", "temp", "frames"):
        (scratch / d).mkdir(parents=True)
    frames = BASE / "frames" / probe / (form + (("_" + tag) if tag else ""))
    shutil.rmtree(frames, ignore_errors=True)
    frames.mkdir(parents=True)
    logs = BASE / "logs"
    logs.mkdir(exist_ok=True)
    env = dict(os.environ, APPDATA=str(scratch / "appdata"), LOCALAPPDATA=str(scratch / "appdata"), TEMP=str(scratch / "temp"),
               TMP=str(scratch / "temp"), CARTALITH_CONFIG_PATH=str(scratch / "appdata" / "cartalith_settings.cfg"))
    kind = spec["kind"]
    g = [GODOT]
    if kind == "headless":
        g += ["--headless", "--path", PROJ, "--script", "res://" + spec["script"]]
        user = []
    else:
        g += ["--path", PROJ]
        user = []
        if kind == "res":
            pre, u = RES_FORMS[form]
            g += pre
            user += u
        elif kind == "vp":
            # a probe that refuses `--density` (factionhub) states its own phone form: `vpforms` overrides
            user += spec.get("vpforms", VP_FORMS)[form]
        elif kind == "hdrvp":
            user += HDR_VP_FORMS[form]
        elif kind == "census":
            user += ["--force-touch"] if form == "phone" else []
        elif kind == "plain":
            g += ["--resolution", "1600x900"]
        g.append("res://" + spec["scene"])
    out = spec.get("out")
    if out in ("--out", "--shots"):
        if kind == "census":
            user += [out, str(frames / "census.tsv")]
        else:
            user += [out, str(frames)]
        if spec.get("tag"):
            user += ["--tag", probe]
    elif out and out.startswith("env:"):
        env[out[4:]] = str(frames)
    elif spec.get("tag"):
        user += ["--tag", probe]
    user += spec["extra"]
    cmd = g + (["--"] + user if user else [])
    logp = logs / f"{name}.log"
    owner = f"frame-gate-run-probe-{name}-{os.getpid()}"
    windowed = kind != "headless"
    if windowed:
        take_lock(owner)
    t0 = time.time()
    status = "exit"
    try:
        with open(logp, "wb") as lf:
            p = subprocess.Popen(cmd, stdout=lf, stderr=subprocess.STDOUT, env=env, cwd=PROJ)
            try:
                rc = p.wait(timeout=timeout)
            except subprocess.TimeoutExpired:
                subprocess.run(["taskkill", "/PID", str(p.pid), "/T", "/F"], capture_output=True)
                rc, status = -9, "TIMEOUT"
    finally:
        if windowed:
            release_lock(owner)
    wall = time.time() - t0
    # frames written under user:// (exportdialog) or into the scratch appdata: sweep every png under the scratch root
    if out == "user" or not any(frames.iterdir()):
        for q in (scratch / "appdata").rglob("*.png"):
            shutil.copy2(q, frames / q.name)
    text = logp.read_text(errors="replace")
    lines = text.splitlines()
    fails = [l for l in lines if ("FAIL" in l and "0 FAIL" not in l and "FAILURE(S)" not in l.replace("0 FAILURE(S)", "")) or "ABORT" in l or l.lstrip().startswith("SCRIPT ERROR") or "RESULT: FAIL" in l]
    res = [l for l in lines if "RESULT" in l or "PASS" in l.split("  ")[0][:40] and ("probe" in l.lower())]
    pngs = {q.name: hashlib.sha256(q.read_bytes()).hexdigest() for q in sorted(frames.rglob("*.png"))}
    verdict = "PASS" if rc == 0 and status == "exit" else ("TIMEOUT" if status == "TIMEOUT" else ("FAIL" if rc == 1 else f"ERROR(exit {rc})"))
    r = dict(probe=probe, form=form, tag=tag, verdict=verdict, exit=rc, wall_s=round(wall, 1), cmd=cmd, frames=len(pngs), sha256=pngs,
             fail_lines=fails[:40], result_lines=res[-6:], script_errors=sum(1 for l in lines if l.lstrip().startswith("SCRIPT ERROR")),
             tail=lines[-6:])
    (frames / "result.json").write_text(json.dumps(r, indent=1))
    (logs / f"{name}.json").write_text(json.dumps(r, indent=1))
    print(f"{name}: {verdict} exit={rc} wall={wall:.0f}s frames={len(pngs)} script_errors={r['script_errors']} fails={len(fails)}", flush=True)
    return r


if __name__ == "__main__":
    a = sys.argv[1:]
    tag = a[a.index("--tag") + 1] if "--tag" in a else ""
    to = int(a[a.index("--timeout") + 1]) if "--timeout" in a else 1800
    # Overrides are applied to the module globals the functions read, before the run starts.
    if "--proj" in a:
        PROJ = a[a.index("--proj") + 1]
    if "--out-root" in a:
        BASE = pathlib.Path(a[a.index("--out-root") + 1])
    if "--scratch" in a:
        SCRATCH = pathlib.Path(a[a.index("--scratch") + 1])
    if PROJ is None:
        sys.exit("run_probe.py: --proj DIR (or CARTALITH_GUI_PROJ) is required: the project copy built from the tree under test")
    if BASE is None:
        sys.exit("run_probe.py: --out-root DIR (or CARTALITH_GUI_OUT) is required; never point it at the R0 baseline folder")
    run(a[0], a[1], tag, to)
