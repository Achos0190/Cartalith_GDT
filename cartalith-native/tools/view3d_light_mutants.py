#!/usr/bin/env python3
"""Mutation check for the 3D view's light probe (`godot-project/_view3d_light_probe.gd`), legs F, S, K and L (3D-4's
remainder, 2026-12-13).

A probe that cannot fail proves nothing (MISTAKES.md: a green probe is evidence only if a named mutant turns it red). For
each mutant this script copies the worktree's shell scripts, shaders and the probe into a SCRATCH project (an imported
copy of `godot-project`), applies ONE set of literal edits to the copy, runs the probe windowed there under the shared
window lock (`C:/cw/.win_lock`, taken with mkdir, released only by us) and requires at least one FAIL; then it re-syncs
the copy. The worktree itself is never edited.

    python -I tools/view3d_light_mutants.py GODOT_CONSOLE_EXE SCRATCH_PROJECT OUT_DIR [--only NAME] [--res 1600x900]

Run with the scratch APPDATA / LOCALAPPDATA / CARTALITH_CONFIG_PATH set (never USERPROFILE).

Each mutant names the check it must break:
  fog_off          the fog never turns on: leg F's "the far terrain moves toward the haze"
  fog_at_pivot     the fog starts at the camera (FOG_BEGIN 0): leg F's "the ground at the pivot is untouched"
  fog_in_topdown   the fog and the haze background are not held off top-down: leg F's top-down byte-identity
  no_edge_rescale  `normal_at`'s one-sided stencil is not rescaled at a tile edge: leg S (B7 cannot see it)
  detail_ignored   the detail setting does not reach the patch: leg K's vertices-per-side checks
  no_rig_model     the Painter rig is not modelled by the relight: leg L's rig check
"""
import argparse
import os
import pathlib
import shutil
import subprocess
import sys
import time

HERE = pathlib.Path(__file__).resolve().parent
PROJECT = HERE.parent / "godot-project"
LOCK = pathlib.Path("C:/cw/.win_lock")

# name: ([(file, old, new), ...], legs)
MUTANTS = {
    "fog_off": ([("shell/view3d.gd", "var on := fog_allowed and not _vcam.ortho", "var on := false")], "f"),
    "fog_at_pivot": ([("shell/view3d.gd", "const FOG_BEGIN := 1.0", "const FOG_BEGIN := 0.0")], "f"),
    "fog_in_topdown": ([("shell/view3d.gd", "var on := fog_allowed and not _vcam.ortho",
                         "var on := fog_allowed")], "f"),
    "no_edge_rescale": ([("shell/view3d_quadtree.gdshader",
                          "(hgt_px(vec2(p1.x, p.y), layer) - hgt_px(vec2(p0.x, p.y), layer)) * 2.0 * r / max(p1.x - p0.x, 1e-6)",
                          "(hgt_px(vec2(p1.x, p.y), layer) - hgt_px(vec2(p0.x, p.y), layer))"),
                         ("shell/view3d_quadtree.gdshader",
                          "(hgt_px(vec2(p.x, p1.y), layer) - hgt_px(vec2(p.x, p0.y), layer)) * 2.0 * r / max(p1.y - p0.y, 1e-6)",
                          "(hgt_px(vec2(p.x, p1.y), layer) - hgt_px(vec2(p.x, p0.y), layer))")], "s"),
    "detail_ignored": ([("shell/view3d_quadtree.gd",
                         '_n = detail_verts(int(View3DGate.WORKLOADS[tier_key]["n"]), detail)',
                         '_n = int(View3DGate.WORKLOADS[tier_key]["n"])')], "k"),
    "no_rig_model": ([("shell/view3d_quadtree.gdshader", "bool rig = multi_sun > 0.5;", "bool rig = false;")], "l"),
}


def sync(proj: pathlib.Path) -> None:
    for d in ("shell", "tools"):
        for f in (PROJECT / d).rglob("*"):
            if f.suffix in (".gd", ".gdshader") and f.is_file():
                t = proj / f.relative_to(PROJECT)
                t.parent.mkdir(parents=True, exist_ok=True)
                shutil.copy(f, t)
    shutil.copy(PROJECT / "_view3d_light_probe.gd", proj / "_view3d_light_probe.gd")


def run(godot: str, proj: pathlib.Path, legs: str, res: str, out: pathlib.Path, extra: list) -> str:
    while True:
        try:
            LOCK.mkdir()
            break
        except FileExistsError:
            time.sleep(5)
    (LOCK / "owner").write_text(f"view3d_light_mutants.py pid {os.getpid()} {proj} {time.ctime()}")
    try:
        args = ["_view3d_light_probe.tscn", "--", "--out", str(out), "--legs", legs] + extra
        p = subprocess.Popen([godot, "--path", str(proj), "--resolution", res] + args,
                             stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding="utf-8", errors="replace")
        try:
            log, _ = p.communicate(timeout=1800)
        except subprocess.TimeoutExpired:
            p.kill()  # our own child only, by its handle
            log, _ = p.communicate()
            log += "\nFAIL harness: timed out\n"
        return log
    finally:
        (LOCK / "owner").unlink(missing_ok=True)
        LOCK.rmdir()


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("godot")
    ap.add_argument("project")
    ap.add_argument("out")
    ap.add_argument("--only")
    ap.add_argument("--res", default="1600x900")
    ap.add_argument("extra", nargs="*")
    a = ap.parse_args()
    proj = pathlib.Path(a.project)
    out = pathlib.Path(a.out)
    out.mkdir(parents=True, exist_ok=True)
    bad = 0
    for name, (edits, legs) in MUTANTS.items():
        if a.only and a.only not in name.split(",") and a.only != name:
            continue
        sync(proj)
        stale = False
        for rel, old, new in edits:
            t = proj / rel
            text = t.read_bytes().decode("utf-8").replace("\r\n", "\n")
            if text.count(old) != 1:
                print(f"MUTANT {name}: the literal occurs {text.count(old)} times in {rel}; the mutant is stale")
                stale = True
                break
            t.write_bytes(text.replace(old, new).encode("utf-8"))
        if stale:
            bad += 1
            continue
        log = run(a.godot, proj, legs, a.res, out / ("mut_" + name), a.extra)
        (out / f"mut_{name}.log").write_text(log, encoding="utf-8")
        fails = [ln for ln in log.splitlines() if ln.startswith("FAIL")]
        print(f"MUTANT {name} (legs {legs}): {'RED (killed)' if fails else 'GREEN (SURVIVED)'}  {len(fails)} failing; first: "
              f"{fails[0][:170] if fails else '-'}")
        bad += 0 if fails else 1
    sync(proj)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
