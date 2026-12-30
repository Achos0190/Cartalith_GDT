"""Run ONE Cartalith GUI probe on ONE form, windowed, under a scratch APPDATA and the shared window lock.

Moved here from `docs/evidence/refactor-r0-2026-12-21/baseline_gui/run_probe.py` at R2-0 step G0-f1 (REFACTOR_PLAN.md GT-frame,
GT-func). The probe table, form flags, lock protocol and result format are unchanged, so a run made with this file is
comparable with the R0 baseline by `tools/frame_gate.py`. ONLY the three locations below were made overridable, and the lock
owner string was renamed (`r0-laneP-...` to `frame-gate-run-probe-...`) and `--proj`, `--out-root` and `--scratch` were added and made
required or overridable. Since then (FX-12, 2026-12-21): `func_shape` (GT-func's shape dump, `<out-root>/frames/func_shape/desktop/func_shape.tsv`)
and `lay_out_fixtures`, which completes the project copy.

Usage: python -I run_probe.py <probe> <form> [--tag T] [--timeout S] [--out-root DIR] [--proj DIR] [--scratch DIR] [--src DIR] [--target DIR]
       python -I run_probe.py --selftest
   probe = a key of PROBES below; form = desktop | tablet | phone | headless
   --proj     the PROJECT COPY to run (env CARTALITH_GUI_PROJ), REQUIRED. A step passes its own copy of its own worktree's
              godot-project (with the untracked *.import files and its DLL, see MISTAKES "Run the shell from a copy"); R0's copy is
              `C:/cw/r0gui/godot-project`. Lay it out as `<copy root>/godot-project` under a root of its own: the DLL is read from
              `<copy root>/target/debug/`, and the runner puts the fixture files the probes read under `<copy root>/crates/` itself.
   --out-root where `frames/<probe>/<form>[_tag]/` and `logs/<probe>_<form>[_tag].{log,json}` are written (env CARTALITH_GUI_OUT);
              this is exactly the layout `frame_gate.py --ref/--run` reads. REQUIRED (R0's baseline folder was the old default
              and a run there would overwrite the reference).
   --scratch  per-run scratch APPDATA/TEMP root (env CARTALITH_GUI_SCRATCH).
   --src      the `cartalith-native` the project's library was built from (default: the one this file is in).
   --target   the cargo target directory that build wrote (env CARTALITH_GUI_TARGET, else CARGO_TARGET_DIR, else
              `<src>/target`): its `debug/cartalith_godot.d` names the source files the library was built from.
Exit: 0 only for a PASS; 1 for every other verdict (FAIL, TIMEOUT, ERROR); a refusal prints why and is non-zero too.

What it does, and why (MISTAKES.md rows quoted in README.md):
  * runs the PROJECT COPY (`C:/cw/r0gui/godot-project`, own config/name, the DLL built from `C:/cw/r0`), never the owner's tree;
  * a fresh scratch APPDATA/LOCALAPPDATA/TEMP/TMP per run, so the owner's settings, worlds and Vault are never read or written;
  * `C:/cw/.win_lock` taken by `mkdir` plus an owner file, held only while a windowed Godot runs, released only if the owner file is ours;
  * a wall-clock bound in Python; on expiry only OUR OWN process tree is killed (taskkill /T on our PID), never by name;
  * frames go to `baseline_gui/frames/<probe>/<form>[_<tag>]/` and each is sha256'd into `result.json`;
  * the library the run loads must be of this source (P-3): it is refused when it was linked before a source file it is
    built from was last written, and its `dll_sha256`, read once the lock is held, must still be the same after the run.
    It is also refused when it is another tree's build: it must be byte for byte the library in `--target`, whose
    dep-info file must list only files under `--src`. The result records that tree (`built_tree`).
    The result also records the source tree's commit and how many source files differ from it (`dirty`).
It never sends a real OS click: the probes post input inside Godot.
"""
import hashlib, json, os, pathlib, re, shutil, struct, subprocess, sys, tempfile, threading, time

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))  # `python -I` leaves the script's folder off the path
from source_stamp import git_state, newest_source  # noqa: E402

