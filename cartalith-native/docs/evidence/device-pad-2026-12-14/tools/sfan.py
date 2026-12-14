# usage: sfan.py FILE [skip_s]  -> union of present timestamps (column 2) of every dump; interval median/p95/max, fps.
# Drops the first skip_s seconds (default 0). Intervals above 500 ms are reported as gaps, not as frame times.
import sys
ts = set()
for l in open(sys.argv[1]):
    x = l.split()
    if len(x) == 3 and x[1].isdigit() and 0 < int(x[1]) < 9e18:
        ts.add(int(x[1]))
p = sorted(ts)
skip = float(sys.argv[2]) if len(sys.argv) > 2 else 0
if not p:
    print("no frames"); sys.exit()
p = [t for t in p if t >= p[0] + skip * 1e9]
d = [(b - a) / 1e6 for a, b in zip(p, p[1:])]
gaps = [x for x in d if x > 500]
d = [x for x in d if x <= 500]
s = sorted(d)
q = lambda f: s[min(len(s) - 1, int(len(s) * f))]
span = (p[-1] - p[0]) / 1e9
print("n=%d intervals, span %.1f s, %.1f fps; median %.1f ms, p95 %.1f, p99 %.1f, max %.1f; gaps>500ms: %d" %
      (len(d), span, len(p) / span, q(0.5), q(0.95), q(0.99), s[-1], len(gaps)))
