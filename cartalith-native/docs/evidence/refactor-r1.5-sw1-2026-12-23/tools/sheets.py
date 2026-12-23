"""The owner's sheets of SW-1 (OG-10), one a world, two columns (today, all three switched on), from the frames of `app_tiles.gd`. Prints for each frame how
much differs clearly and how much is empty.  sheets.py <frames dir> <spots file> <out dir>"""
import sys, os
import numpy as np
from PIL import Image, ImageDraw, ImageFont
I, SP, O = sys.argv[1] + '/', sys.argv[2], sys.argv[3] + '/'
F, S = ImageFont.truetype('arial.ttf', 24), ImageFont.truetype('arial.ttf', 19)
TITLES = {'m150': '150 km wide map, seed 4242', 'm400': '400 km wide map, seed 1999', 'm800': '800 km wide map, seed 246371', 'w3200': '3,200 km wide map, seed 555',
          'isl8': 'Island world, 800 km, seed 8', 'arch24601': 'Archipelago, 800 km, seed 24601', 'planet': 'A whole planet, seed 9001'}
spots = {}
for l in open(SP, encoding='utf-8'):
    c = l.rstrip('\n').split('|')
    if c[0] == 'SPOT' and c[2] in ('volcano', 'crater'): spots.setdefault(c[1], []).append((c[2], c[3].replace(',', '_')))
for tag, title in TITLES.items():
    if not os.path.exists(f'{I}{tag}_whole_new.png'): print('no frames of', tag); continue
    rows = [('whole', 'The whole map')] + [(f'{s}_x{z}', f'{z} times closer, round a {w}') for w, s in spots[tag] for z in (4, 16)]
    W, H = 950, 730; im = Image.new('RGB', (2 * W + 10, 78 + len(rows) * (H + 34)), 'white'); d = ImageDraw.Draw(im); d.text((10, 8), title, fill='black', font=F)
    for c, name in enumerate(['Today', 'All three switched on']): d.text((c * (W + 10) + 10, 44), name, fill='black', font=F)
    for r, (s, l) in enumerate(rows):
        y = 78 + r * (H + 34); d.text((10, y + 5), l, fill='black', font=S); p = []
        for c, a in enumerate(['today', 'new']):
            q = Image.open(f'{I}{tag}_{s}_{a}.png').convert('RGB'); p.append(np.asarray(q).astype(int)); im.paste(q, (c * (W + 10), y + 30))
        far = 100 * (np.abs(p[1] - p[0]).max(2) > 30).mean()
        print(f'{tag:10} {l:36} clearly different pixels {far:5.1f} %; empty or black {[round(100 * (x.max(2) < 8).mean(), 1) for x in p]}; mean brightness {[round(x.mean(), 1) for x in p]}')
    os.makedirs(O, exist_ok=True); im.save(f'{O}{tag}.jpg', quality=88)
