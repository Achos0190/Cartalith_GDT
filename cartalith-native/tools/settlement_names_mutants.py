"""Runs `settlement_names_drive.gd` (Ruling IF) and the mutants that must turn it red.

Each mutant is one exact-literal replace (it must occur exactly once) in the SCRATCH copy the launcher runs, never in the
repository; the file is restored in a `finally` and checked byte for byte. A mutant the drive still passes is SURVIVED; one
whose literal does not occur once is NOT_APPLIED (a stale literal, its own failure). Every run gets a fresh APPDATA whose
projects root is inside the scratch, so no save can land in the user's home folder.

  python -I settlement_names_mutants.py GODOT DLL SCRATCH_ROOT OUT_DIR FORM clean            # the four phases, unmutated
  python -I settlement_names_mutants.py GODOT DLL SCRATCH_ROOT OUT_DIR FORM [mutant-name ...]  # named mutants (default: all)

`clean` runs edit, reopen, plain and plainreopen in order (reopen reads what edit saved, plainreopen what plain saved) and
exits 1 if any phase has a FAIL line.
"""
import os, pathlib, shutil, subprocess, sys

HERE = pathlib.Path(__file__).resolve()
DRIVER = HERE.parent / "fennara_drive.py"
OV = "map_overlay.gd"
CB = "shell/context_broker.gd"
# name -> (file in godot-project, literal, replacement, phases to run, the check that must go red)
MUTANTS = {
    # the Label tool's pick does not see the names the pins draw (the state before Ruling IF)
    "pin_name_unpicked": (OV, "\treturn pin_name_key_at(gx, gy)\n", "\treturn \"\"\n", ["edit"], "N1 "),
    # the pin draws the record's name whatever the label says
    "pin_ignores_rename": (OV, "name = \"\" if bool(nrow.get(\"hidden\", false)) else String(nrow.get(\"text\", name))",
        "name = \"\" if bool(nrow.get(\"hidden\", false)) else name", ["edit"], "N3b"),
    # a hidden name is still drawn
    "pin_ignores_hidden": (OV, "name = \"\" if bool(nrow.get(\"hidden\", false)) else String(nrow.get(\"text\", name))",
        "name = String(nrow.get(\"text\", name))", ["edit"], "N6b"),
    # a moved name is stepped around the pin as before
    "pin_ignores_move": (OV, "\t\t\tif moved:\n", "\t\t\tif false:\n", ["edit"], "N4c"),
    # the size the slider set is not used
    "pin_ignores_size": (OV, "label_px = maxi(1, int(round(float(nrow.get(\"size\", label_px)))))", "pass", ["edit"], "N5b"),
    # a press on the drawn name also goes to the pin under it
    "pin_takes_name_tap": (OV, "\tif label_tool_armed:\n", "\tif false:\n", ["edit"], "N1c"),
    # a press on the selected label (a drag's start) raises the phone's sheet and re-centres the map mid-drag (phone only)
    "reveal_on_every_press": ("shell/workspaces/cartography_workspace.gd", "\t\t\tif fresh:\n", "\t\t\tif true:\n", ["edit"], "N4b"),
    # an edited name that fits nowhere is dropped from the map (needs a world where the resized name has no room)
    "edited_name_dropped": (OV, "if placed == null and not cands.is_empty() and bool(nrow.get(\"edited\", false)):", "if false:",
        ["edit"], "N5b"),
    # Ruling IF leftover: CIVIL does not re-read the name rows after a place edit (the pin then draws the record's name with
    # no row, unpickable, until the next labelling pass); the engine half (`sync_pin_name`) is mutated in its own dll
    "civ_names_not_reread": ("shell/workspaces/civilization_workspace.gd",
        "\tapp.viewport.overlay.set_settlement_names(bridge.settlement_name_rows())\n", "\tpass\n", ["placeedit"], "E2 "),
    # CARTO does not re-read its label list after a place edit, so its form keeps the key the rename retired
    "carto_keeps_retired_key": ("shell/workspaces/cartography_workspace.gd",
        "\tapp.place_editor_window.place_changed.connect(_rebuild_label_panel)\n", "\tpass\n", ["placeedit"], "E2b"),
    # the right-click card asks the engine's font-height square again
    "card_engine_square": (CB, "app.viewport.overlay.hand_label_indices_at(gx, gy)",
        "bridge.label_pick_all(gx, gy, px_per_cell, zoom)", ["plain", "plainreopen"], "C1 "),
}


def fresh_appdata(root):
    r = pathlib.Path(root)
    for d in ("appdata", "localappdata", "worlds"):
        shutil.rmtree(r / d, ignore_errors=True)
        (r / d).mkdir(exist_ok=True)
    (r / "appdata" / "cartalith_settings.cfg").write_text('[storage_roots]\n\nprojects="%s"\n' % (r / "worlds").as_posix())


def run_phase(godot, dll, root, out, form, phase):
    env = dict(os.environ, SN_PHASE=phase, SN_SHOTS=str(pathlib.Path(out) / "shots"))
    p = subprocess.run([sys.executable, "-I", str(DRIVER), godot, "--shell", form, "res://tools/settlement_names_drive.gd",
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
        # `clean edit` (or any subset, in order) runs only those phases; a phase reads what the one before it saved
        for phase in (names[1:] or ("edit", "reopen", "plain", "plainreopen")):
            if phase == "plain":
                fresh_appdata(root)   # the plain save must be the only world, and carry no labels document
            lines = run_phase(godot, dll, root, str(pathlib.Path(out) / form), form, phase)
            fails = [l for l in lines if l.startswith("FAIL") or "SCRIPT ERROR" in l]
            summary = [l for l in lines if "settlement names drive" in l]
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
