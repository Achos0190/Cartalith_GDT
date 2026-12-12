"""Mutant for `tools/icon_move_drive.gd`: takes away what keeps the Context panel's Icon page current after the Move row's
destination click, in a SCRATCH copy of the shell (never the tree), and the drive must go red on M4. Exact-literal replace,
occurs-exactly-once asserted, restored in a `finally`; a run that cannot start is reported apart from a survivor.

  python -I icon_move_mutant.py GODOT DLL ROOT OUT FORM [names...]

ROOT is a fennara_drive scratch root (its `godot-project` copy is what gets mutated); run the drive once first. FORM is a
fennara_drive form name. The drive's own env (`TG_PACK`) is defaulted by fennara_drive to the fixture pack.
"""
import pathlib, subprocess, sys

LF, CRLF = chr(10), chr(13) + chr(10)
DRIVE = pathlib.Path(__file__).resolve().parents[2] / "tools" / "fennara_drive.py"

# name: (the check that must go FAIL, [(file under godot-project, exact text, replacement), ...])
MUTANTS = {
    # Two things keep the page current after the Move row's destination click: the click also hits the icon at its new cell,
    # which selects it again, and `RightDock`'s selection path (`on_icon_selected` or `select`) re-reads the row. This takes
    # away the re-read on both, so the page keeps the row it captured before the move and `_live_icon()` calls the moved icon
    # deleted (the drag's old fault, `touch_grab_mutants.py`'s `reselect`). `_icon_data` is still taken on the first
    # selection, so M0 holds and only M4 can go red.
    "stale_row": ("M4 ", [
        ("shell/right_dock.gd", "\t_icon_index = index\n\t_icon_data = data\n", "\t_icon_index = index\n"),
        ("shell/right_dock.gd", "\t\t\t\t_icon_data = ic\n",
         "\t\t\t\tif _icon_index != id or _icon_data.is_empty():\n\t\t\t\t\t_icon_data = ic\n"),
    ]),
}


def main(godot, dll, root, out, form, names):
    proj = pathlib.Path(root) / "godot-project"
    assert proj.exists(), "run the drive once first so the scratch copy exists"
    bad = 0
    for name in names or list(MUTANTS):
        want, edits = MUTANTS[name]
        saved = {}
        try:
            for rel, old, new in edits:
                f = proj / rel
                saved.setdefault(rel, f.read_bytes())
                txt = f.read_bytes().decode("utf-8")
                if CRLF in txt:   # the file's own line endings (MISTAKES.md: text-mode edits from Python on Windows)
                    old, new = old.replace(LF, CRLF), new.replace(LF, CRLF)
                assert txt.count(old) == 1, f"{name}: literal occurs {txt.count(old)} times in {rel}"
                f.write_bytes(txt.replace(old, new).encode("utf-8"))
            r = subprocess.run([sys.executable, "-I", str(DRIVE), godot, "--shell", form, "res://tools/icon_move_drive.gd",
                                "--dll", dll, "--out", f"{out}/{name}", "--root", root, "--timeout", "400"],
                               capture_output=True, text=True, encoding="utf-8", errors="replace")
            lines = r.stdout.splitlines()
            red = [l for l in lines if l.startswith("FAIL") and want in l]
            ran = any("icon move drive" in l for l in lines)
            verdict = "KILLED" if red else ("SURVIVED" if ran else "BUILD_ERROR")
            if verdict != "KILLED":
                bad += 1
            print(f"{name}: {verdict}  {red[0] if red else ''}")
            if verdict == "BUILD_ERROR":
                print("\n".join(lines[-15:]))
        finally:
            for rel, orig in saved.items():
                (proj / rel).write_bytes(orig)
                assert (proj / rel).read_bytes() == orig
    return bad


if __name__ == "__main__":
    a = sys.argv[1:]
    sys.exit(1 if main(a[0], a[1], a[2], a[3], a[4], a[5:]) else 0)
