"""Compare the `geom_*.tsv` rect dumps `_fx12p_probe.gd` wrote on the tree before and after (window by window, and the shell with no
window open).  python -I geom_diff.py BEFORE_OUT AFTER_OUT [FORM ...]    prints a count per dump and each changed rect of the shell dump."""
import collections, difflib, pathlib, sys

b, a = (pathlib.Path(p) / "frames" / "fx12p" for p in sys.argv[1:3])
seen = 0
for form in sys.argv[3:] or ["desktop", "tablet", "phone"]:
    for f in sorted((b / form).glob("geom_*.tsv")):
        rd = lambda p: {l.split("\t")[0]: l.split("\t")[1:] for l in p.read_text().splitlines()}
        x, y = rd(f), rd(a / form / f.name)
        assert x and y, f"empty dump {f}"
        seen += 1
        moved = [k for k in x if k in y and x[k] != y[k]]
        print(f"{form} {f.name}: {len(x)} -> {len(y)} controls, {len(moved)} rects differ, {len(x.keys() - y.keys())} gone, {len(y.keys() - x.keys())} new")
        if f.name == "geom_g1.tsv":
            for (cls, u, v), n in collections.Counter((x[k][0], x[k][1], y[k][1]) for k in moved).items():
                print(f"    {n} x {cls}: {u} -> {v}")
        else:  # a window: index paths shift under a new wrapper, so compare the drawn order of (class, rect) instead
            u, v = ([" ".join(l.split("\t")[1:]) for l in p.read_text().splitlines()] for p in (f, a / form / f.name))
            d = [l for l in difflib.unified_diff(u, v, lineterm="", n=0) if not l.startswith(("---", "+++", "@@"))]
            print(f"    in drawn order: {sum(l[0] == '-' for l in d)} lines out, {sum(l[0] == '+' for l in d)} in" + ("".join("\n      " + l for l in d) if len(d) <= 6 else ""))
sys.exit(0 if seen else 2)
