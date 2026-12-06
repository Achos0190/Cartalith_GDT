"""GDScript mutants of the world-timeline prompt, graded by world_timeline_drive.gd on the desktop shell. Each edits the
SCRATCH copy's shell/chronos_prompt.gd (exact literal, occurs once), runs the drive, restores in finally."""
import pathlib, subprocess, re

SCR = pathlib.Path("C:/cw/vtw_scratch/godot-project/shell/chronos_prompt.gd")
OLD = pathlib.Path("C:/cw/vtw_scratch/old_chronos_prompt.gd")  # origin/main's file: the owner's report reproduced
G = "C:/Users/Vincent/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
M = [
    ("gd1 pre-change prompt (no world row)", None, None),
    ("gd2 a world Link attaches a knowledge link", ' and linked_id.is_empty() and kind != "world":', " and linked_id.is_empty():"),
    ("gd3 a saved world target is not preselected", '\tif String(c.get("decided_kind", "")) == "world":\n\t\twant = 0\n', ""),
    ("gd4 a closed prompt is kept", "\t\tif not visible:\n\t\t\tqueue_free())", "\t\tpass)"),
]
orig = SCR.read_bytes()
for name, a, b in M:
    try:
        if a is None:
            SCR.write_bytes(OLD.read_bytes())
        else:
            t = orig.decode("utf-8")
            assert t.count(a) == 1, (name, t.count(a))
            SCR.write_bytes(t.replace(a, b).encode("utf-8"))
        r = subprocess.run(["python", "-I", "C:/cw/vtw_scratch/tools/fennara_drive.py", G, "--shell", "desktop",
                            "res://tools/world_timeline_drive.gd", "--dll", "C:/cw/tgt_vtworld/debug/cartalith_godot.dll",
                            "--out", "C:/cw/vtw_out/mut", "--root", "C:/cw/vtw_scratch", "--timeout", "600"],
                           capture_output=True, text=True, encoding="utf-8", errors="replace")
        out = r.stdout
        res = re.findall(r"RESULT .*", out)
        fails = [l for l in out.splitlines() if l.startswith("FAIL ")][:4]
        perr = "Parse Error" in out or "SCRIPT ERROR" in out
        verdict = "KILLED" if r.returncode != 0 else "SURVIVED"
        print(name, "->", verdict, res, fails, "(script error)" if perr else "", flush=True)
    finally:
        SCR.write_bytes(orig)
