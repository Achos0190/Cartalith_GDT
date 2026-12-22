"""The owner's sheets of LC-31 (OG-10): today, the new order as checked, the new order with this step, each at the same places, from the frames of
`app_tiles.gd`. Prints how much of each frame differs.  sheet.py <frames dir> <out dir>"""
import os, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFont
I, O = sys.argv[1] + '/', sys.argv[2] + '/'
F, S = ImageFont.truetype('arial.ttf', 24), ImageFont.truetype('arial.ttf', 19)
ARMS = [('today', 'Today'), ('c2', 'New order, as you saw it'), ('new', 'New order with this step')]
SHEETS = [('near150_4242', '1776_912', '150 km wide map, seed 4242'), ('v400c', '1840_880', '400 km wide map, seed 1999'),
          ('v3200b', '1572_1061', '3,200 km wide map, seed 555: the worst place'), ('c800_12345', '80_112', '800 km wide map, seed 12345: a river on flat land')]
for tag, spot, title in SHEETS:
    rows = [('whole', 'whole map'), (spot + '_x4', '4 times closer'), (spot + '_x16', '16 times closer')]
    W, H = 760, 584; im = Image.new('RGB', (3 * W + 20, 78 + 3 * (H + 34)), 'white'); d = ImageDraw.Draw(im); d.text((10, 8), title, fill='black', font=F)
    for c, (_, name) in enumerate(ARMS): d.text((c * (W + 10) + 10, 44), name, fill='black', font=F)
    for r, (s, l) in enumerate(rows):
        y = 78 + r * (H + 34); d.text((10, y + 5), l, fill='black', font=S); p = []
        for c, (a, _) in enumerate(ARMS):
            q = Image.open(f'{I}{tag}_{s}_{a}.png').convert('RGB'); p.append(np.asarray(q).astype(int)); im.paste(q.resize((W, H), Image.LANCZOS), (c * (W + 10), y + 30))
        far = lambda a, b: 100 * (np.abs(p[a] - p[b]).max(2) > 30).mean()
        print(f'{tag:13} {l:16} clearly different pixels: new order against today {far(1, 0):5.1f} %, this step against today {far(2, 0):5.1f} %, against the new order {far(2, 1):5.1f} %; black or empty {[round(100 * (x.max(2) < 8).mean(), 1) for x in p]}')
    os.makedirs(O, exist_ok=True); im.save(f'{O}{tag}.jpg', quality=88)
