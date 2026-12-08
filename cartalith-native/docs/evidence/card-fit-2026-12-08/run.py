"""Launcher: python -I run.py {jr|lm} FORM OUT [--text X] [--ui X] [--root R]  (my worktree, my dll, my scratch)."""
import sys, os, pathlib, argparse
sys.path.insert(0, "C:/cw/wt_cardfix/cartalith-native/tools")
import fennara_drive as fd
fd.FORMS.update({"desktop": ["--resolution", "1600x900"],
  "tablet": ["--resolution", "1700x1000", "--", "--force-touch", "--density=1.0"],
  "phone": ["--resolution", "393x852", "--", "--force-touch", "--density", "1.0"]})
ap = argparse.ArgumentParser()
ap.add_argument("which"); ap.add_argument("form"); ap.add_argument("out")
ap.add_argument("--text", default=""); ap.add_argument("--ui", default="")
ap.add_argument("--root", default="C:/cw/cardfix_scratch"); ap.add_argument("--timeout", type=int, default=400)
ap.add_argument("--mode", default="")
n = ap.parse_args()
args = list(fd.FORMS[n.form])
if n.ui:
    if "--" not in args: args.append("--")
    args += ["--ui-scale", n.ui]
key = n.form + ("_t" + n.text if n.text else "") + ("_u" + n.ui if n.ui else "")
fd.FORMS[key] = args
import shutil
if not os.environ.get("NOSYNC") and (pathlib.Path(n.root) / "godot-project").exists():   # my edits to the shell reach the scratch copy; mutant runs set NOSYNC
    shutil.copytree("C:/cw/wt_cardfix/cartalith-native/godot-project/shell", str(pathlib.Path(n.root) / "godot-project" / "shell"), dirs_exist_ok=True, ignore=shutil.ignore_patterns("*.uid"))
root = pathlib.Path(n.root); appdata = root / "appdata"; appdata.mkdir(parents=True, exist_ok=True)
(appdata / "cartalith_settings.cfg").write_text(("[text_size]\n\nscale=%s\n" % n.text) if n.text else "", encoding="utf-8")
GODOT = r"C:\Users\Vincent\AppData\Local\Microsoft\WinGet\Packages\GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe\Godot_v4.7.2-stable_win64_console.exe"
if n.which == "jr":
    script = "res://tools/jr_lock_drive.gd"
    os.environ["JR_SHOTS"] = n.out; os.environ["JR_TAG"] = "" if key == n.form else key[len(n.form):]
else:
    script = "res://tools/lm36_drive.gd"
    os.environ["LM36_SHOTS"] = n.out; os.environ["LM36_MODE"] = n.mode or ("tablet" if n.form == "tablet" else "phone" if n.form == "phone" else "desktop")
st, lines = fd.drive_shell(GODOT, key, script, "C:/cw/t_cardfix/debug/cartalith_godot.dll", str(root), n.out, n.timeout)
sys.stdout.reconfigure(encoding="utf-8", errors="replace")
print(st["status"], st.get("error", "")); print(*lines, sep="\n")
sys.exit(0 if st["status"] == "completed" and not any("FAIL" in l or "SCRIPT ERROR" in l for l in lines) else 1)
