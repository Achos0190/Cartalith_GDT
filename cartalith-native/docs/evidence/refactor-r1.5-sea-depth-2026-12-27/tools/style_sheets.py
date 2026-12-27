"""The owner's sheets of the lava in each style: `lava_style` off beside on, from `on_tiles.gd styles`, and every style judged by numbers (nobody looks at them here).
Fails when a style's lava stands less than 6 from the ground it covers (OKLab times 100, the middle over the pixels that change by 2 or more: the independent check's own measure,
`refactor-r1.5-c11-verify-2026-12-27/tools/styles_read.py`), when Satellite relief changes at all, or when a frame is empty.
style_sheets.py <frames dir> <out dir>"""
import glob, os, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFont
I, O = sys.argv[1] + '/', sys.argv[2] + '/'
F, S = ImageFont.truetype('arial.ttf', 24), ImageFont.truetype('arial.ttf', 18)
SHEETS = {'naturalvibrant': 'Natural Vibrant', 'satelliterelief': 'Satellite relief (keeps its own lava: nothing changes)', 'ink': 'Ink', 'watercolor': 'Watercolor', 'print': 'Print', 'night': 'Night', 'tanakarelief': 'Tanaka relief', 'atlas': 'Atlas', 'celtoon': 'Cel / Toon', 'antique': 'Antique Parchment'}
ROWS = [('7107s', 1, 'A young stratocone, 27 years (world 7107): one flow still molten, and flows of 372, 3 923 and 18 843 years'),
        ('314159s', 1, 'A young shield, 128 years, on an ordinary map (314159): flows of 128 to 53 183 years'),
        ('314159s', 2, 'Close by: a scoria cone of 18 years on the same map, with molten fissures')]
def lab(c):  # OKLab times 100: about 2 is just visible
    v = c / 255; v = np.where(v <= .04045, v / 12.92, ((v + .055) / 1.055) ** 2.4)
    m = np.cbrt(v @ np.array([[.4122214708, .5363325363, .0514459949], [.2119034982, .6806995451, .1073969566], [.0883024619, .2817188376, .6299787005]]).T)
    return 100 * (m @ np.array([[.2104542553, .793617785, -.0040720468], [1.9779984951, -2.428592205, .4505937099], [.0259040371, .7827717662, -.808675766]]).T)
bad = 0
os.makedirs(O, exist_ok=True)
for tag in sorted({os.path.basename(p).split('_')[1] for p in glob.glob(f'{I}{ROWS[0][0]}_*_1_off.png')}):
    W, y = 860, 76
    pairs = [[Image.open(f'{I}{w}_{tag}_{n}_{a}.png').convert('RGB') for a in ('off', 'on')] for w, n, _ in ROWS]
    h = round(pairs[0][0].height * W / pairs[0][0].width)
    im = Image.new('RGB', (2 * W + 10, y + 3 * (h + 32)), 'white'); d = ImageDraw.Draw(im)
    d.text((10, 8), f'Lava in the style: {SHEETS.get(tag, tag)}', fill='black', font=F)
    for c, n in enumerate(('Off: the app today', "On: lava in the style's own colours")): d.text((c * (W + 10) + 10, 42), n, fill='black', font=F)
    for (w, n, text), p in zip(ROWS, pairs):
        a, b = (np.asarray(q).astype(float) for q in p); e = np.linalg.norm(lab(a) - lab(b), axis=2); on = e >= 2
        ok = (not (a != b).any() if tag == 'satelliterelief' else on.mean() > .002 and np.median(e[on]) >= 6) and min(len(np.unique(q.reshape(-1, 3), axis=0)) for q in (a, b)) > 300
        bad += not ok
        L = lab(b)[on][:, 0]; near = f'lightness of the lava, darkest and lightest tenth {np.percentile(L, 10):.0f} {np.percentile(L, 90):.0f}' if on.any() else ''
        print(f'{tag:16} {w:8}{n} changed {100 * on.mean():5.2f} % of the frame by {np.median(e[on]) if on.any() else 0:4.1f}, upper tenth {np.percentile(e[on], 90) if on.any() else 0:4.1f}  {near}  {"ok" if ok else "BAD"}')
        d.text((10, y + 5), text, fill='black', font=S)
        for c, q in enumerate(p): im.paste(q.resize((W, h), Image.LANCZOS), (c * (W + 10), y + 30))
        y += h + 32
    if tag in SHEETS: im.save(f'{O}style_{tag}.jpg', quality=88)
sys.exit(bool(bad))
