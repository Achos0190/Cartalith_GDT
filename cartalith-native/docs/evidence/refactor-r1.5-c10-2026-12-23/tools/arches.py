"""The belts' basement arches, today > with the cover, out of `c10.rs`'s `zone_arches` lines: median height, 90th percentile, highest hundredth.  arches.py <file> ..."""
import sys
R = []
for f in sys.argv[1:]:
    for l in open(f, encoding='utf-8', errors='replace'):
        i = l.find('T|')
        if i >= 0 and '|zone_arches|' in l: p = l[i:].rstrip('\n').split('|'); R.append((p[1], [float(x) for x in p[4].split()]))
print(f"{'map':5}{'cells':>8}{'median m':>16}{'90 %':>16}{'highest hundredth':>20}{'change':>9}")
loss = []
for w, v in R:
    c = 100 * (v[9] / v[8] - 1); loss.append(-c); print(f"{w:5}{v[0]:8.0f}{f'{v[2]:.0f} > {v[3]:.0f}':>16}{f'{v[4]:.0f} > {v[5]:.0f}':>16}{f'{v[8]:.0f} > {v[9]:.0f}':>20}{c:8.1f}%")
loss.sort(); print(f"highest hundredth over {len(loss)} maps: median loss {loss[len(loss) // 2]:.1f} % (bar 5), worst {loss[-1]:.1f} % (bar 15)")
