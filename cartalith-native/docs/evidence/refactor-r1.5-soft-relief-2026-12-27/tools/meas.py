"""Measures the frames of `em.gd`. meas.py <frames dir> <dump dir> <cfg> <out json>
Land pixels only (the arm-independent mask from the raw water grid, 4 px off any water). L is CIELAB lightness of the drawn pixel.
lc8   median over 8x8 blocks of the spread (std) of L: how rough the picture is close up
edge  95th percentile of the step of L between neighbouring pixels: how sharp the edges are
r     the light alone: luma / luma of the same frame drawn flat ("flat": no relief, no strokes); rs = its std, dark = % of land under 0.6, lite = % over 1.25
blk   % of land under L 20;  wht  % over L 95"""
import json, os, sys
import numpy as np
from PIL import Image
from scipy import ndimage as nd
F, D, cf, out = sys.argv[1:5]; c = json.load(open(cf)); R = {}
def load(p): return np.asarray(Image.open(p).convert('RGB')).astype(float)
def L(a):
    v = a / 255; v = np.where(v <= .04045, v / 12.92, ((v + .055) / 1.055) ** 2.4); Y = v @ [.2126, .7152, .0722]
    return np.where(Y > .008856, 116 * np.cbrt(Y) - 16, 903.3 * Y)
def luma(a): return a @ [.2126, .7152, .0722]
for w in c['worlds']:
    t = w['tag']; j = json.load(open(f'{D}/{t}.json')); gw, gh = j['gw'], j['gh']; wt = np.fromfile(f'{D}/{t}_water.f32', 'f4').reshape(gh, gw)
    for look in ('nat', 'sat'):
        for v in c['views'][t]:
            base = f'{F}/{t}_{look}_{v[0]}_flat.png'
            if not os.path.exists(base): continue
            fl = load(base); H, Wd = fl.shape[:2]
            if v[0] == 'raster': m = wt[:H, :Wd] == 0 if (H, Wd) == (gh, gw) else nd.zoom(wt, (H / gh, Wd / gw), order=0) == 0
            else:
                ppc = min(c['size'][0] / gw, c['size'][1] / gh) * v[3]; hx, hy = Wd / ppc / 2, H / ppc / 2
                mx, my = np.clip(v[1], hx, gw - hx), np.clip(v[2], hy, gh - hy)
                X = np.clip(np.round(mx - hx + (np.arange(Wd) + .5) / ppc - .5), 0, gw - 1).astype(int); Y = np.clip(np.round(my - hy + (np.arange(H) + .5) / ppc - .5), 0, gh - 1).astype(int); m = wt[np.ix_(Y, X)] == 0
            m = nd.binary_erosion(m, iterations=4)
            if m.sum() < 2000: continue
            lf = np.maximum(luma(fl), 4)
            for a in c['arms']:
                p = f"{F}/{t}_{look}_{v[0]}_{a['name']}.png"
                if not os.path.exists(p): continue
                im = load(p); q = L(im); r = luma(im) / lf
                b = q[:H//8*8, :Wd//8*8].reshape(H//8, 8, Wd//8, 8).std((1, 3)); mb = m[:H//8*8, :Wd//8*8].reshape(H//8, 8, Wd//8, 8).all((1, 3))
                g = np.concatenate([np.abs(np.diff(q, axis=1))[m[:, 1:] & m[:, :-1]], np.abs(np.diff(q, axis=0))[m[1:] & m[:-1]]])
                R[f"{t}|{look}|{v[0]}|{a['name']}"] = dict(lc8=float(np.median(b[mb])), edge=float(np.percentile(g, 95)), rs=float(r[m].std()), dark=float(100*(r[m] < .6).mean()), lite=float(100*(r[m] > 1.25).mean()), blk=float(100*(q[m] < 20).mean()), wht=float(100*(q[m] > 95).mean()), mean=float(q[m].mean()))
json.dump(R, open(out, 'w'))