# The `cartalith-native` folder this file is in: where the committed test fixtures are read from.
NATIVE = pathlib.Path(__file__).resolve().parents[1]
# The source the project's library was built from (`--src`).
SRC = NATIVE
# The cargo target directory that built it (`--target`); None means `<SRC>/target`, cargo's own default.
TARGET = os.environ.get("CARTALITH_GUI_TARGET") or os.environ.get("CARGO_TARGET_DIR") or None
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
    # phone's own density); `regenflow_shots` presses by signal there, for frames as a phone draws them, and runs only the legs
    # that take a frame: the others repeat `regenflow phone`, and `form` and `small` assume a smaller scale than 2.8125.
    # There is no desktop `regenflow_shots`: it would be `regenflow desktop` again, pressed by signal.
    "regenflow": dict(scene="_regenflow_probe.tscn", kind="vp", out="--out", extra=["--fixtures", str(NATIVE / "crates")], vpforms={**VP_FORMS, "phone": ["--vp", "393x852", "--force-touch"]}, forms=["desktop", "tablet", "phone"]),
    "regenflow_shots": dict(scene="_regenflow_probe.tscn", kind="vp", out="--out", extra=["--fixtures", str(NATIVE / "crates"), "--shots-only", "--legs", "ask,waiting,beside,center,fail,old,other,threed"], forms=["phone"]),
    "townpins": dict(scene="_townpins_probe.tscn", kind="hdrvp", out="--out", tag=True, extra=[], forms=["desktop", "phone"]),
    # RR-2: probes that watch code a later step moves (the plate frame and its scissor, the pack symbols' clip, the view kept
    # across a repaint, the 3D quadtree). One form where another runs the same code; the plate frame's phone layout is its own.
    "plateframe": dict(scene="_plateframe_probe.tscn", kind="vp", out="--out", extra=[], forms=["desktop", "phone"]),
    "packclip": dict(scene="_packclip_probe.tscn", kind="vp", out="--out", extra=[], forms=["desktop"]),
    "viewkeep": dict(scene="_viewkeep_probe.tscn", kind="res", out=None, extra=[], forms=["desktop"]),
    "view3d_quadtree": dict(scene="_view3d_quadtree_probe.tscn", kind="plain", out="--out", extra=[], forms=["desktop"]),
    # PT-4 (FR-2): undo, regenerate-keep and colour paint, run by `rr_gates.py keep` through their check lines. The three
    # that drive the shell run on every form that draws their controls differently; the two engine ones are headless.
    # `undogroup` and `colourpaint` refuse `--density`, so their phone form is stated without it, as factionhub's is.
    "announdo": dict(scene="_announdo_probe.tscn", kind="vp", out="--shots", extra=[], forms=["desktop", "tablet", "phone"]),
    "undogroup": dict(scene="_undogroup_probe.tscn", kind="vp", out="--out", tag=True, extra=[], vpforms={**VP_FORMS, "phone": ["--force-touch", "--vp", "1080x2340"]}, forms=["desktop", "tablet", "phone"]),
    "colourpaint": dict(scene="_colourpaint_probe.tscn", kind="vp", out="--out", tag=True, extra=[], vpforms={**VP_FORMS, "phone": ["--force-touch", "--vp", "1080x2340"]}, forms=["desktop", "tablet", "phone"]),
    "paintundo": dict(scene="_paintundo_probe.tscn", kind="headless", out=None, extra=[], forms=["headless"]),
    "regenkeep_cases": dict(script="_regenkeep_cases_probe.gd", kind="headless", out="--out", extra=["--pack", str(NATIVE / "crates/cartalith-assets/tests/fixtures/reference_pack.zip")], forms=["headless"]),
    "undokinds": dict(script="_undokinds_probe.gd", kind="headless", out="--out", extra=["--old", str(NATIVE / "crates/cartalith-godot/tests/fixtures/project_pre_substrate_2026-09-24.zip")], forms=["headless"]),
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
    (the Godot exe above runs a project with the debug libraries).  Stops the run when there is no entry or no file:
    a run whose library cannot be named proves nothing about a Rust change."""
    ext = pathlib.Path(proj) / "cartalith.gdextension"
    m = re.search(r'^windows\.debug\.x86_64\s*=\s*"res://([^"]+)"', ext.read_text(encoding="utf-8"), re.M)
    if not m:
        sys.exit(f"run_probe.py: no windows.debug.x86_64 entry in {ext}")
    dll = (pathlib.Path(proj) / m.group(1)).resolve()
    if not dll.is_file():
        sys.exit(f"run_probe.py: the project's library is missing: {dll}")
    return str(dll), hashlib.sha256(dll.read_bytes()).hexdigest()


def built_at(dll):
    """When `dll` was linked, in seconds since 1970: the earlier of the PE header's link stamp and the file's own time.
    A plain copy gets a new file time and keeps the stamp; a stamp that is not a date (a reproducible link writes a hash
    there, outside 2020 to tomorrow: a labelled judgement) is not used."""
    data = pathlib.Path(dll).read_bytes()[:4096]
    mtime = pathlib.Path(dll).stat().st_mtime
    if len(data) >= 64 and data[:2] == b"MZ":
        at = struct.unpack_from("<I", data, 0x3C)[0]
        if data[at:at + 4] == b"PE\0\0" and at + 12 <= len(data):
            stamp = struct.unpack_from("<I", data, at + 8)[0]
            if 1_577_836_800 <= stamp <= time.time() + 86_400:
                return min(float(stamp), mtime)
    return mtime


def built_tree(dll, sha, src, target):
    """The tree `dll` was built from, checked to be `src`.  The library itself names no folder (its debug entry is a bare
    file name), so the proof is cargo's own record: `dll` must be byte for byte `<target>/debug/cartalith_godot.dll`, and
    that build's dep-info `cartalith_godot.d` must list only files under `src`.  Refuses otherwise: a library of another
    worktree, however new, must never be gated as this one's."""
    out = pathlib.Path(target) / "debug"
    built, dep = out / "cartalith_godot.dll", out / "cartalith_godot.d"
    if not built.is_file() or not dep.is_file():
        sys.exit(f"run_probe.py: REFUSED: no cartalith_godot.dll and .d under {out}: name the cargo target directory "
                 f"{dll} was built in with --target")
    if hashlib.sha256(built.read_bytes()).hexdigest() != sha:
        sys.exit(f"run_probe.py: REFUSED: {dll} is not the build in {out}: copy that library into the project, or name "
                 f"the right target directory with --target")
    tree = pathlib.Path(src).resolve()
    under = os.path.normcase(str(tree)) + os.sep
    # `<library>: <file> <file> ...`, a space in a path escaped with a backslash.
    listed = dep.read_text(encoding="utf-8").split(": ", 1)[-1].strip()
    files = [p.replace("\\ ", " ") for p in re.split(r"(?<!\\) ", listed) if p]
    other = [p for p in files if not os.path.normcase(os.path.abspath(p)).startswith(under)]
    if other or not files:
        sys.exit(f"run_probe.py: REFUSED: {dll} was built from another tree: {other[0] if other else dep} is not "
                 f"under {tree}")
    return str(tree)


