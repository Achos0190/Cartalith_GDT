"""Compares two runs of seam_frames.rs and draws the owner's sheets (before left, after right, the seam in the middle).
  seam_compare.py <before dir> <after dir> <sheet dir> <seed>...
Distances from the seam are in cells: 0 is the first or last column; one cell is 40075 / 2048 = 19.6 km."""
import sys, os, numpy as np
from PIL import Image, ImageDraw, ImageFont
B, A, OUT, SEEDS = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4:]
GW, GH = 2048, 1024
COL = np.minimum(np.arange(GW), GW - 1 - np.arange(GW))
LAYERS = ['tides', 'water', 'travel_cost', 'fjord', 'rsrc', 'carry', 'settle', 'control', 'contested', 'wind', 'ocean', 'cterrain']
seam = lambda x: min(x, GW - x)
def civ(d, s):
    S, W, L = {}, [], []
    for l in open(f'{d}/{s}_civ.txt', encoding='utf8').read().splitlines():
        p = l.split('|')
        if p[0] == 'S': S[(int(p[2]), int(p[3]))] = dict(tid=p[1], kind=p[4], pop=int(p[5]), fac=p[6], coastal=p[7], name=p[8])
        else:
            pts = [tuple(map(float, q.split(','))) for q in p[-1].split()]
            (W if p[0] == 'W' else L).append((p[1] if p[0] == 'W' else 'lane', pts, float(p[-2])))
    return S, W, L
# km 0 is a hidden way: a link the router could not reach, kept as a straight line and never drawn
cross = lambda ways: sum(km > 0 and any(abs(a[0] - b[0]) > GW / 2 for a, b in zip(p, p[1:])) for _, p, km in ways)
def hist(name, m):
    """m: changed cells as a bool grid"""
    n = int(m.sum())
    if not n: return print(f'  {name}: identical')
    d = np.broadcast_to(COL, m.shape)[m]
    print(f'  {name}: {n} cells differ ({100 * n / m.size:.3f} %); distance from the seam: median {int(np.median(d))}, 99 % within {int(np.percentile(d, 99))}, farthest {d.max()}')
def grid(d, s, n): return np.fromfile(f'{d}/{s}_{n}.i32', '<i4').reshape(GH, GW)
def img(d, s, n): return np.array(Image.open(f'{d}/{s}_{n}.png').convert('RGB'))
F = ImageFont.load_default(20)
def panel(d, s, layer, box, z, roads):
    x0, y0, w, h = box
    a = np.roll(img(d, s, layer), GW // 2, 1)[y0:y0 + h, x0:x0 + w]
    im = Image.fromarray(a).resize((w * z, h * z), Image.NEAREST); g = ImageDraw.Draw(im)
    if roads:
        S, W, _ = civ(d, s)
        at = lambda p: (((p[0] + GW // 2) % GW - x0) * z, (p[1] - y0) * z)
        for t, pts, km in W:
            if km == 0: continue
            for p, q in zip(pts, pts[1:]):
                p, q = at(p), at(q)
                if abs(p[0] - q[0]) < GW * z / 2: g.line([p, q], fill=(150, 20, 10) if t in ('Highway', 'Regional') else (70, 40, 20), width=3 if t in ('Highway', 'Regional') else 2)
        for (x, y) in S:
            u, v = at((x + .5, y + .5)); g.ellipse([u - 4, v - 4, u + 4, v + 4], fill=(255, 255, 255), outline=(0, 0, 0))
    m = (GW // 2 - x0) * z
    g.line([(m, 0), (m, 9)], fill=(255, 0, 255), width=3); g.line([(m, h * z - 10), (m, h * z)], fill=(255, 0, 255), width=3)
    return im
def sheet(s, layer, box, z, title, roads=False):
    p = [panel(d, s, layer, box, z, roads) for d in (B, A)]
    w, h = p[0].size; im = Image.new('RGB', (2 * w + 12, h + 34), (255, 255, 255)); g = ImageDraw.Draw(im)
    im.paste(p[0], (0, 34)); im.paste(p[1], (w + 12, 34))
    g.text((6, 6), f'BEFORE  {title}', fill=(0, 0, 0), font=F); g.text((w + 18, 6), 'AFTER  (pink ticks: the seam)', fill=(0, 0, 0), font=F)
    f = f'{OUT}/{s}_{title.split(",")[0].replace(" ", "_")}_{z}x.png'; im.save(f, optimize=True)
    print(f'  sheet {os.path.basename(f)} {im.size}, pixels that differ between its halves: {int((np.array(p[0]) != np.array(p[1])).any(2).sum())}')
def busiest(m, h):
    """the row window of height h with the most changed cells within 128 columns of the seam"""
    r = (m & (COL < 128)).sum(1).cumsum(); r = np.concatenate([[0], r]); return int(np.argmax(r[h:] - r[:-h]))
for s in SEEDS:
    print(f'== world40k seed {s}'); (Sb, Wb, Lb), (Sa, Wa, La) = civ(B, s), civ(A, s)
    print(f'  RULER roads crossing the seam: {cross(Wb)} -> {cross(Wa)} of {sum(w[2] > 0 for w in Wb)} -> {sum(w[2] > 0 for w in Wa)}; sea lanes {cross(Lb)} -> {cross(La)} of {len(Lb)} -> {len(La)}')
    gone, new = [k for k in Sb if k not in Sa], [k for k in Sa if k not in Sb]
    print(f'  settlements {len(Sb)} -> {len(Sa)}: gone {len(gone)}, new {len(new)}')
    for t, ks, S in (('gone', gone, Sb), ('new', new, Sa)):
        for k in sorted(ks, key=lambda k: seam(k[0]))[:40]: print(f'    {t} {k} {S[k]["kind"]} seam {seam(k[0])}')
    for f in ('kind', 'pop', 'fac', 'coastal', 'name'):
        c = sorted(seam(k[0]) for k in Sb if k in Sa and Sb[k][f] != Sa[k][f])
        if c: print(f'    {f} changed at {len(c)} kept places, seam distances {c[:30]}')
    for n, x, y in (('roads', Wb, Wa), ('lanes', Lb, La)):
        kx, ky = ({(t, tuple(p)) for t, p, _ in v} for v in (x, y))
        c = lambda v: sorted(int(min(seam(q[0]) for q in p)) for _, p in v)
        print(f'  {n}: {len(kx - ky)} lines gone, {len(ky - kx)} new; nearest point to the seam {c(kx - ky)[:40]} / {c(ky - kx)[:40]}')
    M = {n: grid(B, s, n) != grid(A, s, n) for n in ('territory', 'provinces')}
    for n in LAYERS: M[n] = (img(B, s, n) != img(A, s, n)).any(2)
    for n, m in M.items(): hist(n, m)
    if OUT != '-':
        ys = [q[1] for _, p, km in Wa if km > 0 and any(abs(a[0] - b[0]) > GW / 2 for a, b in zip(p, p[1:])) for q in p if seam(q[0]) < 2]
        sheet(s, 'cterrain', (GW // 2 - 160, int(np.clip(np.median(ys) - 120, 0, GH - 240)), 320, 240), 3, 'roads and towns', True)
        for layer, title, m in (('tides', 'tides', M['tides']), ('water', 'water access', M['water']), ('travel_cost', 'travel cost', M['travel_cost'])):
            sheet(s, layer, (GW // 2 - 160, busiest(m, 240), 320, 240), 3, title)
            sheet(s, layer, (GW // 2 - 40, busiest(m, 60), 80, 60), 12, title)
