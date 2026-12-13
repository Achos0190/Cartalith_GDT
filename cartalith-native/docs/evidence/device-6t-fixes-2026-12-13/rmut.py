"""Rust literal mutant: apply exactly once, run one cargo test, restore in finally. Usage: rmut.py <file> <old> <new> <cargo args...>"""
import subprocess, sys, os
f, old, new = sys.argv[1], sys.argv[2], sys.argv[3]
src = open(f, encoding="utf-8", newline="").read()
assert src.count(old) == 1, src.count(old)
try:
    open(f, "w", encoding="utf-8", newline="").write(src.replace(old, new))
    r = subprocess.run(["cargo", "test"] + sys.argv[4:], capture_output=True, text=True, env=dict(os.environ, CARGO_TARGET_DIR="C:/cw/6t_target"), cwd="C:/cw/wt_6tfix/cartalith-native")
    out = r.stdout + r.stderr
    print("exit", r.returncode); print("\n".join(l for l in out.splitlines() if "test result" in l or "FAILED" in l or "panicked" in l)[:3000])
finally:
    open(f, "w", encoding="utf-8", newline="").write(src)
