"""Bar 2 for the chosen numbers: what the rule itself makes of the app's craters, and whether the craters the engine draws agree.

The expectation uses no generated crater: widths follow the app's size law (as many over D as D^-2, from the wider of 1 km and two
cells to 400 km), ages are even over 0 to 100 Myr, and the wear is the rule's. The observed share is the engine's own `kept`, printed by
`c6b_crater_census`. Run: python -I bar2.py <census log or tsv>"""
import math, sys
def H(d):
    if d <= 2: return 140 * d**1.02
    if d >= 4: return 149 * d**.4
    s, c, f = 140 * 2**1.02, 149 * 4**.4, math.log2(d / 2)
    return s**(1 - f) * c**f
def expected(width, share, belt):
    lo, hi, n = max(1, 2 * width / 2048)**-2, 400**-2, 20000
    return sum(min(1, H((lo - (i + .5) / n * (lo - hi))**-.5) * math.log(.59 / share) / 180**(belt * belt) / 100) for i in range(n)) / n
G = {}
for l in open(sys.argv[1], encoding="utf-8", errors="replace"):
    f = l[l.find("C6C"):].rstrip().split("\t") if "C6C\t" in l else [""]
    if f[0] == "C6C" and f[2] == "on" and f[14] == "1":
        w = f[1].rsplit("_", 1)[1]
        G.setdefault(40075.0 if w == "planet" else float(w), []).append((float(f[8]), float(f[11])))
bad = 0
allq = [k for v in G.values() for b, k in v if b < .1]
ok = min(allq) > .25; bad += not ok
print(f"(a) quiet land, weight under 0.1: every crater keeps over a quarter: {sum(k > .25 for k in allq)} of {len(allq)}, least {min(allq):.2f}: {'HIT' if ok else 'NOT HIT'}")
for w, v in sorted(G.items()):
    q = [k for b, k in v if b < .1]
    p, n = expected(w, .5, 0), len(q)
    s = math.sqrt(p * (1 - p) / n); o = sum(k > .5 for k in q) / n
    ok = abs(o - p) <= max(2 * s, .02); bad += not ok
    print(f"(b) {w:.0f} km maps: over half, the rule expects {p:.0%} (two sigma {max(0, p - 2 * s):.0%} to {min(1, p + 2 * s):.0%} for {n}); drawn {o:.0%}: {'HIT' if ok else 'NOT HIT'}")
m = [k for v in G.values() for b, k in v if b >= .9]
ok = sum(k > .25 for k in m) <= .1 * len(m); bad += not ok
print(f"(c) a belt's middle, weight 0.9 up: at most 10 % keep over a quarter (the rule expects {expected(800, .25, .9):.0%} to {expected(3200, .25, .9):.0%} at weight 0.9): {sum(k > .25 for k in m)} of {len(m)}: {'HIT' if ok else 'NOT HIT'}")
print("bar 2", "HIT" if not bad else f"NOT HIT ({bad})")
