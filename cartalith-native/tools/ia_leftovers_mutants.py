"""Named literal mutants for the queue 5a leftovers (`tools/ia_leftovers_drive.gd`, 2026-12-01). Each replaces ONE literal that occurs
exactly once in the SCRATCH copy of the shell (never the repo), runs the drive on the form that guards it, and requires the named
check to be FAIL. SURVIVED = the guard is a decoration; BUILD_ERROR = the drive did not run (not a kill). Restores in `finally`.
Run `census:FORM` entries last: each is a full census (about 7 minutes). Sync the scratch first (`sync`), and never sync while a mutant runs. Usage:
  python ia_leftovers_mutants.py GODOT DLL ROOT [name ...]
"""
import sys, pathlib, subprocess
GODOT, DLL, ROOT = sys.argv[1], sys.argv[2], pathlib.Path(sys.argv[3])
REPO = pathlib.Path(__file__).resolve().parents[1] / "godot-project"
D = "res://tools/ia_leftovers_drive.gd"
S = "res://tools/stylus_landscape_drive.gd"   # run through vp_drive.py at 1600x960, density 2.8125 (form "vp")
M = [  # name, file, old, new, form, expected FAIL text
 ("no_accel", "shell/menus.gd", '_live(p, "Journey planner", ID_STORY_JOURNEY_PLANNER, STORY_PLANNER_ACCEL)', '_live(p, "Journey planner", ID_STORY_JOURNEY_PLANNER)', "desktop", "L1 the row's shipped accelerator is Shift+J"),
 ("handler_everywhere", "shell/app.gd", "event.shift_pressed and DccTheme.is_phone() \\", "event.shift_pressed \\", "desktop", "L1 app.gd's handler does not also answer"),
 ("handler_nowhere", "shell/app.gd", "event.shift_pressed and DccTheme.is_phone() \\", "event.shift_pressed and false \\", "phone", "L1 phone: app.gd still answers Shift+J"),
 ("no_source_rows", "shell/global_tools.gd", "	rows.append_array(_icon_source_rows(app, idx))\n", "", "desktop", "L2 a generated settlement icon offered Show settlement"),
 ("wrong_settlement", "shell/global_tools.gd", 'func() -> void: app.select("settlement", i)})\n\t\t\t\t\tbreak', 'func() -> void: app.select("settlement", 0)})\n\t\t\t\t\tbreak', "desktop", "L2 Show settlement selects the settlement at the icon's cell"),
 ("hand_placed_row", "shell/global_tools.gd", 'String(ic.get("origin", "")) != "generated":\n\t\treturn rows', 'false:\n\t\treturn rows', "desktop", "L2 a hand-placed icon on a settlement's cell has no Show row"),
 ("star_hidden", "shell/right_dock.gd", "	star.visible = ok\n", "	star.visible = false\n", "phone", "L3 the star is visible for a settlement"),
 ("star_any_kind", "shell/right_dock.gd", 'var ok := not subj.is_empty() and ContextNote.BINDABLE.has(String(subj.get("kind", "")))', "var ok := not subj.is_empty()", "phone", "L3 the star hides for a subject the bookmarks cannot hold"),
 ("star_no_toggle", "shell/dcc_shell.gd", '				call("toggle_bookmark", subj))', "				pass)", "phone", "L3 a real tap bookmarks the selection"),
 ("planner_not_arbitrated", "shell/dcc_shell.gd", "		tablet_arbitrate(planner)", "		pass", "census:tablet", "X: journey planner: no measured control blocks a touch drag"),
 ("two_columns_off", "shell/stylus_tester.gd", "grid.columns = 2 if size.x > size.y * LANDSCAPE_RATIO else 1", "grid.columns = 1", "vp", "row event ends inside the screen|row colour maps ends inside the screen"),
 ("no_reanchor", "shell/stylus_tester.gd", "\t\tt.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)\n", "\t\tpass\n", "vp", "row event ends inside the screen|a tap on Reset clears the span|inside the screen"),
]
def run(form):
    if form.startswith("census:"):   # the touch-scroll census (`shell_batch_b_census_drive.gd`) on a touch form, ~7 minutes
        r = subprocess.run([sys.executable, "-I", str(REPO.parent / "tools" / "fennara_drive.py"), GODOT, "--shell", form.split(":")[1], "res://tools/shell_batch_b_census_drive.gd", "--dll", DLL, "--root", str(ROOT), "--out", "C:/cw/census_out/mut_census", "--timeout", "1500"], capture_output=True, text=True, encoding="utf-8", errors="replace")
        return r.stdout
    if form == "vp":
        r = subprocess.run([sys.executable, "-I", str(REPO.parent / "tools" / "vp_drive.py"), GODOT, str(ROOT), S, "C:/cw/census_out/mut_vp", "edit", "1600x960", "2.8125"], capture_output=True, text=True, encoding="utf-8", errors="replace")
        return "completed\n" + r.stdout
    r = subprocess.run([sys.executable, "-I", str(REPO.parent / "tools" / "fennara_drive.py"), GODOT, "--shell", form, D, "--dll", DLL, "--root", str(ROOT), "--out", "C:/cw/census_out/mut", "--timeout", "150"], capture_output=True, text=True, encoding="utf-8", errors="replace")
    return r.stdout
def main():
    names = sys.argv[4:]
    for name, f, old, new, form, want in M:
        if names and name not in names: continue
        p = ROOT / "godot-project" / f; raw = p.read_bytes(); txt = raw.decode("utf-8")
        crlf = "\r\n" in txt; t = txt.replace("\r\n", "\n")
        if t.count(old) != 1: print(name, "BUILD_ERROR: literal occurs", t.count(old)); continue
        try:
            p.write_bytes(t.replace(old, new).replace("\n", "\r\n" if crlf else "\n").encode("utf-8"))
            out = run(form)
            if "completed" not in out: print(name, "BUILD_ERROR", out[:300]); continue
            hit = [l for l in out.splitlines() if l.strip().startswith("FAIL") and any(w in l for w in want.split("|"))]
            print(name, "KILLED" if hit else "SURVIVED", "|", hit[:1], flush=True)
        finally:
            p.write_bytes(raw)
main()
