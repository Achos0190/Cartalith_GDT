"""Mutants of `frame_gate.py`'s ROUNDING rule, in a scratch copy of the two tools: each must turn a named self-test BAD. rounding_mutants.py <R0 baseline_gui> <masks> <scratch folder>"""
import pathlib, shutil, subprocess, sys
T = pathlib.Path(__file__).resolve().parents[4] / "tools"; ref, masks, S = sys.argv[1], sys.argv[2], pathlib.Path(sys.argv[3])
M = [("px_25", "ROUNDING_PX = 24", "ROUNDING_PX = 25", "25 pixels"), ("px_23", "ROUNDING_PX = 24", "ROUNDING_PX = 23", "24 pixels"),
     ("step_2", ".max()) > 1:", ".max()) > 2:", "a letter.s stroke".replace(".", chr(39))), ("side_by_side", "(left & right).any() or ", "", "2 pixels side by side"),
     ("corners", " or (left[:-1] & right[1:]).any() or (left[1:] & right[:-1]).any()", "", "corner to corner"),
     ("silent", 'print(f"      ~ ROUNDING {m}")', "pass", "the case seen"), ("bytes_too", 'if probe == "viewerframe":\n        return BYTE\n    if probe == "declutter" and "_export_" in name:\n        return BYTE', "", "not for a byte frame")]
for name, a, b, line in M:
    shutil.rmtree(S, ignore_errors=True); S.mkdir(parents=True)
    for f in ("frame_gate.py", "frame_gate_selftest.py"): shutil.copy(T / f, S)
    s = (S / "frame_gate.py").read_text("utf-8"); assert s.count(a) == 1, (name, s.count(a)); (S / "frame_gate.py").write_text(s.replace(a, b), "utf-8")
    o = subprocess.run([sys.executable, "-I", str(S / "frame_gate_selftest.py"), "--ref", ref, "--masks", masks], capture_output=True, text=True, encoding="utf-8").stdout
    hit = [x for x in o.splitlines() if x.startswith("BAD") and line in x]; print(name, "KILLED" if hit else "SURVIVED", (hit or o.splitlines()[-1:] or ["no output"])[0][:120], flush=True)
shutil.rmtree(S, ignore_errors=True)
