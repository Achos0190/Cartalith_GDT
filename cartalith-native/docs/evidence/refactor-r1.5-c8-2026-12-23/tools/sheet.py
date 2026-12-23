"""C-8's sheets for the owner (OG-10): before and after, side by side: the whole map and a closer window with the towns, then the rock layer,
from the frames of `app_tiles.gd`. Prints how much of each frame differs.  sheet.py <frames dir> <out dir> <tag=title> ..."""
import os, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFont
I, O = sys.argv[1] + '/', sys.argv[2] + '/'
F, S = ImageFont.truetype('arial.ttf', 24), ImageFont.truetype('arial.ttf', 18)
ARMS = [('before', 'Before: the guessed rock'), ('after', 'After: the rock of the world')]
# `sample_bridge::LITH_COLS`, the colours of the app's Lithology layer.
LEGEND = [('granite', 0), ('basalt', 1), ('andesite', 2), ('limestone', 3), ('sandstone', 4), ('shale', 5), ('metamorphic', 6)]
COLS = [(208, 150, 150), (78, 80, 94), (150, 112, 90), (212, 206, 170), (206, 180, 128), (122, 130, 120), (150, 120, 162)]
W = 860
for spec in sys.argv[3:]:
    tag, title = spec.split('=', 1)
    rows = [('whole', 'The whole map. White dots are towns, gold ones capitals'), ('x4', 'Four times closer'), ('x16', 'Sixteen times closer'), ('rock', 'The rock layer: what stone, ore and soil are taken from')]
    ims = [[Image.open(f'{I}{tag}_{k}_{a}.png').convert('RGBA') for a, _ in ARMS] for k, _ in rows]
    # A planet is wider than the frame: only what the map fills, the same cut for both.
    ims = [[q.crop(p[0].getchannel('A').getbbox()).convert('RGB') for q in p] for p in ims]
    hs = [round(p[0].height * W / p[0].width) for p in ims]
    im = Image.new('RGB', (2 * W + 10, 76 + sum(h + 32 for h in hs) + 40), 'white'); d = ImageDraw.Draw(im); d.text((10, 8), title, fill='black', font=F)
    for c, (_, n) in enumerate(ARMS): d.text((c * (W + 10) + 10, 42), n, fill='black', font=F)
    y = 76
    for (k, text), p, h in zip(rows, ims, hs):
        d.text((10, y + 5), text, fill='black', font=S)
        for c, q in enumerate(p): im.paste(q.resize((W, h), Image.LANCZOS if k != 'rock' else Image.BOX), (c * (W + 10), y + 30))
        a, b = (np.asarray(q).astype(int) for q in p)
        print(f'{tag:10} {k:6} clearly different pixels {100 * (np.abs(a - b).max(2) > 30).mean():5.1f} %; black or empty {[round(float(100 * (x.max(2) < 8).mean()), 1) for x in (a, b)]}; colours {[len(np.unique(x.reshape(-1, 3), axis=0)) for x in (a, b)]}')
        y += h + 32
    x = 10
    for n, i in LEGEND:
        d.rectangle([x, y + 10, x + 22, y + 30], fill=tuple(COLS[i]), outline='black'); d.text((x + 28, y + 9), n, fill='black', font=S); x += 60 + 11 * len(n)
    os.makedirs(O, exist_ok=True); im.save(f'{O}{tag}.jpg', quality=88)