def library(proj, src):
    """[`loaded_dll`], refused unless it is a build of the source under `src`: linked no earlier than the last write of
    any source file it is built from (`crates/*/src`, build scripts, manifests, the lock file).  A test or a bench is not
    part of the library, so it does not count.  It must also be `src`'s own build ([`built_tree`])."""
    dll, sha = loaded_dll(proj)
    built = built_at(dll)
    newest, path = newest_source(src, library_only=True)
    if path is None:
        sys.exit(f"run_probe.py: no source under {src}: name the library's own cartalith-native with --src")
    if built < newest:
        sys.exit(f"run_probe.py: REFUSED: {dll} was linked {time.ctime(built)}, before {path} was written "
                 f"({time.ctime(newest)}). It is not this source's build: build again and copy it (if the newer file is "
                 f"in no build, such as a #[cfg(test)] module, touch crates/cartalith-godot/src/lib.rs first).")
    built_tree(dll, sha, src, TARGET or pathlib.Path(src) / "target")
    return dll, sha


def run(probe, form, tag="", timeout=1800):
    spec = PROBES[probe]
    lay_out_fixtures(PROJ)
    library(PROJ, SRC)  # refuse before waiting for the lock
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
        g += ["--headless", "--path", PROJ] + (["--script", "res://" + spec["script"]] if "script" in spec else ["res://" + spec["scene"]])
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
    status = "exit"
    try:
        # Read with the lock held: what Godot is about to load, not what was there when the queue was joined.
        dll, dll_sha = library(PROJ, SRC)
        t0 = time.time()
        with open(logp, "wb") as lf:
            p = subprocess.Popen(cmd, stdout=lf, stderr=subprocess.STDOUT, env=env, cwd=PROJ)
            try:
                rc = p.wait(timeout=timeout)
            except subprocess.TimeoutExpired:
                subprocess.run(["taskkill", "/PID", str(p.pid), "/T", "/F"], capture_output=True)
                rc, status = -9, "TIMEOUT"
        dll_after = loaded_dll(PROJ)[1]  # still under the lock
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
    if dll_after != dll_sha:
        verdict = "ERROR(library changed during the run)"
    commit, dirty = git_state(SRC)
    r = dict(probe=probe, form=form, tag=tag, verdict=verdict, exit=rc, wall_s=round(wall, 1), cmd=cmd, dll=dll, dll_sha256=dll_sha, dll_sha256_after=dll_after, dll_built=built_at(dll), built_tree=str(pathlib.Path(SRC).resolve()), commit=commit, dirty=dirty, frames=len(pngs), sha256=pngs,
             fail_lines=fails[:40], result_lines=res[-6:], script_errors=sum(1 for l in lines if l.lstrip().startswith("SCRIPT ERROR")),
             tail=lines[-6:])
    (frames / "result.json").write_text(json.dumps(r, indent=1))
    (logs / f"{name}.json").write_text(json.dumps(r, indent=1))
    print(f"{name}: {verdict} exit={rc} wall={wall:.0f}s frames={len(pngs)} script_errors={r['script_errors']} fails={len(fails)} dll={dll_sha[:12]} of {commit[:9]}{'+' + str(dirty) + ' changed' if dirty else ''}", flush=True)
    return r


