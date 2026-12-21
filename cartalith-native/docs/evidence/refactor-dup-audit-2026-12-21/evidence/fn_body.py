"""Duplicate audit: print one Rust or GDScript function's text, for diffing two copies.

Usage: python -I fn_body.py <file> <fn_name> [nth]
Rust: from `fn <name>` to its matching brace. GDScript (.gd): from `func <name>` to the next line at the same or
lower indent. `nth` (default 1) picks the n-th definition in the file. Comment-only lines are dropped so a diff shows
code; nothing else is normalised.
"""
import re, sys
path, name = sys.argv[1], sys.argv[2]
nth = int(sys.argv[3]) if len(sys.argv) > 3 else 1
src = open(path, encoding="utf-8").read()
lines = src.split("\n")
if path.endswith(".gd"):
    idx = [i for i, l in enumerate(lines) if re.match(r"\s*(static\s+)?func\s+" + re.escape(name) + r"\s*\(", l)][nth - 1]
    ind = len(lines[idx]) - len(lines[idx].lstrip())
    out = [lines[idx]]
    for l in lines[idx + 1:]:
        if l.strip() and (len(l) - len(l.lstrip())) <= ind and not l.lstrip().startswith("#"):
            break
        out.append(l)
else:
    ms = list(re.finditer(r"\bfn\s+" + re.escape(name) + r"\s*[<(]", src))
    m = ms[nth - 1]
    j = src.index("{", m.end()); d = 0
    while True:
        c = src[j]
        if src.startswith("//", j):
            j = src.index("\n", j); continue
        if c == "{": d += 1
        elif c == "}":
            d -= 1
            if d == 0: break
        j += 1
    out = src[m.start():j + 1].split("\n")
for l in out:
    s = l.strip()
    if s.startswith("//") or s.startswith("#") and path.endswith(".gd"):
        continue
    print(l.rstrip())
