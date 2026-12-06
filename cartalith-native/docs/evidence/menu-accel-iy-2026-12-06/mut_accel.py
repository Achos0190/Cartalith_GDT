# Named literal mutants for Ruling IY item 6, applied to the SCRATCH copy of dcc_widgets.gd (never the worktree), one desktop
# drive each (MV_ONLY=fix, MV_MENU=Window: its popup carries Ctrl+= and Ctrl+-). Exact-once replace; BUILD_ERROR apart from
# SURVIVED; the scratch file is restored in finally. A control run (no mutation) must be green first.
import subprocess, os, sys, pathlib
SC = pathlib.Path("C:/cw/iy_root/godot-project/shell/dcc_widgets.gd")
SRC = pathlib.Path("C:/cw/iy_wt/cartalith-native/godot-project/shell/dcc_widgets.gd")
G = "C:/Users/Vincent/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
orig = SRC.read_bytes()
MUT = [
 ("M1 engine accelerator colour left visible", 'popup.add_theme_color_override("font_accelerator_color", Color(0, 0, 0, 0))', 'popup.add_theme_color_override("font_accelerator_color", DccTheme.c("text_faint"))'),
 ("M2 draw hook never installed", "\t_hook_accel_draw(popup)\r\n\t## Re-applied", "\t## Re-applied"),
 ("M3 engine key name printed", "var t := DccTheme.key_name(accel)", "var t := OS.get_keycode_string(accel)"),
 ("M4 first row not half a separation down", "var y := gap / 2.0", "var y := 0.0"),
 ("M5 end padding dropped", "items.size.x - end_pad - w,", "items.size.x - w,"),
]
def drive():
    env = dict(os.environ, MV_ONLY="fix", MV_MENU="Window")
    r = subprocess.run(["python", "-I", "tools/_iy_fd.py", G, "--shell", "desktop", "res://tools/menu_visual_drive.gd", "--dll", "C:/cw/iy_target/debug/cartalith_godot.dll",
                        "--out", "C:/cw/iy_out/mut", "--root", "C:/cw/iy_root", "--timeout", "300"], cwd="C:/cw/iy_wt/cartalith-native", env=env, capture_output=True, text=True, encoding="utf-8", errors="replace")
    return r.returncode, r.stdout
try:
    SC.write_bytes(orig)
    rc, out = drive()
    print("CONTROL rc", rc, "ACCEL rows", out.count("MV|ACCEL|"), "FAIL lines", out.count("FAIL"), flush=True)
    for name, old, new in MUT:
        t = orig.decode("utf-8")
        assert t.count(old) == 1, (name, old)
        SC.write_bytes(t.replace(old, new).encode("utf-8"))
        rc, out = drive()
        status = "BUILD_ERROR" if "Parse Error" in out else ("KILLED" if rc != 0 and "ACCEL" in out else ("SURVIVED" if rc == 0 else "KILLED(other)"))
        first = next((l for l in out.splitlines() if "accelerator column" in l), "")
        print(name, "->", status, "|", first[:150], flush=True)
finally:
    SC.write_bytes(orig)
print("restored", SC.read_bytes() == orig)
