"""GT-func comparator (lane C): two `_func_shape_probe.gd` dumps, line by line, blind to line endings (a committed dump
checks out CRLF under core.autocrlf=true while a fresh one is LF). Prints every differing line and exits 1 on any
difference, 0 when equal; an empty dump is a failure, never a pass."""
import sys
def lines(p):
    return open(p, "rb").read().decode("utf-8").replace("\r", "").splitlines()
a, b = lines(sys.argv[1]), lines(sys.argv[2])
if not a or not b:
    print("FAIL: an empty dump"); sys.exit(1)
d = [(i + 1, x, y) for i, (x, y) in enumerate(zip(a, b)) if x != y]
for i, x, y in d:
    print(f"line {i}\n  - {x}\n  + {y}")
if len(a) != len(b):
    print(f"line counts differ: {len(a)} vs {len(b)}")
print(f"{len(a)} vs {len(b)} lines, {len(d)} differ")
sys.exit(1 if d or len(a) != len(b) else 0)
