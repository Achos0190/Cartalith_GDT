"""Exact-literal mutation of one file: argv = path, old, new. `\n` in old/new follows the file's own line endings."""
import sys
p, a, b = sys.argv[1:4]
s = open(p, encoding="utf-8", newline="").read()
nl = "\r\n" if "\r\n" in s else "\n"
a, b = a.replace("\n", nl), b.replace("\n", nl)
assert s.count(a) == 1, ("literal not found once", a)
open(p, "w", encoding="utf-8", newline="").write(s.replace(a, b))
