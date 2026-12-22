"""What each variant leaves of the 837 land craters the app draws on the 20 census worlds (data/census.tsv: width, age, belt weight).

The rule is repeated here in plain arithmetic; `c6b_variant_miss` prints the engine's own values for four craters and they are
checked below. Run: python -I variant_counts.py <census.tsv>"""
import math, sys
R = {"approved": (.52, 4, 367, 1, .30), "A": (.59, 1, 180, 2, .13), "B": (.52, 4, 367, 1, 0), "C": (.52, 1, 367, 1, 0)}
def H(d):
    s, c = lambda d: 140 * d**1.02, lambda d: 149 * d**.4
    if d <= 2: return s(d)
    if d >= 4: return c(d)
    f = math.log(d / 2, 2); return s(2)**(1 - f) * c(4)**f
def kept(d, t, b, r):
    F, q, B, bite, rim = r; b = b**bite; w = q**(1 - b) * B**b * t / H(d)
    return (F + (1 - F) * math.exp(-t / .02)) * math.exp(-w), math.exp(-rim * t - w)
assert [f"{x:.2f}" for x in kept(1.4, 5, .5, R["A"])] == ["0.54", "0.48"] and [f"{x:.2f}" for x in kept(24, 50, 0, R["C"])] == ["0.47", "0.91"]
L = [tuple(map(float, f[6:9])) for f in (l.rstrip().split("\t") for l in open(sys.argv[1])) if f[0] == "C6C" and f[2] == "on" and f[14] == "1"]
med = lambda v: sorted(v)[len(v) // 2]
print(len(L), "land craters | median metres rim to floor: quiet, half belt (0.1-0.9), belt (0.9 up) | share with over 50 m left, same groups | rims over 10 m, same groups")
G = [lambda b: b < .1, lambda b: .1 <= b < .9, lambda b: b >= .9]
print("sizes of the groups:", [sum(g(c[2]) for c in L) for g in G])
for n, r in R.items():
    K = [(b, H(d) * kept(d, t, b, r)[0], .2 * H(d) * kept(d, t, b, r)[1]) for d, t, b in L]
    print(n, "|", *[f"{med([k[1] for k in K if g(k[0])]):.0f} m" for g in G], "|", *[f"{sum(k[1] > 50 for k in K if g(k[0])) / sum(g(k[0]) for k in K):.0%}" for g in G], "|", *[f"{sum(k[2] > 10 for k in K if g(k[0])) / sum(g(k[0]) for k in K):.0%}" for g in G])
print("bar 2 (sheet section 6: quiet land 45-70 % keep over a quarter, belt weight 0.5 up at most 10 %):")
for n, r in R.items():
    q = lambda g: (lambda v: f"{sum(x > .25 for x in v) / len(v):.0%}")([kept(d, t, b, r)[0] for d, t, b in L if g(b)])
    print("  ", n, "quiet", q(lambda b: b < .1), "belt", q(lambda b: b >= .5))
