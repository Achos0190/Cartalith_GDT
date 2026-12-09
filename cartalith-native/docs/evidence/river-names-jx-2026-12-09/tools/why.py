"""Scratch: Python transcription of cartalith-civ labels.rs line_label_layouts with refusal reasons (Ruling JX diagnosis).
usage: python -I why.py dump.json [gen_em ...]"""
import json, math, sys

MAX_TURN, MIN_SPREAD, SMOOTH = 0.436, 0.8, 2.0

def cumulative(p):
    c = [0.0]
    for a, b in zip(p, p[1:]):
        c.append(c[-1] + math.hypot(b[0]-a[0], b[1]-a[1]))
    return c

def point_at(p, cum, s):
    s = min(max(s, 0.0), cum[-1])
    import bisect
    i = bisect.bisect_right(cum, s)
    i = min(max(i, 1), len(p)-1)
    seg = cum[i]-cum[i-1]
    t = (s-cum[i-1])/seg if seg > 0 else 0.0
    return (p[i-1][0]+(p[i][0]-p[i-1][0])*t, p[i-1][1]+(p[i][1]-p[i-1][1])*t)

def resample_avg(p, step, half):
    cum = cumulative(p); tot = cum[-1]
    n = math.ceil(tot/step)
    s = [point_at(p, cum, min(k*step, tot)) for k in range(n+1)]
    last = len(s)-1; out = []
    for i in range(last+1):
        w = min(half, i, last-i)
        xs = s[i-w:i+w+1]
        out.append((sum(q[0] for q in xs)/len(xs), sum(q[1] for q in xs)/len(xs)))
    return out

def generalise_gd(pts, step, half):  # map_overlay.gd::_generalise_run
    if len(pts) < 2 or step <= 0 or half <= 0: return pts
    rs = [pts[0]]; t = step
    for i in range(1, len(pts)):
        d = math.dist(pts[i-1], pts[i])
        while t <= d:
            f = t/d; rs.append((pts[i-1][0]+(pts[i][0]-pts[i-1][0])*f, pts[i-1][1]+(pts[i][1]-pts[i-1][1])*f)); t += step
        t -= d
    rs.append(pts[-1]); n = len(rs); out = []
    for i in range(n):
        w = min(half, i, n-1-i); xs = rs[i-w:i+w+1]
        out.append((sum(q[0] for q in xs)/len(xs), sum(q[1] for q in xs)/len(xs)))
    return out

def dist_line(m, raw):
    best = 1e18
    for a, b in zip(raw, raw[1:]):
        dx, dy = b[0]-a[0], b[1]-a[1]; l2 = dx*dx+dy*dy
        t = min(max(((m[0]-a[0])*dx+(m[1]-a[1])*dy)/l2, 0), 1) if l2 > 0 else 0
        best = min(best, math.hypot(m[0]-a[0]-t*dx, m[1]-a[1]-t*dy))
    return best

def place(pts, cum, c, adv, L, off, raw, mean):
    acc = c-L/2; mh = 0.125*L/len(adv); out = []; pm = 0
    for a in adv:
        mid = acc+a/2; h = max(a/2, mh)
        A, B = point_at(pts, cum, mid-h), point_at(pts, cum, mid+h)
        ang = math.atan2(B[1]-A[1], B[0]-A[0])
        if abs(ang) > math.pi/2+MAX_TURN: return "upright"
        m = point_at(pts, cum, mid)
        if dist_line(m, raw) > SMOOTH*mean: return "stray"
        g = (m[0]+off*math.sin(ang), m[1]-off*math.cos(ang), ang)
        if out:
            tr = ang-out[-1][2]
            if tr > math.pi: tr -= 2*math.pi
            elif tr < -math.pi: tr += 2*math.pi
            if abs(tr) > MAX_TURN: return "turn"
            if math.hypot(g[0]-out[-1][0], g[1]-out[-1][1]) < MIN_SPREAD*(mid-pm): return "spread"
        out.append(g); pm = mid; acc += a
    return "ok"

def layouts(line, adv, off):
    pts = []
    for p in line:
        if not pts or pts[-1] != p: pts.append(tuple(p))
    L = sum(adv); mean = L/len(adv); raw = pts
    sm = resample_avg(pts, mean/4, int(SMOOTH*4)); cum = cumulative(sm); T = cum[-1]
    if L > T: return {"short": 1}
    cs = []; c = L/2
    while c <= T-L/2+1e-9: cs.append(min(c, T-L/2)); c += L/4
    cs.append(T/2)
    rev = sm[::-1]; rcum = cumulative(rev); res = {}
    for c in cs:
        A, B = point_at(sm, cum, c-L/2), point_at(sm, cum, c+L/2)
        dx, dy = B[0]-A[0], B[1]-A[1]
        flip = dx < -1e-9*L or (abs(dx) <= 1e-9*L and dy < 0)
        r = place(rev, rcum, T-c, adv, L, off, raw, mean) if flip else place(sm, cum, c, adv, L, off, raw, mean)
        res[r] = res.get(r, 0)+1
    return res

d = json.load(open(sys.argv[1]))
pts = [tuple(p) for p in d["pts"]]; em = d["em"]
for g in [float(x) for x in sys.argv[2:]] or [0, 1, 2, 4, 8, 16]:
    line = pts if g <= 0 else generalise_gd(pts, 0.25*em, int(g*4))
    print("gen", g, "above", layouts(line, d["adv"], d["off"]), "below", layouts(line, d["adv"], -d["off"]), "on", layouts(line, d["adv"], 0.0))
