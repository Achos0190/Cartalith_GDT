"""C-10's sheets for the owner (OG-10): before and after, side by side: the whole map, 4 and 16 times closer with the towns, then the rock of the
world, from the frames of C-8's `app_tiles.gd`. Prints how much of each frame differs, and where the closer frames should look.  sheet.py <frames dir> <out dir> <tag=title> ..."""
import os, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFont
I, O = sys.argv[1] + '/', sys.argv[2] + '/'
F, S = ImageFont.truetype('arial.ttf', 24), ImageFont.truetype('arial.ttf', 18)
# `sample_bridge::LITH_COLS`, the colours of the app's Lithology layer.
LEGEND = [('granite', 0), ('gneiss and schist', 6), ('limestone', 3), ('sandstone', 4), ('shale', 5), ('basalt', 1), ('andesite', 2)]
COLS = [(208, 150, 150), (78, 80, 94), (150, 112, 90), (212, 206, 170), (206, 180, 128), (122, 130, 120), (150, 120, 162)]
W = 860
for spec in sys.argv[3:]:
    tag, title = spec.split('=', 1)
    # `<tag>@x,y`: one close sheet around a cell of a map 2 048 wide: 4 and 16 times closer, and the rock layer of the first of the two.
    tag, _, at = tag.partition('@')
    if at:
        for a in ('column', 'after'):
            q = Image.open(f'{I}{tag}_rock_{a}.png').convert('RGBA'); k = q.width / 2048; x, y = (float(v) * k for v in at.split(',')); w, h = q.width / 4, q.width / 4 * 610 / 950
            x, y = min(max(x, w / 2), q.width - w / 2), min(max(y, h / 2), q.height - h / 2); q.crop([round(v) for v in (x - w / 2, y - h / 2, x + w / 2, y + h / 2)]).save(f'{I}{tag}_close_{a}.png')
    rows = [('x4', 'The arch from above, about 200 km across', 'before'), ('close', 'The same ground: what rock lies open', 'column'), ('x16', 'Its highest ground, about 50 km across', 'before')] if at else [('whole', 'The whole map. White dots are towns, gold ones capitals', 'before'), ('x4', 'Four times closer', 'before'), ('x16', 'Sixteen times closer', 'before'), ('rock', 'The rock of the world: before, granite almost everywhere; after, the beds', 'column')]
    ims = [[Image.open(f'{I}{tag}_{k}_{a}.png').convert('RGBA') for a in (b, 'after')] for k, _, b in rows]
    # A planet is wider than the frame: only what the map fills, the same cut for both.
    boxes = [p[0].getchannel('A').getbbox() for p in ims]
    ims = [[q.crop(b).convert('RGB') for q in p] for p, b in zip(ims, boxes)]
    hs = [round(p[0].height * W / p[0].width) for p in ims]
    im = Image.new('RGB', (2 * W + 10, 76 + sum(h + 32 for h in hs) + 40), 'white'); d = ImageDraw.Draw(im); d.text((10, 8), title, fill='black', font=F)
    for c, n in enumerate(('Before: the app now', 'After: the continents wear their sediments, and the towns read the rock')): d.text((c * (W + 10) + 10, 42), n, fill='black', font=F)
    y = 76
    for (k, text, _), p, h in zip(rows, ims, hs):
        d.text((10, y + 5), text, fill='black', font=S)
        for c, q in enumerate(p): im.paste(q.resize((W, h), Image.LANCZOS if k not in ('rock', 'close') else Image.NEAREST if k == 'close' else Image.BOX), (c * (W + 10), y + 30))
        a, b = (np.asarray(q).astype(int) for q in p); m = np.abs(a - b).max(2) > 30; more = ''
        if k == 'whole':
            # The window a quarter as wide with the most changed pixels, off the map's edge, in cells of a map 2 048 wide.
            s = m.cumsum(0).cumsum(1); hh, ww = m.shape[0] // 4, m.shape[1] // 4
            t = s[hh:, ww:] - s[:-hh, ww:] - s[hh:, :-ww] + s[:-hh, :-ww]; yy, xx = np.unravel_index(t.argmax(), t.shape)
            more = f'; most changed around cell {round((xx + ww / 2) * 2048 / m.shape[1])},{round((yy + hh / 2) * 2048 / m.shape[1])}'
        print(f'{tag:10} {k:6} clearly different pixels {100 * m.mean():5.1f} %; mean change of brightness {(b.mean() - a.mean()):+.2f}; black or empty {[round(float(100 * (x.max(2) < 8).mean()), 1) for x in (a, b)]}; colours {[len(np.unique(x.reshape(-1, 3), axis=0)) for x in (a, b)]}{more}')
        y += h + 32
    x = 10
    for n, i in LEGEND:
        d.rectangle([x, y + 10, x + 22, y + 30], fill=COLS[i], outline='black'); d.text((x + 28, y + 9), n, fill='black', font=S); x += 60 + 11 * len(n)
    os.makedirs(O, exist_ok=True); im.save(f'{O}{tag}.jpg', quality=88)
