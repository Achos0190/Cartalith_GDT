"""FX-17b cases, headless, two processes on one scratch APPDATA. usage: ex.py <base|fix> <case...>"""
import os, pathlib, shutil, subprocess, sys
P = {"base": "C:/cw/s3v_run/cartalith-native/godot-project", "fix": "C:/cw/shf_run/fix/godot-project"}; G = r"C:\Users\Vincent\Godot\4.8-stable\Godot_v4.8-stable_win64_console.exe"
w = sys.argv[1]
for c in sys.argv[2:]:
    S = pathlib.Path("C:/cw/s3v_scr/ex")/f"{w}_{c}"; shutil.rmtree(S, ignore_errors=True); S.mkdir(parents=True); a = str(S)
    env = dict(os.environ, APPDATA=a, LOCALAPPDATA=a, TEMP=a, TMP=a, CARTALITH_CONFIG_PATH=a+"/cfg", RAYON_NUM_THREADS="3")
    for ph in ("write", "read"):
        try: r = subprocess.run([G, "--headless", "--path", P[w], "res://_s3v_ex.tscn", "--", "--case", c, "--phase", ph], env=env, capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=230); t = r.stdout + r.stderr; rc = r.returncode
        except subprocess.TimeoutExpired as e: t = str(e.stdout); rc = "TIMEOUT"
        (S/f"{ph}.log").write_text(t, encoding="utf-8"); print(f"-- {w} {c} {ph} exit {rc}")
        for l in t.splitlines():
            if l.startswith("LEX") or "SCRIPT ERROR" in l or "panicked" in l or "bind()" in l: print("  ", l[:260].encode("ascii", "replace").decode())
