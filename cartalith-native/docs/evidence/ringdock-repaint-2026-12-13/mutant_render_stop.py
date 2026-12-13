"""Mutant for ringdock_repaint_drive.gd: after a ring pick, drawing stops (the Pad's symptom, modelled by turning
the render loop off). Applied to the SCRATCH copy only, exact literal, occurs once, restored in finally."""
import subprocess, sys, pathlib
f = pathlib.Path("C:/cw/rr_scratch/godot-project/shell/context_broker.gd")
old = "\t_sync_card_ring_clear()\n\tif cb.is_valid():\n\t\tcb.call()\n\treturn was_open\n"
new = "\t_sync_card_ring_clear()\n\tif cb.is_valid():\n\t\tcb.call()\n\t\tRenderingServer.render_loop_enabled = false\n\treturn was_open\n"
src = f.read_bytes().decode("utf-8")
if "\r\n" in src:  # the scratch copy is CRLF (git checkout on Windows)
    old, new = old.replace("\n", "\r\n"), new.replace("\n", "\r\n")
assert src.count(old) == 1, "LITERAL_NOT_ONCE"
try:
    f.write_bytes(src.replace(old, new).encode("utf-8"))
    r = subprocess.run(sys.argv[1:], capture_output=True, text=True, encoding="utf-8", errors="replace")
    out = r.stdout + r.stderr
    print("\n".join(l for l in out.splitlines() if l.startswith(("ok", "FAIL", "RINGDOCK", "frames:"))))
    print("MUTANT", "KILLED" if "RINGDOCK REPAINT FAIL" in out else ("BUILD_ERROR" if "RINGDOCK" not in out else "SURVIVED"))
finally:
    f.write_bytes(src.encode("utf-8"))
