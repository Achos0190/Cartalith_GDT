"""Run ONE Cartalith GUI probe on ONE form, windowed, under a scratch APPDATA and the shared window lock.

Moved here from `docs/evidence/refactor-r0-2026-12-21/baseline_gui/run_probe.py` at R2-0 step G0-f1 (REFACTOR_PLAN.md GT-frame,
GT-func). The probe table, form flags, lock protocol and result format are unchanged, so a run made with this file is
comparable with the R0 baseline by `tools/frame_gate.py`. ONLY the three locations below were made overridable, and the lock
owner string was renamed (`r0-laneP-...` to `frame-gate-run-probe-...`) and `--proj`, `--out-root` and `--scratch` were added and made
required or overridable. Since then (FX-12, 2026-12-21): `func_shape` (GT-func's shape dump, `<out-root>/frames/func_shape/desktop/func_shape.tsv`)
and `lay_out_fixtures`, which completes the project copy.

Usage: python -I run_probe.py <probe> <form> [--tag T] [--timeout S] [--out-root DIR] [--proj DIR] [--scratch DIR]
   probe = a key of PROBES below; form = desktop | tablet | phone | headless
   --proj     the PROJECT COPY to run (env CARTALITH_GUI_PROJ), REQUIRED. A step passes its own copy of its own worktree's
              godot-project (with the untracked *.import files and its DLL, see MISTAKES "Run the shell from a copy"); R0's copy is
              `C:/cw/r0gui/godot-project`. Lay it out as `<copy root>/godot-project` under a root of its own: the DLL is read from
              `<copy root>/target/debug/`, and the runner puts the fixture files the probes read under `<copy root>/crates/` itself.
   --out-root where `frames/<probe>/<form>[_tag]/` and `logs/<probe>_<form>[_tag].{log,json}` are written (env CARTALITH_GUI_OUT);
              this is exactly the layout `frame_gate.py --ref/--run` reads. REQUIRED (R0's baseline folder was the old default
              and a run there would overwrite the reference).
   --scratch  per-run scratch APPDATA/TEMP root (env CARTALITH_GUI_SCRATCH).

What it does, and why (MISTAKES.md rows quoted in README.md):
  * runs the PROJECT COPY (`C:/cw/r0gui/godot-project`, own config/name, the DLL built from `C:/cw/r0`), never the owner's tree;
  * a fresh scratch APPDATA/LOCALAPPDATA/TEMP/TMP per run, so the owner's settings, worlds and Vault are never read or written;
  * `C:/cw/.win_lock` taken by `mkdir` plus an owner file, held only while a windowed Godot runs, released only if the owner file is ours;
  * a wall-clock bound in Python; on expiry only OUR OWN process tree is killed (taskkill /T on our PID), never by name;
  * frames go to `baseline_gui/frames/<probe>/<form>[_<tag>]/` and each is sha256'd into `result.json`, as is the library
    the run loads (`dll_sha256`, see `loaded_dll`).
It never sends a real OS click: the probes post input inside Godot.
"""
import hashlib, json, os, pathlib, re, shutil, subprocess, sys, time

