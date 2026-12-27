"""The flat land the coast hold leaves on the young volcanoes: from the heights c7v.rs dumped (V_DUMP).   shelf.py <dump dir> <c7v output> ...
Per world: cells of the young cones at exactly the hold's 1 m, off and on; the largest connected plate of them; how much of it stood over 100 m with the switch off;
and per volcano its land over 100 m and its highest cell, off and on."""
import sys, os, re
import numpy as np
def plates(m):
    seen, out = np.zeros_like(m), []
    for s in np.argwhere(m):
        s = tuple(s)
        if seen[s]: continue
        seen[s] = True; st, c = [s], []
        while st:
            y, x = st.pop(); c.append((y, x))
            for dy in (-1, 0, 1):
                for dx in (-1, 0, 1):
                    q = (y + dy, x + dx)
                    if 0 <= q[0] < m.shape[0] and 0 <= q[1] < m.shape[1] and m[q] and not seen[q]: seen[q] = True; st.append(q)
        out.append(c)
    return sorted(out, key=len, reverse=True)
for f in sys.argv[2:]:
    rows, dim, km = {}, {}, {}
    for l in open(f, encoding='utf-8', errors='replace'):
        p = l.strip().split('|')
        if len(p) < 5 or p[0] != 'V': continue
        if p[3] == 'dump': dim[p[1]] = [int(v) for v in p[4].split()[:2]]
        if p[3] == 'count': km[p[1]] = float(p[4].split()[0])
        if p[3] == 'row': a = p[4].split(); rows.setdefault(p[1], []).append((a[0], *map(float, a[1:])))
    for s, (gw, gh) in dim.items():
        raw = open(f'{sys.argv[1]}/{s}.bin', 'rb').read(); n = gw * gh
        a = np.frombuffer(raw, '<f4', 6 * n).reshape(6, gh, gw); z = np.frombuffer(raw, 'u1', n, 24 * n).reshape(gh, gw)
        off, on = a[0], a[1]; cone = z == 2; flat = lambda h: cone & (h > 0) & (np.abs(h - 1) < 0.05)
        P, Q = plates(flat(off)), plates(flat(on)); k2 = km[s] ** 2
        print(f'{s}: young cones, land {int((cone & (off > 0)).sum())} > {int((cone & (on > 0)).sum())} cells, at 1 m {int(flat(off).sum())} > {int(flat(on).sum())} (of these over 100 m with the switch off {int((flat(on) & (off > 100)).sum())}, over 1 000 m {int((flat(on) & (off > 1000)).sum())}); largest plate {len(P[0]) if P else 0} > {len(Q[0]) if Q else 0} cells = {len(P[0]) * k2 if P else 0:.0f} > {len(Q[0]) * k2 if Q else 0:.0f} km2')
        yy, xx = np.mgrid[0:gh, 0:gw]
        for kind, yr, cx, cy, r, h in rows[s]:
            d = np.hypot(xx - cx, yy - cy) / r <= 1
            hi = lambda q: int((d & (q > 100)).sum())
            if hi(off) > 20 or hi(on) > 20: print(f'   {kind} {yr:.0f} yr at ({cx:.0f},{cy:.0f}) r {r:.1f}: over 100 m {hi(off)} > {hi(on)} cells, highest {off[d].max():.0f} > {on[d].max():.0f} m, at 1 m {int((d & flat(off)).sum())} > {int((d & flat(on)).sum())}')
