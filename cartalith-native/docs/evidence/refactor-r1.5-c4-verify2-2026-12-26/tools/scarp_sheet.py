"""The window of a map with the most new one-cell steps at rock contacts: today, with C-4, and the contacts. Hill shading by this script, not the app's picture.  scarp_sheet.py <dump dir> <seed> <cells across> <km> <out jpg>"""
import sys, numpy as np
from PIL import Image, ImageDraw, ImageFont
d, s, w, km, out = sys.argv[1], sys.argv[2], int(sys.argv[3]), float(sys.argv[4]), sys.argv[5]
a, b = (np.fromfile(f'{d}/{s}_{k}.f32', '<f4').reshape(-1, w) for k in ('off', 'on')); r, z = (np.fromfile(f'{d}/{s}_{k}.u8', 'u1').reshape(-1, w) for k in ('rock', 'zone'))
c = km * 1000 / w; open_ = (z == 0) & (b > 0); h = b.shape[0]
new = np.zeros(b.shape, bool)
for ax in (0, 1):
    q = (slice(None, -1), slice(None)) if ax == 0 else (slice(None), slice(None, -1)); p = (slice(1, None), slice(None)) if ax == 0 else (slice(None), slice(1, None))
    new[q] |= (r[q] != r[p]) & open_[q] & open_[p] & (np.abs(b[q] - b[p]) > 30) & (np.abs(b[q] - b[p]) > 2 * np.abs(a[q] - a[p]))
n = 200; cs = np.pad(new.astype(int).cumsum(0).cumsum(1), ((1, 0), (1, 0))); t = cs[n:, n:] - cs[:-n, n:] - cs[n:, :-n] + cs[:-n, :-n]; y, x = np.unravel_index(t.argmax(), t.shape); W = (slice(y, y + n), slice(x, x + n))
def shade(f):
    gy, gx = np.gradient(f, c); k = 2.0; v = (0.6 * -gx * -k + 0.6 * -gy * -k + 0.55) / np.sqrt(1 + (k * gx) ** 2 + (k * gy) ** 2); g = np.clip(v / 0.75 * 190, 0, 255); im = np.stack([g] * 3, -1); im[f < 0] = (70, 110, 160); return im[W]
A, B = shade(a), shade(b); C = B.copy(); C[new[W]] = (220, 30, 30); S = 560; im = Image.new('RGB', (3 * S + 20, S + 40), 'white'); g = ImageDraw.Draw(im); F = ImageFont.truetype('arial.ttf', 20)
for i, (q, l) in enumerate(((A, 'Today'), (B, 'With C-4'), (C, 'In red: new steps over 30 m between two rocks'))): im.paste(Image.fromarray(q.astype('u1')).resize((S, S), Image.LANCZOS), (i * (S + 10), 40)); g.text((i * (S + 10) + 6, 8), l, fill='black', font=F)
im.save(out, quality=90); print('window at', x, y, 'new steps', int(t.max()), 'of', int(new.sum()), 'sides km', n * c / 1000, 'mean abs change of shade', float(np.abs(A - B).mean().round(2)))
