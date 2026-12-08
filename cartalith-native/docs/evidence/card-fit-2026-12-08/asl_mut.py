"""Exact-literal mutant in the SCRATCH shell copy (never the worktree); restore in finally; KILLED when a FAIL line prints."""
import os, re, subprocess, sys
P = "C:/cw/asl_scratch/godot-project/shell/dcc_widgets.gd"
old, new = "\t\t_fit_card_height(dlg)\n", "\t\tpass\n"
raw = open(P, "rb").read(); crlf = b"\r\n" in raw
o = (old.replace("\n", "\r\n") if crlf else old).encode(); n = (new.replace("\n", "\r\n") if crlf else new).encode()
assert raw.count(o) == 1, raw.count(o)
try:
    open(P, "wb").write(raw.replace(o, n))
    for form in sys.argv[1:]:
        log = f"C:/cw/asl_out/mut_{form}.log"
        with open(log, "w") as fh:
            subprocess.run([sys.executable, "-I", "run.py", form, f"C:/cw/asl_out/mut_{form}"], cwd="C:/cw/asl_tools", env=dict(os.environ, NOSYNC="1"), stdout=fh, stderr=subprocess.STDOUT)
        txt = open(log, encoding="utf-8", errors="replace").read()
        fails = [l for l in txt.splitlines() if l.startswith("FAIL")]
        print(form, "KILLED" if fails else "SURVIVED", len(fails)); [print("  ", l[:200]) for l in fails[:6]]
finally:
    open(P, "wb").write(raw)
