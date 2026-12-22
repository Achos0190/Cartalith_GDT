"""The owner's sheets (OG-10): per world and spot one JPEG, before left, after middle, and right a map of what changed in the same window.
  sheets.py <frames dir> <dump dir> <log with the CTF lines> <out dir> <world>:<spot>[:<title>]...
  sheets.py ice <dump dir> <out dir> <world>:<title>...
Change map: grey is unchanged land shaded by its slope, red ground now lower and green ground now higher by a metre or more (full colour at 50 m), dark blue sea, light
blue lake; river cells: orange only before, blue only after, black both. Ice map: white the ground the ice cut, blue line the edge of the
ground where the climate allows ice (above the snowline and under 0 degrees), yellow any cut cell more than one cell from it."""
import json, re, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFont
from scipy import ndimage as nd
SW, SH, W = 950, 730, 640; H = W * SH // SW
F = lambda s: ImageFont.truetype('C:/Windows/Fonts/segoeui.ttf', s)
def load(d, t, a):
    j = json.load(open(f'{d}/{t}_{a}.json')); s = (j['gh'], j['gw'])
    return j, (np.fromfile(f'{d}/{t}_{a}.height.f32', '<f4').reshape(s).astype(float) - j['sea']) * j['mpu'], np.fromfile(f'{d}/{t}_{a}.marks.u8', 'u1').reshape(s)
def shade(h):
    gy, gx = np.gradient(h); s = 190 - 60 * np.tanh((gx + gy) / 60); return np.repeat(s[..., None], 3, 2)
def base(h, m):
    im = shade(h); im[(m & 64) > 0] = (52, 74, 112); im[(m & 32) > 0] = (150, 200, 235); return im
def change(A, ma, B, mb, thin):
    im = base(B, mb); d = B - A; k = np.clip(np.abs(d) / 50, 0.25, 1)[..., None]; land = ((ma & 64) == 0) | ((mb & 64) == 0)
    for on, c in (((d <= -1) & land, (205, 40, 40)), ((d >= 1) & land, (40, 150, 60))): im = np.where(on[..., None], im * (1 - k) + np.array(c) * k, im)
    ra, rb = (ma & 16) > 0, (mb & 16) > 0
    if thin:
        near = nd.maximum_filter; same = ra & rb; oa, ob = ra & ~near(rb, 3), rb & ~near(ra, 3)
    else: same, oa, ob = ra & rb, ra & ~rb, rb & ~ra
    im[same] = (20, 20, 20); im[oa] = (245, 140, 0); im[ob] = (0, 90, 230); return im
def window(im, j, cx, cy, z):
    gw, gh = j['gw'], j['gh']; ppc = SW / gw * z; hw, hh = SW / 2 / ppc, SH / 2 / ppc
    keep = lambda c, h, n: n / 2 if 2 * h >= n else min(max(c, h), n - h); cx, cy = keep(cx, hw, gw), keep(cy, hh, gh)
    xs, ys = (cx - hw + (np.arange(W) + .5) / W * 2 * hw), (cy - hh + (np.arange(H) + .5) / H * 2 * hh)
    xi, yi = np.round(xs).astype(int), np.round(ys).astype(int); ok = ((yi >= 0) & (yi < gh))[:, None] & ((xi >= 0) & (xi < gw))[None, :]
    o = im[np.clip(yi, 0, gh - 1)][:, np.clip(xi, 0, gw - 1)]; o[~ok] = 235; return Image.fromarray(np.clip(o, 0, 255).astype('u1')), (cx - hw, cy - hh, 2 * hw, 2 * hh)
def legend(d, x, y):
    for t, c in (('lower', (205, 40, 40)), ('higher', (40, 150, 60)), ('river before only', (245, 140, 0)), ('river after only', (0, 90, 230)), ('river both', (20, 20, 20)), ('lake', (150, 200, 235)), ('sea', (52, 74, 112))):
        d.rectangle((x, y + 5, x + 14, y + 17), fill=c); d.text((x + 19, y), t, font=F(15), fill=(30, 30, 30)); x += 30 + int(d.textlength(t, font=F(15)))
