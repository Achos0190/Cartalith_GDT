"""Mutants that must turn `generated_labels_drive.gd` red (owner report 2026-11-28, generated labels not editable).
Each mutant is one exact-literal replace (it must occur exactly once) in the SCRATCH copy the launcher runs, never in the
repository; the file is restored in a `finally`. A mutant the drive still passes is SURVIVED; one that cannot be applied
is NOT_APPLIED (a stale literal, which is its own failure).
  python -I generated_labels_mutants.py GODOT DLL SCRATCH_ROOT OUT_DIR [form] [mutant-name ...]
"""
import os, pathlib, shutil, subprocess, sys

HERE = pathlib.Path(__file__).resolve()
DRIVER = HERE.parent / "fennara_drive.py"
CW = "shell/workspaces/cartography_workspace.gd"
# name -> (file in godot-project, literal, replacement, the check that must go red)
MUTANTS = {
    # the cause: the engine's font-height square instead of the drawn box
    "engine_square_pick": (CW, "var ak := _auto_label_at(gx, gy)",
        "var ak := bridge.auto_label_hit(gx, gy, app.viewport.label_px_per_cell(), app.viewport.zoom(), app.viewport.overlay.undrawn_label_keys())",
        "G1"),
    # the drawn-box test never matches
    "box_never_hits": ("map_overlay.gd", "if _label_local_box(lb, rect).grow(pad_local).has_point(p):",
        "if false and _label_local_box(lb, rect).grow(pad_local).has_point(p):", "G1"),
    # a pressed generated label is not dragged
    "no_auto_drag": (CW, "\t\t\t_auto_drag = true\n", "\t\t\t_auto_drag = false\n", "G4"),
    # the selected label's form is opened on touch forms only (the desktop's dock stays on Style)
    "form_touch_only": (CW, "\topen_category(\"Labels\")\n\tif not DccTheme.is_phone()",
        "\tif DccTheme.is_touch():\n\t\topen_category(\"Labels\")\n\tif not DccTheme.is_phone()", "G2"),
    # an edited generated label is culled like any other (it vanishes under the name it was dropped on)
    "edited_culled": ("map_overlay.gd", "or bool(lb.get(\"edited\", false)):", "or false:", "G4c"),
    # the size slider leaves a `zoom` (water) name at the 8 px floor
    "size_stays_zoom": (CW, "_apply_auto_field(key, \"size\", v, {\"size_mode\": \"fixed\"})",
        "_apply_auto_field(key, \"size\", v)", "G5b"),
    # a press on a drawn name also selects the pin under it
    "pin_takes_label_tap": ("map_overlay.gd", "\tif label_tool_armed:\n", "\tif false:\n", "G1c"),
    # the class's practical size mode overrides the size the user set
    "class_mode_wins": ("map_overlay.gd", "if bool(lb[\"user_size_mode\"]):", "if false:", "G5b"),
}


def main():
    godot, dll, root, out = sys.argv[1:5]
    form = sys.argv[5] if len(sys.argv) > 5 else "desktop"
    names = sys.argv[6:] or list(MUTANTS)
    results = {}
    for name in names:
        rel, old, new, must = MUTANTS[name]
        f = pathlib.Path(root) / "godot-project" / rel
        src = f.read_text(encoding="utf-8")
        if src.count(old) != 1:
            results[name] = "NOT_APPLIED (literal occurs %d times)" % src.count(old)
            continue
        # a fresh APPDATA whose projects root is inside the scratch: the drive's save must never land in the user's home
        r = pathlib.Path(root)
        for d in ("appdata", "localappdata", "worlds"):
            shutil.rmtree(r / d, ignore_errors=True)
            (r / d).mkdir(exist_ok=True)
        (r / "appdata" / "cartalith_settings.cfg").write_text('[storage_roots]\n\nprojects="%s"\n' % (r / "worlds").as_posix())
        try:
            f.write_text(src.replace(old, new), encoding="utf-8")
            p = subprocess.run([sys.executable, "-I", str(DRIVER), godot, "--shell", form, "res://tools/generated_labels_drive.gd",
                                "--dll", dll, "--out", str(pathlib.Path(out) / name), "--root", root, "--timeout", "900"],
                               capture_output=True, text=True, encoding="utf-8", errors="replace")
            fails = [l for l in p.stdout.splitlines() if l.startswith("FAIL")]
            red = [l for l in fails if must in l]
            results[name] = ("KILLED by %s" % red[0][:90]) if red else ("KILLED (other check) %s" % fails[0][:90] if fails else "SURVIVED")
        finally:
            f.write_text(src, encoding="utf-8")
        assert f.read_text(encoding="utf-8") == src
    for k, v in results.items():
        print("%-22s %s" % (k, v))
    sys.exit(0 if all(v.startswith("KILLED") for v in results.values()) else 1)


if __name__ == "__main__":
    main()
