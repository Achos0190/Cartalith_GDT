"""FX-06 GT-lint comparator: unique (lint, file, message) with multiplicity over (line, column), new minus R0. Line numbers
are left out of the comparison because this change moves lines. Usage: clippy_cmp.py <r0 json> <new json>"""
import json, sys, collections
def load(p):
    s = set()
    for l in open(p, encoding="utf-8", errors="replace"):
        if not l.startswith("{"): continue
        m = json.loads(l)
        if m.get("reason") != "compiler-message": continue
        m = m["message"]; sp = next((x for x in m["spans"] if x["is_primary"]), None)
        if not sp or not m["code"]: continue
        s.add((m["code"]["code"], sp["file_name"].replace("\\", "/"), sp["line_start"], sp["column_start"], m["message"]))
    return s
a, b = load(sys.argv[1]), load(sys.argv[2])
k = lambda s: collections.Counter((x[0], x[1], x[4]) for x in s)
print("R0 unique", len(a), "now", len(b))
for x, n in sorted((k(b) - k(a)).items()): print("NEW", n, x)
for x, n in sorted((k(a) - k(b)).items()): print("GONE", n, x)
