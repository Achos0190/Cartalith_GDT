"""Height profiles through two groups of volcanoes, from pile.rs' C_DUMP fields (metres over the sea, f32): the finished land in three arms, and the ground S8 found before any volcano.
height_profile.py <dump dir with today/ sum/ pile/> <out png> [world:x,y:x,y:km a cell:title ...]   The line runs through both points and on to 1.0 of the picture's half width; numbers beside the lines are read from the same samples."""
import sys
import numpy as np
from PIL import Image, ImageDraw, ImageFont
D, out = sys.argv[1], sys.argv[2]
INK, SOFT, GRID, BG = '#191919', '#666666', '#e6e6e6', '#ffffff'
# the default palette's first three slots in their order; the old ground is context and wears grey
ARMS = (('today', 'Today', '#257de0'), ('sum', 'Heights limited cone by cone (before this round)', '#f47230'), ('pile', 'Groups limited too (this round)', '#00b894'))
f = lambda s: ImageFont.truetype('arial.ttf', s)
W, PH, L, R, T, B, GW = 1500, 560, 90, 40, 74, 56, 1024
specs = sys.argv[3:]; im = Image.new('RGB', (W, 60 + len(specs) * PH), BG); d = ImageDraw.Draw(im)
x = L
for name, c in [(a[1], a[2]) for a in ARMS] + [('The ground before the volcanoes, its sea floor settled', '#8a8a8a')]:
    d.line([(x, 32), (x + 28, 32)], fill=c, width=4); d.text((x + 36, 21), name, fill=INK, font=f(19)); x += 36 + d.textlength(name, font=f(19)) + 32
def sample(z, xs, ys):
    x0, y0 = np.floor(xs).astype(int), np.floor(ys).astype(int); fx, fy = xs - x0, ys - y0
    return (z[y0, x0] * (1 - fx) + z[y0, x0 + 1] * fx) * (1 - fy) + (z[y0 + 1, x0] * (1 - fx) + z[y0 + 1, x0 + 1] * fx) * fy
for n, spec in enumerate(specs):
    w, a, b, half, km, title = spec.split(':', 5); a, b = (np.array([float(v) for v in p.split(',')]) for p in (a, b)); km, half = float(km), float(half)
    c, u = (a + b) / 2, (b - a) / np.hypot(*(b - a)); s = np.arange(-half, half, 0.25); xs, ys = c[0] + s * u[0], c[1] + s * u[1]
    load = lambda arm, k: np.fromfile(f'{D}/{arm}/{w}_{k}.f32', '<f4').reshape(-1, GW)
    keep = (xs > 1) & (xs < GW - 2) & (ys > 1); keep &= ys < load('pile', 'land').shape[0] - 2; s, xs, ys = s[keep] * km, xs[keep], ys[keep]
    L_ = [('before', sample(load('pile', 'before'), xs, ys), '#8a8a8a')] + [(k, sample(load(k, 'land'), xs, ys), col) for k, _, col in ARMS]
    lo = np.floor(min(v.min() for _, v, _ in L_) / 2000) * 2000; hi = np.ceil(max(v.max() for _, v, _ in L_) / 2000) * 2000
    y0 = 60 + n * PH; X = lambda v: L + (v - s[0]) / (s[-1] - s[0]) * (W - L - R); Y = lambda v: y0 + T + (hi - v) / (hi - lo) * (PH - T - B)
    d.text((L, y0 + 16), title, fill=INK, font=f(23)); d.text((L, y0 + 46), 'km over the sea; the height is drawn several times the distance', fill=SOFT, font=f(16))
    for h in np.arange(lo, hi + 1, 2000):
        d.line([(L, Y(h)), (W - R, Y(h))], fill='#bdbdbd' if h == 0 else GRID, width=2 if h == 0 else 1); t = 'sea' if h == 0 else f'{h / 1000:.0f}'; d.text((L - 12 - d.textlength(t, font=f(17)), Y(h) - 10), t, fill=SOFT, font=f(17))
    for v in np.arange(np.ceil(s[0] / 10) * 10, s[-1], 10): d.text((X(v) - 8, y0 + PH - B + 8), f'{v - np.ceil(s[0] / 10) * 10:.0f}', fill=SOFT, font=f(16))
    d.text((W - R - 60, y0 + PH - B + 28), 'km along', fill=SOFT, font=f(16))
    for k, v, col in L_:
        p = [(X(q), Y(z)) for q, z in zip(s, v)]; d.line(p, fill=BG, width=6, joint='curve'); d.line(p, fill=col, width=3, joint='curve')
        i = int(v.argmax()); print(f'{w} {k}: highest {v[i]:.0f} m at {s[i]:.1f} km, lowest {v.min():.0f}, largest step between two cells {np.abs(np.diff(v[::4])).max():.0f} m')
im.save(out); print('written', out, im.size)
