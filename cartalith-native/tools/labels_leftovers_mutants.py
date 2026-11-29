"""Mutants that must turn `hand_labels_drive.gd` / `stale_cue_drive.gd` red (labels leftovers, 2026-11-29).
Same discipline as generated_labels_mutants.py: each is one exact-literal replace (it must occur exactly once) in the SCRATCH copy
the launcher runs, never the repository; restored in a `finally`. SURVIVED = the drive stayed green; NOT_APPLIED = a stale literal.
  python -I labels_leftovers_mutants.py GODOT DLL SCRATCH_ROOT OUT_DIR form [mutant-name ...]
The scratch root must already hold the tree under test (the launcher reuses it; refresh it by copying the files in)."""
import os, pathlib, shutil, subprocess, sys

DRIVER = pathlib.Path(__file__).resolve().parent / "fennara_drive.py"
CW = "shell/workspaces/cartography_workspace.gd"
EB = "shell/engine_bridge.gd"
# name -> (drive, phases, file, literal, replacement, the check that must go red)
MUTANTS = {
    # the drawn-box pick never hits: the click falls to New label again
    "hand_box_never_hits": ("hand_labels_drive", [""], "map_overlay.gd", "\tvar i := _drawn_label_row_at(gx, gy)\n\tif i < 0 or bool(",
        "\tvar i := -1\n\tif i < 0 or bool(", "H1"),
    # the touch grab no longer recognises the selected hand-placed name: a finger on it pans the map instead of moving it
    "hand_no_touch_grab": ("hand_labels_drive", [""], CW, "if app.viewport.overlay.hand_label_index_at(gx, gy) == sel:",
        "if false:", "H2"),
    # the shell's pick forgets the live-cull / zoom-floor / fade skips: an undrawn name answers a tap (labels_hit_drive.gd)
    "pick_ignores_undrawn": ("labels_hit_drive", [""], "map_overlay.gd",
        "\t\tif String(lb[\"text\"]).is_empty() or _label_hidden(lb):\n\t\t\tcontinue\n\t\tif not interior.has_point(_point_to_screen(Vector2(lb[\"x\"], lb[\"y\"]), rect)):\n\t\t\tcontinue\n\t\tif _label_local_box(lb, rect).grow(pad_local)",
        "\t\tif String(lb[\"text\"]).is_empty():\n\t\t\tcontinue\n\t\tif not interior.has_point(_point_to_screen(Vector2(lb[\"x\"], lb[\"y\"]), rect)):\n\t\t\tcontinue\n\t\tif _label_local_box(lb, rect).grow(pad_local)", "undrawn"),
    # the draft-restore emit comes back after world_loaded: the flag is set again once the labelling pass cleared it
    "stale_emit_after_load": ("stale_cue_drive", ["", "reopen"], EB,
        "\t\t_set_dirty(false)\n\t\t## The dials moved to whatever the save carried, so anything reading\n\t\t## `param_get` has to re-read them.\n\t\t_read_param_table()\n",
        "\t\t_set_dirty(false)\n\t\t_read_param_table()\n\t\tif last_open_restored.has(\"sculpt draft\"):\n\t\t\tsculpt_draft_changed.emit()\n", "S1"),
    # a real sculpt no longer flags the labels stale (the fix over-hid it)
    "stale_never_set": ("stale_cue_drive", ["", "reopen"], CW, "\t\t_label_terrain_stale = true\n\t\t_refresh_label_gen_cue())",
        "\t\t_refresh_label_gen_cue())", "S2"),
}


def main():
    godot, dll, root, out, form = sys.argv[1:6]
    names = sys.argv[6:] or list(MUTANTS)
    results = {}
    for name in names:
        drive, phases, rel, old, new, must = MUTANTS[name]
        f = pathlib.Path(root) / "godot-project" / rel
        src = f.read_text(encoding="utf-8")
        if src.count(old) != 1:
            results[name] = "NOT_APPLIED (literal occurs %d times)" % src.count(old)
            continue
        r = pathlib.Path(root)
        shutil.rmtree(r / "worlds", ignore_errors=True)
        (r / "worlds").mkdir(exist_ok=True)
        fails = []
        try:
            f.write_text(src.replace(old, new), encoding="utf-8")
            for ph in phases:
                env = dict(os.environ, STALE_PHASE=ph, STALE_SHOTS=str(pathlib.Path(out) / name / "frames"), HAND_SHOTS=str(pathlib.Path(out) / name / "frames"))
                p = subprocess.run([sys.executable, "-I", str(DRIVER), godot, "--shell", form, "res://tools/%s.gd" % drive,
                                    "--dll", dll, "--out", str(pathlib.Path(out) / name), "--root", root, "--timeout", "1200"],
                                   capture_output=True, text=True, encoding="utf-8", errors="replace", env=env)
                fails += [l for l in p.stdout.splitlines() if l.startswith("FAIL")]
            red = [l for l in fails if must in l]
            results[name] = ("KILLED by %s" % red[0][:100]) if red else ("KILLED (other check) %s" % fails[0][:90] if fails else "SURVIVED")
        finally:
            f.write_text(src, encoding="utf-8")
        assert f.read_text(encoding="utf-8") == src
    for k, v in results.items():
        print("%-24s %s" % (k, v))
    sys.exit(0 if all(v.startswith("KILLED") for v in results.values()) else 1)


if __name__ == "__main__":
    main()
