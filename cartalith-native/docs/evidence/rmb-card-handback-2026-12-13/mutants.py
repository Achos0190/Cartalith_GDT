"""Mutants for the two desktop fixes of 2026-12-13 (README.md beside this file).

Each mutant is an exact-literal replace in a SCRATCH root's copy of a shell script (never the worktree), asserted to occur
exactly once, run through its drive on the desktop form by `run.sh`, and restored in `finally`. KILLED = the drive's log
ends `exit 1` (a FAIL line); SURVIVED = `exit 0`; NO_RESULT otherwise.
  python -I mutants.py <scratch root>   (a root fennara_drive.py --root made and imported; run.sh beside this file)
"""
import pathlib, subprocess, sys

ROOT = pathlib.Path(sys.argv[1])
HERE = pathlib.Path(__file__).resolve().parent
OUT = pathlib.Path("C:/cw/rmbt_out")
# Git for Windows' bash: a bare "bash" from Python resolves to WSL's launcher on this PC, which has no distribution.
BASH = "C:/Program Files/Git/usr/bin/bash.exe"
MUTANTS = [
    # context_card.gd: the right button's release is no longer handed back, so the ring stays open after the lift
    ("no_rmb_release", "shell/context_card.gd", "or (mb != null and mb.button_index == MOUSE_BUTTON_RIGHT))", "or false)",
     "ringdock_repaint_drive.gd"),
    # context_card.gd: right-button motion is no longer handed back, so no slot or dock chip is ever hovered
    ("no_rmb_motion", "shell/context_card.gd", "(mm != null and (mm.button_mask & MOUSE_BUTTON_MASK_RIGHT) != 0)", "false",
     "ringdock_repaint_drive.gd"),
    # viewport_host.gd: the resize no longer re-solves the camera, so the map slides under the pointer at x64
    ("no_resize_keep", "shell/viewport_host.gd", "\tresized.connect(_keep_view_centre_on_resize)\n", "\n",
     "town_title_drive.gd"),
]
for name, rel, old, new, drive in MUTANTS:
    path = ROOT / "godot-project" / rel
    orig = path.read_bytes()
    t = orig.decode("utf-8").replace("\r\n", "\n")
    assert t.count(old) == 1, (name, t.count(old))
    try:
        path.write_bytes(t.replace(old, new).encode("utf-8"))
        subprocess.run([BASH, str(HERE / "run.sh"), ROOT.name, "desktop", drive, "mut_" + name])
        log = (OUT / ("mut_%s.log" % name)).read_text(errors="replace")
        verdict = "KILLED" if "exit 1" in log else ("SURVIVED" if "exit 0" in log else "NO_RESULT")
        print(name, verdict, [l for l in log.splitlines() if l.startswith("FAIL")], flush=True)
    finally:
        path.write_bytes(orig)
    assert path.read_bytes() == orig
