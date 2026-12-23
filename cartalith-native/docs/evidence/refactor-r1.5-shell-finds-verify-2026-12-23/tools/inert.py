"""One hub run of a copy with an edit that does nothing, then the file put back. usage: inert.py <base|fix> <tag> <file> <kind>
kind: both (an unused variable and a function nobody calls), var, func, comment, tail (a comment as the last line)"""
import pathlib, subprocess, sys
which, tag, file, kind = sys.argv[1:5]
P = {"base": "C:/cw/s3v_run/cartalith-native/godot-project/", "fix": "C:/cw/shf_run/fix/godot-project/"}[which]
p = pathlib.Path(P + file); raw = p.read_bytes(); nl = b"\r\n" if b"\r\n" in raw else b"\n"
V = b"var _s3v_unused := 0"; F = b"func _s3v_never_called() -> int:" + nl + b"\treturn 1"
add = {"both": V + nl + nl + F + nl, "var": V + nl, "func": F + nl, "comment": b"## nothing" + nl}.get(kind)
new = raw.rstrip() + nl + nl + add
try:
    p.write_bytes(new); subprocess.run([sys.executable, "C:/cw/s3v_scr/fh.py", which, tag])
finally: p.write_bytes(raw)
assert p.read_bytes() == raw
