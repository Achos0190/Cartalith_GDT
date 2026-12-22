"""Every town's opening frame before and after the river limit, from two `_shellf_probe.tscn -- --seed N --out F` tables.

usage: python -I shellf_compare.py <before.tsv> <after.tsv>
Prints one line a changed town: the frame in metres before and after, and how large the houses are drawn against a frame that
ignores the water (100 % = the built mass fills the picture), in the dock's square and in a wide (5:3) and
a tall (3:5) City Viewer canvas. Exit 1 when a frame grew, a changed town's
houses fall under 60 %, or a changed frame leaves out a house, wall or quay point.
"""
import sys

FRAMES = {"dock": (1, 1), "wide": (5, 3), "tall": (3, 5)}
rows = lambda f: {r[0]: r for r in (l.split("\t") for l in open(f, encoding="utf8").read().split("\n"))}
A, B = rows(sys.argv[1]), rows(sys.argv[2])
assert A.keys() == B.keys() and len(A) > 200
bad = changed = 0
for k, a in A.items():
    b = B[k]
    assert a[:5] == b[:5] and a[9:13] == b[9:13], (k, "not the same town")
    if a[5:9] == b[5:9]:
        continue
    changed += 1
    size = lambda r, i: (float(r[i + 2]), float(r[i + 3]))
    old, new, dry = size(a, 5), size(b, 5), size(a, 9)
    keep = lambda box, f: min(f[0] / box[0], f[1] / box[1]) / min(f[0] / dry[0], f[1] / dry[1])
    share = {n: (100 * keep(old, f), 100 * keep(new, f)) for n, f in FRAMES.items()}
    out = [int(v) for v in b[13:16]]
    wrong = new[0] > old[0] + 1e-3 or new[1] > old[1] + 1e-3 or min(v[1] for v in share.values()) < 59.99 or any(out)
    bad += wrong
    print("| %s %s | %s | %s | %.0f x %.0f | %.0f x %.0f | %s |%s" % (k, a[1], a[3], a[4], *old, *new,
          " | ".join("%.0f -> %.0f" % share[n] for n in FRAMES), "  WRONG outside=%s" % out if wrong else ""))
print("towns %d, unchanged to the last digit %d, changed %d, wrong %d" % (len(A), len(A) - changed, changed, bad))
sys.exit(1 if bad or not changed else 0)
