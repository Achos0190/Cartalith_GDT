"""The second check's `sheets_w.py` on this folder's sheets (the volcanoes read from c7x's `summit` lines). The sheets by numbers, never by eye: every row's off and on halves not empty, where they differ (on or by a young volcano, against that area's share of the picture),
and level patches (blocks of 12 pixels of one colour) on the young volcanoes, off and on, land (not blue) apart.
sheets_x.py <this evidence dir>   Cones from its measure/worlds.txt, places from its tools/specs.txt, the frame as on_tiles.gd cuts it."""
import glob, os, re, sys
import numpy as np
from PIL import Image
D = sys.argv[1]; W, VW, VH = 860, 950, 610
txt = open(D + '/measure/worlds.txt', encoding='utf-8', errors='replace').read()
cones = {}
for s, x, y, r in re.findall(r'W\|(\d+)\|summit\|\w+ \d+yr \(([-\d.]+),([-\d.]+)\) r ([\d.]+)', txt): cones.setdefault(s, set()).add((float(x), float(y), float(r)))
for spec in open(D + '/tools/specs.txt').read().split():
    f = spec.split(':'); tag, planet, gw = f[0], f[3] == '1', int(f[5]); gh = round(gw * (0.5 if planet else 0.64)) if planet or gw != 1024 else 655
    views = [(gw / 2, gh / 2, min(VW / gw, VH / gh))] + [(float(a), float(b), VW / gw * float(c)) for a, b, c in (p.split(',') for p in f[7].split(';'))]
    for look in ('sat', 'nat'):
        im = np.asarray(Image.open(f'{D}/sheets/{tag}_{look}.jpg').convert('RGB')).astype(int); y = 76
        for k, (mx, my, ppc) in enumerate(views):
            hw, hh = VW / ppc / 2, VH / ppc / 2
            mx = min(max(mx, min(hw, gw / 2)), max(gw - hw, gw / 2)); my = min(max(my, min(hh, gh / 2)), max(gh - hh, gh / 2))
            pw, ph = min(VW, gw * ppc), min(VH, gh * ppc); h = round(round(ph) * W / round(pw)); cell = pw / ppc / W  # cells a sheet pixel
            y0 = y + 30; l, r = im[y0:y0 + h, :W], im[y0:y0 + h, W + 10:2 * W + 10]; y += h + 32
            h = min(len(l), len(r)); l, r = l[:h], r[:h]
            yy, xx = np.mgrid[0:h, 0:W]; cx, cy = mx + (xx + .5 - W / 2) * cell, my + (yy + .5 - h / 2) * cell
            t = np.full(l.shape[:2], 9.0)
            for a, b, rr in cones.get(tag, ()): dx = cx - a; dx = dx - gw * np.round(dx / gw) if planet else dx; t = np.minimum(t, np.hypot(dx, cy - b) / rr)
            d = np.abs(l - r).max(2) > 30; on, by = t <= 1, t <= 1.5
            def level(q):
                n = [0, 0]; H, Wd = h // 12 * 12, W // 12 * 12
                b = q[:H, :Wd].reshape(H // 12, 12, Wd // 12, 12, 3).swapaxes(1, 2).reshape(-1, 144, 3); o = on[:H, :Wd].reshape(H // 12, 12, Wd // 12, 12).swapaxes(1, 2).reshape(-1, 144).all(1)
                flat = (b.max(1) - b.min(1)).max(1) < 8; land = b.mean(1)[:, 2] < b.mean(1)[:, 0] + 5
                return f'{int((flat & o & land).sum())} of {int((o & land).sum())}'
            print(f'{tag} {look} {k}: spread {l.std():.0f}/{r.std():.0f}, black {100 * (l.max(2) < 8).mean():.1f}/{100 * (r.max(2) < 8).mean():.1f} %, differs {100 * d.mean():.2f} %, {100 * d[by].sum() / max(1, d.sum()):.0f} % of it on or by young volcanoes ({100 * by.mean():.0f} % of the picture); on them level land blocks off {level(l)}, on {level(r)}')
