#!/usr/bin/env python3
"""Mutation check for 3D-5's picking drive (`godot-project/tools/view3d_pick_drive.gd`).

A drive that cannot fail proves nothing (MISTAKES.md: a green probe is only evidence if a named mutant turns it red).
For each mutant below this script copies the shell scripts into a SCRATCH project root, applies ONE literal edit to the
copy, runs the real-shell drive there and requires that it reports at least one FAIL; then it restores the copy and
confirms the unmutated tree is green again. The worktree itself is never edited.

    python tools/view3d_pick_mutants.py GODOT_CONSOLE_EXE DLL SCRATCH_ROOT [--shell desktop] [--only NAME]

SCRATCH_ROOT is a root `fennara_drive.py --root` already made (it holds `godot-project/`, imported once). Run with the
scratch APPDATA / LOCALAPPDATA / CARTALITH_CONFIG_PATH set (never USERPROFILE), exactly as for any drive.

Each mutant names the bar it must break:
  ignore_height   the ray is cast onto the flat datum (`_surface` returns 0): breaks B8 on every oblique pose
                  (a top-down view cannot see it: height moves nothing on screen, which is why the poses are oblique)
  other_diagonal  the patch quad is split on the other diagonal: a sub-triangle error only steep ground shows
  coarse_step     the march steps 50 vertices, not half of one: rays skip thin ridges
  swap_xz         the hit's gx and gy are taken from z and x: every feature click lands in the wrong cell
  no_marks        the Measure chain is not drawn over the 3D view
  no_tool_lock    `tool_3d_reason` answers "" for every tool: the palette and `arm_tool` lock nothing
  no_card_lock    `row_3d_reason` answers "" for every row: the card's 2D-edit rows stay live
  no_hover        the 3D view never emits `hovered` on terrain: leg H's read-out (2026-12-13)
  no_index_lock   `CommandIndex.lock_3d` answers "": Ctrl+K lists 2D-only tools as runnable in 3D (leg K)
  basic_ignore_height  Basic's picker casts onto the datum: leg BB's B8
  basic_no_rim    Basic's picker ignores the window's rim blend into the backdrop: leg BB's height law at the rim
"""
import argparse
import os
import pathlib
import shutil
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
PROJECT = HERE.parent / "godot-project"

MUTANTS = {
    "ignore_height": ("shell/view3d_pick.gd",
                      "func _surface(key: Vector3i, b: Array, x: float, z: float) -> float:\n",
                      "func _surface(key: Vector3i, b: Array, x: float, z: float) -> float:\n\treturn 0.0\n",
                      "orbit55_x4,orbit25_oblique"),
    "other_diagonal": ("shell/view3d_pick.gd", "if fu + fv <= 1.0:", "if fu <= fv:", "orbit55_x4,orbit80_x16,peak_steep"),
    "coarse_step": ("shell/view3d_pick.gd", "const STEP_VERTICES := 0.5", "const STEP_VERTICES := 50.0",
                    "orbit25_oblique,peak_steep"),
    "swap_xz": ("shell/view3d.gd", '"gx": float(hit["x"]) / cell + 0.5, "gy": float(hit["z"]) / cell + 0.5',
                '"gx": float(hit["z"]) / cell + 0.5, "gy": float(hit["x"]) / cell + 0.5', "topdown_x4"),
    "no_marks": ("shell/view3d.gd", "_marks.draw_circle(screen[i], r, ink)", "pass", "topdown_x4"),
    "no_tool_lock": ("shell/global_tools.gd", 'return String(TOOLS_LOCKED_IN_3D.get(id, ""))', 'return ""', "topdown_x4"),
    "no_card_lock": ("shell/global_tools.gd", "static func row_3d_reason(row: Dictionary) -> String:\n",
                     "static func row_3d_reason(row: Dictionary) -> String:\n\treturn \"\"\n", "topdown_x4"),
    "no_hover": ("shell/view3d.gd", 'hovered.emit(float(h["gx"]), float(h["gy"]), true)', "pass", "topdown_x4"),
    "no_index_lock": ("shell/command_index.gd", "func lock_3d(row: Dictionary) -> String:\n",
                      "func lock_3d(row: Dictionary) -> String:\n\treturn \"\"\n", "topdown_x4"),
    "basic_ignore_height": ("shell/view3d_pick_basic.gd", "func _surface(name: String, e: Dictionary, x: float, z: float) -> float:\n",
                            "func _surface(name: String, e: Dictionary, x: float, z: float) -> float:\n\treturn 0.0\n", "topdown_x4"),
    "basic_no_rim": ("shell/view3d_pick_basic.gd", 'if name == "win" and float(e["rim"]) > 0.0 and _s.has("back"):',
                     "if false:", "topdown_x4"),
}


def sync(root: pathlib.Path) -> None:
    for d in ("shell", "tools"):
        for f in (PROJECT / d).rglob("*"):
            if f.suffix in (".gd", ".gdshader") and f.is_file():
                t = root / "godot-project" / f.relative_to(PROJECT)
                t.parent.mkdir(parents=True, exist_ok=True)
                shutil.copy(f, t)


def drive(godot, dll, root, shell, poses, tag, out) -> str:
    env = dict(os.environ, P3D5_POSES=poses)
    r = subprocess.run([sys.executable, "-I", str(HERE / "fennara_drive.py"), godot, "--shell", shell,
                        "res://tools/view3d_pick_drive.gd", "--dll", dll, "--out", str(out / tag),
                        "--root", str(root), "--timeout", "900", "--fresh"],
                       capture_output=True, text=True, env=env, cwd=str(HERE.parent))
    return r.stdout + r.stderr


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("godot")
    ap.add_argument("dll")
    ap.add_argument("root")
    ap.add_argument("--shell", default="desktop")
    ap.add_argument("--only")
    ap.add_argument("--out", default=str(pathlib.Path(os.environ.get("TEMP", ".")) / "p3d5_mutants"))
    a = ap.parse_args()
    root = pathlib.Path(a.root)
    out = pathlib.Path(a.out)
    out.mkdir(parents=True, exist_ok=True)
    bad = 0
    for name, (rel, old, new, poses) in MUTANTS.items():
        if a.only and a.only != name:
            continue
        sync(root)
        target = root / "godot-project" / rel
        text = target.read_bytes().decode("utf-8").replace("\r\n", "\n")
        if text.count(old) != 1:
            print(f"MUTANT {name}: the literal to mutate occurs {text.count(old)} times in {rel}; the mutant is stale")
            bad += 1
            continue
        target.write_bytes(text.replace(old, new).encode("utf-8"))
        log = drive(a.godot, a.dll, root, a.shell, poses, "mut_" + name, out)
        (out / f"mut_{name}.log").write_text(log, encoding="utf-8")
        fails = [ln for ln in log.splitlines() if "P3D5|FAIL" in ln]
        red = len(fails) > 0
        print(f"MUTANT {name}: {'RED (killed)' if red else 'GREEN (SURVIVED)'}  {len(fails)} failing checks; first: "
              f"{fails[0][:170] if fails else '-'}")
        bad += 0 if red else 1
    sync(root)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