def selftest():
    """Protects: a library older than its source, a copy that only looks new, a source tree that is not there, another
    tree's build, one that is swapped while the run queues for the lock, one that changes during the run, and the exit
    code of a probe that failed.  No Godot: a batch file stands in."""
    global PROJ, BASE, SCRATCH, SRC, TARGET, GODOT, LOCK
    keep = PROJ, BASE, SCRATCH, SRC, TARGET, GODOT, LOCK
    wrong, total = [], 0

    def expect(name, got, want):
        nonlocal total
        total += 1
        if got != want:
            wrong.append((name, want, got))

    def refused(fn):
        try:
            fn()
        except SystemExit as e:
            return str(e)
        return ""

    with tempfile.TemporaryDirectory() as tmp:
        t = pathlib.Path(tmp)
        SRC, PROJ, BASE, SCRATCH, LOCK = t / "src", str(t / "proj"), t / "out", t / "scratch", t / ".win_lock"
        TARGET = t / "target"
        lib = SRC / "crates" / "c" / "src" / "lib.rs"
        test = SRC / "crates" / "c" / "tests" / "it.rs"
        dll = pathlib.Path(PROJ) / "a.dll"
        built, dep = TARGET / "debug" / "cartalith_godot.dll", TARGET / "debug" / "cartalith_godot.d"
        for f in (lib, test, dll, built):
            f.parent.mkdir(parents=True, exist_ok=True)
            f.write_bytes(b"one")

        def put(data):
            """A build: the same library in the target directory and in the project."""
            built.write_bytes(data)
            dll.write_bytes(data)

        ours = f"{built}: {lib.resolve()}\n"
        dep.write_text(ours, encoding="utf-8")
        BASE.mkdir()
        (dll.parent / "cartalith.gdextension").write_text('windows.debug.x86_64 = "res://a.dll"\n')
        now = time.time()
        os.utime(lib, (now - 100, now - 100))
        os.utime(test, (now + 100, now + 100))
        expect("built after the source, a newer test", refused(lambda: library(PROJ, SRC)), "")
        os.utime(lib, (now + 100, now + 100))
        expect("older than a source file", "was linked" in refused(lambda: library(PROJ, SRC)), True)
        os.utime(lib, (now - 100, now - 100))
        head = bytearray(512)
        head[:2], head[0x3C:0x40], head[64:68] = b"MZ", struct.pack("<I", 64), b"PE\0\0"
        struct.pack_into("<I", head, 72, int(now - 500))
        put(bytes(head))  # a new file time over an old link stamp: what a plain copy of an old build is
        expect("an old build copied just now", "was linked" in refused(lambda: library(PROJ, SRC)), True)
        put(b"one")
        expect("no source tree", "no source" in refused(lambda: library(PROJ, t / "nowhere")), True)
        (t / "src" / "Cargo.toml").write_text("")
        os.utime(t / "src" / "Cargo.toml", (now + 100, now + 100))
        expect("older than a manifest", "was linked" in refused(lambda: library(PROJ, SRC)), True)
        os.utime(t / "src" / "Cargo.toml", (now - 100, now - 100))
        dep.write_text(f"{built}: {lib.resolve()} {t / 'other' / 'lib.rs'}\n", encoding="utf-8")
        expect("another tree's build", "another tree" in refused(lambda: library(PROJ, SRC)), True)
        dep.write_text(f"{built}: \n", encoding="utf-8")
        expect("a dep-info that lists nothing", "another tree" in refused(lambda: library(PROJ, SRC)), True)
        dep.unlink()
        expect("no dep-info", "--target" in refused(lambda: library(PROJ, SRC)), True)
        dep.write_text(ours, encoding="utf-8")
        dll.write_bytes(b"two")
        expect("not the build in the target directory", "not the build" in refused(lambda: library(PROJ, SRC)), True)
        put(b"one")
        # The run itself, with a batch file for Godot.
        for body, name, verdict, code in (("@exit /b 0\n", "quiet", "PASS", 0),
                                          ("@exit /b 1\n", "fails", "FAIL", 1),
                                          (f'@echo two> "{dll}"\n@exit /b 0\n', "changes", "ERROR(library changed during the run)", 1)):
            bat = t / f"{name}.bat"
            bat.write_text(body)
            GODOT = str(bat)
            put(b"one")
            got = main(["savereopen", "headless", "--tag", name, "--proj", PROJ, "--out-root", str(BASE),
                        "--scratch", str(SCRATCH), "--src", str(SRC), "--target", str(TARGET)])
            expect(f"a run that {name}", json.loads((BASE / "logs" / f"savereopen_headless_{name}.json").read_text())["verdict"], verdict)
            expect(f"the exit code of a run that {name}", got, code)
        # A windowed run queued behind another holder: the library swapped meanwhile is the one it must name.
        GODOT = str(t / "quiet.bat")
        put(b"one")
        take_lock("other")

        def swap():
            time.sleep(1)
            put(b"swapped while queued")
            release_lock("other")

        queued = threading.Thread(target=swap)
        queued.start()
        r = run("vault", "desktop", "queued")
        queued.join()
        expect("hashed once the lock is held", r["dll_sha256"], hashlib.sha256(b"swapped while queued").hexdigest())
        expect("and not called changed", r["verdict"], "PASS")
    PROJ, BASE, SCRATCH, SRC, TARGET, GODOT, LOCK = keep
    for w in wrong:
        print("selftest wrong:", w)
    print(f"run_probe selftest: {total - len(wrong)} of {total} cases")
    return 1 if wrong else 0


