"""Ruling JK item 2's shell mutants: exact-literal edits of the scratch copy's map_overlay.gd, one per label kind and one for
the export, each run through label_glow_drive.gd on desktop; restored in a finally. A mutant is KILLED when the run prints
the FAIL lines named (and SURVIVED when it does not); a literal not found exactly once is a BUILD_ERROR, never a pass."""
import os, pathlib, subprocess, sys
R = pathlib.Path("C:/cw/glow_scratch/root/godot-project/map_overlay.gd")
G = sys.argv[1]
MUT = {
 "settlement": ('\tif _label_key_selected(String(_pin_name_row(s).get("key", ""))):\n\t\tDccTheme.draw_label_glow',
                '\tif false:\n\t\tDccTheme.draw_label_glow', "settlement S2"),
 "region": ('\t\t\tif _label_key_selected(String(lb.get("key", ""))):\n\t\t\t\t_sel_label_rows[li] = true',
            '\t\t\tif false:\n\t\t\t\t_sel_label_rows[li] = true', "region S2"),
 "hand": ('if _sel_label_keys.has("hand:%d" % rank):', 'if false:', "hand S2"),
 "river": ('\t\t\t_label_key_selected(String(row.get("key", ""))))', '\t\t\tfalse)', "river S2"),
 "export": ('\t_sel_label_keys = PackedStringArray()\n\t_sel_label_rows = {}', '\tpass', "E1"),
}
for name in (sys.argv[2:] or MUT):
    a, b, want = MUT[name]
    orig = R.read_text(encoding="utf-8")
    try:
        if orig.count(a) != 1:
            print(name, "BUILD_ERROR literal count", orig.count(a)); continue
        R.write_text(orig.replace(a, b), encoding="utf-8", newline="\n")
        env = dict(os.environ, GLOW_SHOTS=f"C:/cw/glow_scratch/mut_{name}")
        p = subprocess.run([sys.executable, "-I", "C:/cw/glow_scratch/fd.py", G, "--shell", "desktop",
                            "res://tools/label_glow_drive.gd", "--dll", "C:/cw/glow_scratch/cartalith_godot.dll", "--out",
                            f"C:/cw/glow_scratch/mutout_{name}", "--root", "C:/cw/glow_scratch/root", "--timeout", "900"],
                           capture_output=True, text=True, encoding="utf-8", errors="replace", env=env)
        fails = [l for l in p.stdout.splitlines() if l.startswith("FAIL")]
        hit = [l for l in fails if want in l]
        print(name, "KILLED" if hit else "SURVIVED", f"({len(fails)} failures)")
        for l in fails: print("   ", l[:220])
    finally:
        R.write_text(orig, encoding="utf-8", newline="\n")