# The `cartalith-native` folder this file is in: where the committed test fixtures are read from.
NATIVE = pathlib.Path(__file__).resolve().parents[1]
# Files a probe reads outside `godot-project/`, relative to `cartalith-native/`; a copy of `godot-project/` alone lacks them.
# `ctxphone` loads this pack as `res://../crates/...` for its icon; without it no icon is placed and three checks fail (FX-12, f4).
COPY_FIXTURES = ["crates/cartalith-assets/tests/fixtures/reference_pack.zip"]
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
    "civilcensus": dict(scene="_civilcensus_probe.tscn", kind="census", out="--out", out_file="census.tsv", extra=[], forms=["desktop", "phone"]),
    "exportdialog": dict(scene="_exportdialog_probe.tscn", kind="res", out="user", extra=[], forms=["desktop", "tablet", "phone"]),
    "vault": dict(scene="_vault_probe.tscn", kind="res", out=None, extra=[], forms=["desktop"]),
    "llmpanel": dict(scene="_llmpanel_probe.tscn", kind="res", out="--shots", extra=[], forms=["desktop", "tablet", "phone"]),
    "fgui2_walk": dict(scene="_fgui2_walk_probe.tscn", kind="vp", out="--out", extra=[], forms=["desktop", "tablet", "phone"]),
    "lmglyph": dict(scene="_lmglyph_probe.tscn", kind="res", out="--out", extra=[], forms=["desktop"]),
    "ctxphone": dict(scene="_ctxphone_probe.tscn", kind="hdrvp", out="env:CTXPHONE_SHOT_DIR", extra=[], forms=["phone"]),
    # GT-func's dump: `--out` is a FILE (compared with GT-func's record), and it opens the committed populated save.
    "func_shape": dict(scene="_func_shape_probe.tscn", kind="plain", out="--out", out_file="func_shape.tsv", extra=["--world", str(NATIVE / "crates/cartalith-godot/tests/fixtures/resave_gate/populated_2026-12-21.ctl")], forms=["desktop"]),
    # FX-08b: the regenerate flow. Real taps need the phone at 393 x 852 (a pushed tap does not reach an embedded window at a
    # phone's own density); `regenflow_shots` presses by signal there, for frames as a phone draws them.
    "regenflow": dict(scene="_regenflow_probe.tscn", kind="vp", out="--out", extra=["--fixtures", str(NATIVE / "crates")], vpforms={**VP_FORMS, "phone": ["--vp", "393x852", "--force-touch"]}, forms=["desktop", "tablet", "phone"]),
    "regenflow_shots": dict(scene="_regenflow_probe.tscn", kind="vp", out="--out", extra=["--fixtures", str(NATIVE / "crates"), "--shots-only"], forms=["desktop", "phone"]),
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


def lay_out_fixtures(proj):
    """Copy each missing `COPY_FIXTURES` file beside the project copy `proj`, where the probes read it (`res://../...`).

    Never overwrites: with `--proj` set to a real checkout the files are already there and nothing is written."""
    for rel in COPY_FIXTURES:
        dst = pathlib.Path(proj).resolve().parent / rel
        if not dst.exists():
            dst.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(NATIVE / rel, dst)


def loaded_dll(proj):
    """(path, sha256) of the library a run of `proj` loads: the `windows.debug.x86_64` entry of its `cartalith.gdextension`
    (the Godot exe above runs a project with the debug libraries).  It is in every result file so that two runs can show
    they loaded different builds (P-3; `frame_gate.py --rust-step`).  Stops the run when there is no entry or no file:
    a run whose library cannot be named proves nothing about a Rust change."""
    ext = pathlib.Path(proj) / "cartalith.gdextension"
    m = re.search(r'^windows\.debug\.x86_64\s*=\s*"res://([^"]+)"', ext.read_text(encoding="utf-8"), re.M)
    if not m:
        sys.exit(f"run_probe.py: no windows.debug.x86_64 entry in {ext}")
    dll = (pathlib.Path(proj) / m.group(1)).resolve()
    if not dll.is_file():
        sys.exit(f"run_probe.py: the project's library is missing: {dll}")
    return str(dll), hashlib.sha256(dll.read_bytes()).hexdigest()


def run(probe, form, tag="", timeout=1800):
    spec = PROBES[probe]
    lay_out_fixtures(PROJ)
    dll, dll_sha = loaded_dll(PROJ)  # before the launch: what Godot is about to load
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
        # `out_file`: the probe writes one file, not a folder of frames
        user += [out, str(frames / spec["out_file"] if "out_file" in spec else frames)]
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
    r = dict(probe=probe, form=form, tag=tag, verdict=verdict, exit=rc, wall_s=round(wall, 1), cmd=cmd, dll=dll, dll_sha256=dll_sha, frames=len(pngs), sha256=pngs,
             fail_lines=fails[:40], result_lines=res[-6:], script_errors=sum(1 for l in lines if l.lstrip().startswith("SCRIPT ERROR")),
             tail=lines[-6:])
    (frames / "result.json").write_text(json.dumps(r, indent=1))
    (logs / f"{name}.json").write_text(json.dumps(r, indent=1))
    print(f"{name}: {verdict} exit={rc} wall={wall:.0f}s frames={len(pngs)} script_errors={r['script_errors']} fails={len(fails)} dll={dll_sha[:12]}", flush=True)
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