if sys.argv[1] == 'ice':
    _, _, dump, out, *rows = sys.argv
    for r in rows:
        t, title = r.split(':', 1); G = 26; h0 = None; pan = []
        for a, n in (('before', 'Before: ice after the rivers'), ('after', 'After: ice on its own climate, rivers last')):
            j, h, m = load(dump, t, a); im = base(h, m) * .8; cut, ok = (m & 1) > 0, (m & 2) > 0
            im[cut] = 255 - (255 - shade(h)[cut]) * .25; edge = ok & ~nd.binary_erosion(ok, iterations=2); im[edge] = (0, 70, 220); bad = cut & ~nd.binary_dilation(ok, np.ones((3, 3))); im[bad] = (255, 220, 0); im[(m & 16) > 0] = (60, 130, 200)
            p = Image.fromarray(np.clip(im, 0, 255).astype('u1')).resize((950, 950 * j['gh'] // j['gw']), Image.LANCZOS); pan.append((p, f'{n}. Ice cut {int(cut.sum()):,} cells, {int(bad.sum())} away from ice ground'))
        S = Image.new('RGB', (950 * 2 + 30, pan[0][0].height + 100), 'white'); d = ImageDraw.Draw(S); d.text((10, 6), title, font=F(24), fill=0)
        for k, (p, n) in enumerate(pan): d.text((10 + k * 960, 42), n, font=F(18), fill=0); S.paste(p, (10 + k * 960, 70))
        d.text((10, 72 + pan[0][0].height), 'white: ground the ice cut; blue line: edge of the ground where the climate allows ice (snowline and frost); yellow: cut away from it (none expected)', font=F(16), fill=0)
        S.save(f'{out}/{t}_ice_and_snowline.jpg', quality=86); print(t, [n for _, n in pan])
    sys.exit()
_, frames, dump, log, out, *rows = sys.argv
at = {(m[1], m[2]): (float(m[3]), float(m[4])) for m in re.finditer(r'CTF\|(\w+)\|(\w+)\|x=(\d+)\|y=(\d+)', open(log, encoding='utf-8', errors='replace').read())}
for r in rows:
    t, spot, title = (r.split(':', 2) + [''])[:3]; (j, A, ma), (_, B, mb) = load(dump, t, 'before'), load(dump, t, 'after'); cx, cy = at[t, spot]
    S = Image.new('RGB', (W * 3 + 40, 74 + 4 * (H + 30)), 'white'); d = ImageDraw.Draw(S); d.text((10, 6), title or f'{t}, {spot}', font=F(24), fill=0); legend(d, 10, 44)
    note = []
    for k, (n, z) in enumerate((('whole', 1), (spot, 4), (spot, 16), (spot, 64))):
        y = 74 + k * (H + 30); km = j['km'] / z
        for c, a in enumerate(('before', 'after')):
            S.paste(Image.open(f'{frames}/{t}_{n}_x{z}_{a}.png').resize((W, H), Image.LANCZOS), (10 + c * (W + 10), y + 26)); d.text((14 + c * (W + 10), y + 2), f'x{z}, {km:,.4g} km wide: {a}', font=F(17), fill=0)
        im = change(A, ma, B, mb, z < 16); p, w = window(im, j, cx if z > 1 else j['gw'] / 2, cy if z > 1 else j['gh'] / 2, z)
        if z == 1:
            q = ImageDraw.Draw(p); s = W / w[2]; hw, hh = SW / 2 / (SW / j['gw'] * 4), SH / 2 / (SW / j['gw'] * 4)
            kx, ky = min(max(cx, hw), j['gw'] - hw), min(max(cy, hh), j['gh'] - hh); q.rectangle([(kx - hw - w[0]) * s, (ky - hh - w[1]) * s, (kx + hw - w[0]) * s, (ky + hh - w[1]) * s], outline=(200, 0, 200), width=3)
        x0, y0, x1, y1 = [int(round(v)) for v in (max(w[0], 0), max(w[1], 0), min(w[0] + w[2], j['gw']), min(w[1] + w[3], j['gh']))]; D = np.abs(B - A)[y0:y1, x0:x1]; L = ((mb & 64) == 0)[y0:y1, x0:x1]
        pct = 100 * ((D >= 1) & L).sum() / max(L.sum(), 1); note.append(f'x{z} {pct:.2f}%')
        S.paste(p, (10 + 2 * (W + 10), y + 26)); d.text((14 + 2 * (W + 10), y + 2), f'what changed: {pct:.2f} % of this land by 1 m or more' + (', box = x4' if z == 1 else ''), font=F(17), fill=0)
    S.save(f'{out}/{t}_{spot}.jpg', quality=84); print(t, spot, *note)
