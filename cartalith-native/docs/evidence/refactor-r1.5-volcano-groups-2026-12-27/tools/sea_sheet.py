"""The owner's sheet of Satellite relief's sea: today beside the settled floor, on two island maps, over an ordinary map whose sea has not changed; and where the sea's grey comes from, by numbers.
sea_sheet.py <pics of on_v.gd sea> <out .jpg>
Reads for every fourth cell its depth in metres (`*_cells.txt`) and the colour drawn there. `share`: the depth over the depth that gets the palette's last colour. Today that is the depth the sea level stands for;
over a settled floor it is what an ordinary map (sea level 0.42) with this map's highest peak has there, so the same metres get the ordinary map's colour. If the grey came from elsewhere, the two rows of a map would leave the
ordinary map's row at the same share."""
import sys
import numpy as np
from PIL import Image, ImageDraw, ImageFont
P, O = sys.argv[1] + '/', sys.argv[2]
def light(c):  # OKLab L, 0 to 100
    v = c / 255; v = np.where(v <= .04045, v / 12.92, ((v + .055) / 1.055) ** 2.4)
    return 100 * np.cbrt(v @ np.array([[.4122214708, .5363325363, .0514459949], [.2119034982, .6806995451, .1073969566], [.0883024619, .2817188376, .6299787005]]).T) @ np.array([.2104542553, .793617785, -.0040720468])
# seed: sea level, highest peak in metres (the W rows of v14.rs)
W = {'24601': (.42, 5423), '7106': (.8439, 8981), '5523': (.8665, 8903)}; EARTH = .42
im = lambda s, a: Image.open(f'{P}sea_{s}_{a}_satelliterelief_screen.png').convert('RGB')
B = np.arange(0, 1.01, .1); rows = {}
for s in W:
    for a in ('off', 'lhcf'):
        c, p = np.loadtxt(f'{P}sea_{s}_{a}_cells.txt'), np.asarray(im(s, a)).astype(float); h, w = p.shape[:2]; gh = round(1024 * h / w)
        x, y = np.minimum((c[:, 0] + .5) / 1024 * w, w - 1).astype(int), np.minimum((c[:, 1] + .5) / gh * h, h - 1).astype(int)
        sea = c[:, 2] < 0; L, d = light(p[y, x])[sea], -c[sea, 2]; f, pk = W[s]; f = f if a == 'off' or s == '24601' else EARTH; full = f * pk / (1 - f); sh = d / full
        rows[s, a] = [np.median(L[(sh > lo) & (sh <= hi)]) if ((sh > lo) & (sh <= hi)).sum() > 30 else np.nan for lo, hi in zip(B, B[1:])]
        print(f"{s} {a:4} sea {len(d):5} cells, middle depth {np.median(d):6.0f} m, middle lightness {np.median(L):4.1f}, last colour at {full:6.0f} m; lightness by share", ' '.join('  . ' if np.isnan(v) else f'{v:4.1f}' for v in rows[s, a]))
ref = np.array(rows['24601', 'off'])
for k, v in rows.items(): print(k, 'farthest from the ordinary map at one share: %.1f' % np.nanmax(np.abs(np.array(v) - ref)))
F, S = ImageFont.truetype('arial.ttf', 26), ImageFont.truetype('arial.ttf', 18); C = 900; y = 60
cells = [('7106', 'off', 'Island map 7106, today: the sea is 37 km deep in the middle'), ('7106', 'lhcf', 'Settled floor: 5 km'), ('5523', 'off', 'Island map 5523, today: 21 km'), ('5523', 'lhcf', 'Settled floor: 4 km'), ('24601', 'off', 'An ordinary map, 24601, today'), ('24601', 'lhcf', 'The same map with everything on: its sea does not change')]
hs = [round(im(s, 'off').height * C / im(s, 'off').width) for s, a, _ in cells]
out = Image.new('RGB', (2 * C + 10, y + sum(h + 34 for h in hs[::2])), 'white'); g = ImageDraw.Draw(out); g.text((10, 12), 'The sea in Satellite relief: today, and with the sea floor as deep as Earth\'s', fill='black', font=F)
for i, (s, a, t) in enumerate(cells):
    p = im(s, a); n = np.asarray(p); assert (n.max(2) < 8).mean() < .05 and len(np.unique(n.reshape(-1, 3), axis=0)) > 500, (s, a)
    g.text(((i % 2) * (C + 10) + 10, y + 6), t, fill='black', font=S); out.paste(p.resize((C, hs[i]), Image.LANCZOS), ((i % 2) * (C + 10), y + 30)); y += (hs[i] + 34) * (i % 2)
out.save(O, quality=88)
