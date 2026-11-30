"""Runs `town_title_drive.gd` (Ruling IN item 4) and the mutants that must turn it red.

Each mutant is one exact-literal replace (it must occur exactly once) in the SCRATCH copy the launcher runs, never in the
repository; the file is restored in a `finally` and checked byte for byte. A mutant the drive still passes is SURVIVED; one
whose literal does not occur once is NOT_APPLIED (a stale literal, its own failure). Every run gets a fresh APPDATA whose
projects root is inside the scratch, so no save can land in the user's home folder.

  python -I town_title_mutants.py GODOT DLL SCRATCH_ROOT OUT_DIR FORM clean            # the four phases, unmutated
  python -I town_title_mutants.py GODOT DLL SCRATCH_ROOT OUT_DIR FORM [mutant-name ...]  # named mutants (default: all)

`clean` runs edit then reopen (reopen reads what edit saved) and exits 1 if any phase has a FAIL line.
"""
import os, pathlib, shutil, subprocess, sys

HERE = pathlib.Path(__file__).resolve()
DRIVER = HERE.parent / "fennara_drive.py"
OV = "map_overlay.gd"
# name -> (file in godot-project, literal, replacement, phases to run, the check that must go red)
MUTANTS = {
    # the Label tool does not see the town plan's title (the state before Ruling IN item 4)
    "title_unpicked": (OV, "\tvar tk := town_title_key_at(gx, gy)\n\treturn tk if tk != \"\" else pin_name_key_at(gx, gy)",
        "\treturn pin_name_key_at(gx, gy)", ["edit"], "T1 "),
    # a moved name does not move its title
    "title_ignores_move": (OV, "\tif moved:\n\t\tout[\"title_center\"]", "\tif false:\n\t\tout[\"title_center\"]", ["edit", "reopen"], "T2c"),
    # a resized name does not resize its title
    "title_ignores_size": (OV, "if bool(nrow.get(\"edited\", false)) and String(nrow.get(\"size_mode\", \"\")) == \"fixed\":\n\t\tout[\"title_px\"]",
        "if false:\n\t\tout[\"title_px\"]", ["edit"], "T3b"),
    # a hidden name still draws its title
    "title_ignores_hidden": (OV, "return {\"layout\": out, \"titled\": not bool(nrow.get(\"hidden\", false))}", "return {\"layout\": out, \"titled\": true}",
        ["edit"], "T4 "),
    # the town layer's camera zoom is not handed to the title: its gate and size are judged in local px again (it never drew)
    "title_k_missing": (OV, "\tout[\"title_k\"] = maxf(_camera_zoom, 0.001)\n", "", ["edit"], "setup: zoomed"),
    # the place keys are not read: the title sits at the town box's corner at the width-derived size, drawn and picked
    "title_keys_unread": ("shell/urban_layout_look.gd", "\tif layout.has(\"title_center\"):\n", "\tif false:\n", ["edit", "reopen"], "T2c"),
}


def fresh_appdata(root):
    r = pathlib.Path(root)
    for d in ("appdata", "localappdata", "worlds"):
        shutil.rmtree(r / d, ignore_errors=True)
        (r / d).mkdir(exist_ok=True)
    (r / "appdata" / "cartalith_settings.cfg").write_text('[storage_roots]\n\nprojects="%s"\n' % (r / "worlds").as_posix())


def run_phase(godot, dll, root, out, form, phase):
    env = dict(os.environ, TT_PHASE=phase, TT_SHOTS=str(pathlib.Path(out) / "shots"))
    p = subprocess.run([sys.executable, "-I", str(DRIVER), godot, "--shell", form, "res://tools/town_title_drive.gd",
                        "--dll", dll, "--out", str(pathlib.Path(out) / phase), "--root", root, "--timeout", "900"],
                       capture_output=True, text=True, encoding="utf-8", errors="replace", env=env)
    (pathlib.Path(out)).mkdir(parents=True, exist_ok=True)
    (pathlib.Path(out) / ("%s_%s_stdout.txt" % (form, phase))).write_text(p.stdout, encoding="utf-8")
    return p.stdout.splitlines()


def main():
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")   # result lines quote the drive's own text
    godot, dll, root, out, form = sys.argv[1:6]
    names = sys.argv[6:] or list(MUTANTS)
    if names[0] == "clean":
        bad = 0
        fresh_appdata(root)
        # `clean edit` (or any subset, in order) runs only those phases; reopen reads what edit saved
        for phase in (names[1:] or ("edit", "reopen")):
            lines = run_phase(godot, dll, root, str(pathlib.Path(out) / form), form, phase)
            fails = [l for l in lines if l.startswith("FAIL") or "SCRIPT ERROR" in l]
            summary = [l for l in lines if "town title drive" in l]
            print(form, phase, summary[-1] if summary else "(no summary line: the run did not finish)", "fails:", len(fails))
            for l in fails:
                print("   ", l[:200])
            bad += len(fails) + (0 if summary else 1)
        sys.exit(1 if bad else 0)
    results = {}
    for name in names:
        rel, old, new, phases, must = MUTANTS[name]
        f = pathlib.Path(root) / "godot-project" / rel
        raw = f.read_bytes()
        src = raw.decode("utf-8").replace("\r\n", "\n")
        if src.count(old) != 1:
            results[name] = "NOT_APPLIED (literal occurs %d times)" % src.count(old)
            continue
        fresh_appdata(root)
        try:
            mutated = src.replace(old, new)
            f.write_bytes((mutated.replace("\n", "\r\n") if b"\r\n" in raw else mutated).encode("utf-8"))
            lines = []
            for phase in phases:
                lines += run_phase(godot, dll, root, str(pathlib.Path(out) / form / ("mut_" + name)), form, phase)
            fails = [l for l in lines if l.startswith("FAIL")]
            red = [l for l in fails if l.startswith("FAIL  " + must)]
            results[name] = ("KILLED by %s" % red[0][:110]) if red else ("KILLED (other check) %s" % fails[0][:110] if fails else "SURVIVED")
        finally:
            f.write_bytes(raw)
        assert f.read_bytes() == raw
    for k, v in results.items():
        print("%-22s %s" % (k, v))
    sys.exit(0 if all(v.startswith("KILLED by") for v in results.values()) else 1)


if __name__ == "__main__":
    main()