def main(a):
    """The command line: returns the exit code, 0 only when the run's verdict is PASS (or the self-test is clean)."""
    global PROJ, BASE, SCRATCH, SRC, TARGET
    if a == ["--selftest"]:
        return selftest()
    tag = a[a.index("--tag") + 1] if "--tag" in a else ""
    to = int(a[a.index("--timeout") + 1]) if "--timeout" in a else 1800
    # Overrides are applied to the module globals the functions read, before the run starts.
    if "--proj" in a:
        PROJ = a[a.index("--proj") + 1]
    if "--out-root" in a:
        BASE = pathlib.Path(a[a.index("--out-root") + 1])
    if "--scratch" in a:
        SCRATCH = pathlib.Path(a[a.index("--scratch") + 1])
    if "--src" in a:
        SRC = pathlib.Path(a[a.index("--src") + 1])
    if "--target" in a:
        TARGET = pathlib.Path(a[a.index("--target") + 1])
    if PROJ is None:
        sys.exit("run_probe.py: --proj DIR (or CARTALITH_GUI_PROJ) is required: the project copy built from the tree under test")
    if BASE is None:
        sys.exit("run_probe.py: --out-root DIR (or CARTALITH_GUI_OUT) is required; never point it at the R0 baseline folder")
    return 0 if run(a[0], a[1], tag, to)["verdict"] == "PASS" else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
