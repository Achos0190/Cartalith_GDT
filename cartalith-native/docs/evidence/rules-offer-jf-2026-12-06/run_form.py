"""Ruling JF drive launcher: fennara_drive.drive_shell with the brief's three forms (desktop 1600x900, tablet
1280x800 touch, phone 393x852 touch) and this lane's own scratch root. Usage: run_form.py FORM SCRIPT OUT [TIMEOUT]"""
import os, sys, pathlib
sys.path.insert(0, "C:/cw/jf_wt/cartalith-native/tools")
import fennara_drive as fd
fd.FORMS = {"desktop": ["--resolution", "1600x900"],
            "tablet": ["--resolution", "1280x800", "--", "--force-touch"],
            "phone": ["--resolution", "393x852", "--", "--force-touch"]}
GODOT = r"C:\Users\Vincent\AppData\Local\Microsoft\WinGet\Packages\GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe\Godot_v4.7.2-stable_win64_console.exe"
form, script, out = sys.argv[1], sys.argv[2], sys.argv[3]
timeout = int(sys.argv[4]) if len(sys.argv) > 4 else 600
os.environ["JF_OUT"] = out + "_files"
os.environ.setdefault("JF_SAVE", "C:/cw/jf_wt/cartalith-native/crates/cartalith-godot/tests/fixtures/project_384cap_512x328_2026-09-28.zip")
st, lines = fd.drive_shell(GODOT, form, script, "C:/cw/jf_target/debug/cartalith_godot.dll", "C:/cw/jf_drive", out, timeout)
sys.stdout.reconfigure(encoding="utf-8", errors="replace")
print(st["status"], st.get("error", "")); print(*lines, sep="\n")
sys.exit(0 if st["status"] == "completed" and not any("FAIL" in l or "SCRIPT ERROR" in l for l in lines) else 1)
