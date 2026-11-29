"""Run tools/coast_export_raster_drive.gd in the real shell on one form, from this lane's own scratch root, optionally under one
literal mutant of the scratch copy of shell/export_overlay.gd (exact replace, occurs exactly once, BUILD_ERROR kept apart from
SURVIVED, restored from its own bytes in a `finally` and hash-checked).
  python -I run_drive.py <form> <dll> <root> <out> [mutant]
"""
import hashlib, pathlib, subprocess, sys
G = "C:/Users/Vincent/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
FD = pathlib.Path(__file__).resolve().parents[3] / "tools" / "fennara_drive.py"
M = {
 "run_passes_null": ('borders, export_province_texture(bridge, opts.get("content", {}), borders))', "borders, null)"),
 "setup_ignores_override": ("province_tex if i == 1 else null)", "null)"),
 "coast_flag_forced_on": ('bridge.province_boundary_texture(bool(content.get("coast", false)))', "bridge.province_boundary_texture(true)"),
}
form, dll, root, out = sys.argv[1:5]
mut = sys.argv[5] if len(sys.argv) > 5 else ""
cmd = [sys.executable, "-I", str(FD), G, "--shell", form, "res://tools/coast_export_raster_drive.gd", "--dll", dll, "--out", out, "--root", root, "--timeout", "400"]
if not mut:
    sys.exit(subprocess.run(cmd).returncode)
p = pathlib.Path(root) / "godot-project" / "shell" / "export_overlay.gd"
assert p.exists(), "run once without a mutant first so the scratch root exists"
orig = p.read_bytes(); h0 = hashlib.sha256(orig).hexdigest(); text = orig.decode("utf-8")
old, new = M[mut]
assert text.count(old) == 1, f"BUILD_ERROR: {old!r} occurs {text.count(old)} times"
try:
    p.write_bytes(text.replace(old, new).encode("utf-8"))
    r = subprocess.run(cmd, capture_output=True, text=True, encoding="utf-8", errors="replace")
    # a failed export is not a kill: only a measured bar going red counts
    fails = [l for l in r.stdout.splitlines() if l.startswith("FAIL") and not l.startswith("FAIL  export wrote")]
    if any(l.startswith("FAIL  export wrote") for l in r.stdout.splitlines()): fails = []; r.stdout = r.stdout.replace("RESULT fails=", "NO-EXPORT ")
    ran = "RESULT fails=" in r.stdout
    print(f"MUTANT {mut} on {form}: {'KILLED' if fails and ran else ('SURVIVED' if ran else 'BUILD_ERROR/NO RESULT')}")
    print("\n".join(l[:200] for l in fails))
finally:
    p.write_bytes(orig)
    assert hashlib.sha256(p.read_bytes()).hexdigest() == h0, "RESTORE FAILED"
