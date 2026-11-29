"""IA-3 / IA-4 mutants (Ruling IK): each turns a named check red, or the fix it guards protects nothing.

    python -I ia3_mut.py ROOT OUT            (ROOT: a scratch project made by the IA launcher; OUT: a run folder)

Each mutant is one exact literal replacement in one shell file (the literal must occur exactly once, or the mutant is
refused). The mutated file is copied into ROOT's project, parse-checked (a parse failure is BUILD_ERROR, never
KILLED), then the named run is made and the named FAIL text looked for. The worktree file is restored byte for byte in
a `finally`, and ROOT gets the restored copy back. Prints `MUT|<name>|KILLED|SURVIVED|BUILD_ERROR|...`.
  id     `Reset generation parameters` built on id 607 instead of 600: the dump diff (tools/ia3_dump_diff.py) must fail.
  alias  the "Find on map" alias line deleted from `CommandIndex.EXTRAS`: the drive's title count must fail.
  key    Fit world built with no accelerator: the drive's Ctrl+0 check must fail.
"""
import os, pathlib, shutil, subprocess, sys

SRC = pathlib.Path("C:/cw/ia3_wt/cartalith-native/godot-project")
GODOT = "C:/Users/Vincent/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
RUN = "C:/cw/ia3_scratch/run.sh"
BEFORE = pathlib.Path("C:/cw/ia3_wt/cartalith-native/docs/evidence/menu-reorg-ia2/dump_desktop.txt")

MUTANTS = [
    ("id", "shell/menus.gd", '_live(p, "Reset generation parameters", ID_EDIT_RESET_PARAMS)',
     '_live(p, "Reset generation parameters", ID_EDIT_RESET_PARAMS + 7)', "dump", "id 600"),
    ("alias", "shell/command_index.gd",
     '\t{"title": "Find on map", "blurb": "Now Edit \u25b8 Search\u2026 (Ctrl+F), the same dialog under the name it has on every form.", "group": "Edit", "alias": true, "runs": "menu:23"},\n',
     "", "drive", "the old title 'Find on map' is found once"),
    ("key", "shell/menus.gd", '_live(p, "Fit world", ID_WIN_FIT_WORLD, KEY_MASK_CTRL | KEY_0)',
     '_live(p, "Fit world", ID_WIN_FIT_WORLD)', "drive", "Ctrl+0 returned the zoom"),
]


def text(p):
    return pathlib.Path(p).read_text(encoding="utf-8", errors="replace") if pathlib.Path(p).exists() else ""


def fixed(s):
    try:
        return s.encode("cp1252").decode("utf-8")
    except (UnicodeEncodeError, UnicodeDecodeError):
        return s


def main(root, out):
    root, out = pathlib.Path(root), pathlib.Path(out)
    out.mkdir(parents=True, exist_ok=True)
    proj = root / "godot-project"
    for name, rel, old, new, kind, want in MUTANTS:
        path = SRC / rel
        orig = path.read_bytes()
        try:
            s = orig.decode("utf-8")
            # the worktree is CRLF; the literals are written with \n
            s_n = s.replace("\r\n", "\n")
            if s_n.count(old) != 1:
                print("MUT|%s|REFUSED|literal occurs %d times" % (name, s_n.count(old)))
                continue
            path.write_bytes(s_n.replace(old, new).replace("\n", "\r\n").encode("utf-8"))
            shutil.copy(path, proj / rel)
            chk = subprocess.run([GODOT, "--headless", "--path", str(proj), "--check-only", "--script", rel],
                                 capture_output=True, text=True, errors="replace", timeout=300)
            if "Parse Error" in chk.stdout + chk.stderr or "Failed to load" in chk.stdout + chk.stderr:
                print("MUT|%s|BUILD_ERROR" % name)
                continue
            tag = "mut_%s" % name
            if kind == "dump":
                subprocess.run(["sh", RUN, str(root), str(out), "res://tools/ia0_menu_dump.gd", tag, "desktop"], timeout=1200)
                d = subprocess.run([sys.executable, "-I", str(SRC / "tools" / "ia3_dump_diff.py"), str(BEFORE), str(out / (tag + ".txt")), "desktop"],
                                   capture_output=True, text=True, encoding="utf-8")
                (out / (tag + "_diff.txt")).write_text(d.stdout, encoding="utf-8")
                hits = [l for l in d.stdout.splitlines() if "DIFF|FAIL" in l and want in l]
            else:
                subprocess.run(["sh", RUN, str(root), str(out), "res://tools/ia3_menu_drive.gd", tag, "desktop", "IA2_FORM=desktop"], timeout=1800)
                hits = [l for l in fixed(text(out / (tag + ".txt"))).splitlines() if "IA3|FAIL|" in l and want in l]
            print("MUT|%s|%s|%s" % (name, "KILLED" if hits else "SURVIVED", hits[0] if hits else "no FAIL naming '%s'" % want))
        finally:
            path.write_bytes(orig)
            shutil.copy(path, proj / rel)
    return 0


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    sys.exit(main(sys.argv[1], sys.argv[2]))
