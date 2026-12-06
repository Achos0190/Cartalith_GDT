"""Runs the JF drive on desktop, tablet and phone, then one GUI mutant on desktop (exact literal in the SCRATCH app.gd,
occurs once, restored in finally): Update writes through bridge.param_write instead of the grouped undo, so the
"Edit > Undo names the update" and one-Ctrl+Z checks must go red."""
import subprocess, sys
PY = sys.executable
def run(form, out):
    r = subprocess.run([PY, "-I", "C:/cw/jf_scratch/run_form.py", form, "res://tools/rules_offer_drive.gd", out, "900"], capture_output=True, text=True, encoding="utf-8", errors="replace")
    return r.returncode, r.stdout
for form in ["desktop", "tablet", "phone"]:
    code, out = run(form, f"C:/cw/jf_out/{form}")
    print(f"=== {form} exit {code}"); print("\n".join(l for l in out.splitlines() if l.startswith(("FAIL", "RESULT", "form", "completed", "ok    both", "ok    the card"))), flush=True)
APP = "C:/cw/jf_drive/godot-project/shell/app.gd"
A = 'if not info.has("default") or not undo_groups.write_param(k, info["default"]):'
B = 'if not info.has("default") or not bool(bridge.param_write(k, info["default"]).get("ok", false)):'
src = open(APP, encoding="utf-8", newline="").read()
assert src.count(A) == 1
try:
    open(APP, "w", encoding="utf-8", newline="").write(src.replace(A, B))
    code, out = run("desktop", "C:/cw/jf_out/mutant")
    fails = [l for l in out.splitlines() if l.startswith("FAIL")]
    print("=== mutant (no grouped undo):", "KILLED" if fails else "SURVIVED", flush=True); print("\n".join(fails))
finally:
    open(APP, "w", encoding="utf-8", newline="").write(src)
