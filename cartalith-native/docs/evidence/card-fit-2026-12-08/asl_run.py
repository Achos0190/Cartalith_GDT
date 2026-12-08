"""Launcher: python -I run.py FORM OUT [--ui X] (worktree wt_asl, my dll copy, my scratch root)."""
import sys, os, pathlib, argparse, shutil
sys.path.insert(0, "C:/cw/wt_asl/cartalith-native/tools")
import fennara_drive as fd
fd.FORMS.update({"desktop": ["--resolution", "1600x900"],
  "tablet": ["--resolution", "1700x1000", "--", "--force-touch", "--density=1.0"],
  "phone": ["--resolution", "393x852", "--", "--force-touch", "--density", "1.0"]})
ap = argparse.ArgumentParser(); ap.add_argument("form"); ap.add_argument("out")
ap.add_argument("--root", default="C:/cw/asl_scratch"); ap.add_argument("--timeout", type=int, default=400)
n = ap.parse_args()
root = pathlib.Path(n.root)
if not os.environ.get("NOSYNC") and (root / "godot-project").exists():   # my shell edits reach the scratch copy; mutant runs set NOSYNC
    shutil.copytree("C:/cw/wt_asl/cartalith-native/godot-project/shell", str(root / "godot-project" / "shell"), dirs_exist_ok=True, ignore=shutil.ignore_patterns("*.uid"))
(root / "appdata").mkdir(parents=True, exist_ok=True)
(root / "appdata" / "cartalith_settings.cfg").write_text("", encoding="utf-8")
GODOT = r"C:\Users\Vincent\AppData\Local\Microsoft\WinGet\Packages\GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe\Godot_v4.7.2-stable_win64_console.exe"
os.environ["ASL_SHOTS"] = n.out
st, lines = fd.drive_shell(GODOT, n.form, "res://tools/asl_cards_drive.gd", "C:/cw/t_asl/debug/cartalith_godot.dll", str(root), n.out, n.timeout)
sys.stdout.reconfigure(encoding="utf-8", errors="replace")
print(st["status"], st.get("error", "")); print(*lines, sep="\n")
sys.exit(0 if st["status"] == "completed" and not any("FAIL" in l or "SCRIPT ERROR" in l for l in lines) else 1)
