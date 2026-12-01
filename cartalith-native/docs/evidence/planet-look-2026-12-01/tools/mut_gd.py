import subprocess, sys
P = "C:/cw/pl_wt/cartalith-native/godot-project/shell/viewport_host.gd"
orig = open(P, encoding="utf-8").read()
MUT = [("LOD_REDROP_MAX 2 -> 0", "const LOD_REDROP_MAX := 2", "const LOD_REDROP_MAX := 0"),
       ("no _update_lod after drop", "		if again:\n			_update_lod()\n", "		if again:\n			pass\n"),
       ("redrop count never increments", "				_lod_redrops[key] = n + 1\n", "				_lod_redrops[key] = 0\n")]
try:
    for name, old, new in MUT:
        assert orig.count(old) == 1, name
        open(P, "w", encoding="utf-8", newline="").write(orig.replace(old, new))
        r = subprocess.run(["python", "-I", "run_probe.py", "C:/cw/pl_scr", "_lodredrop_probe", "300"], capture_output=True, text=True, cwd="C:/cw/pl_tools2", timeout=900)
        out = r.stdout
        res = [l for l in out.splitlines() if l.startswith("RESULT") or "FAIL" in l or "TIMEOUT" in l]
        print(("KILLED" if any("FAIL" in l or "failed" in l and "0 failed" not in l for l in res) else "SURVIVED"), name, res[:3])
        sys.stdout.flush()
finally:
    open(P, "w", encoding="utf-8", newline="").write(orig)
