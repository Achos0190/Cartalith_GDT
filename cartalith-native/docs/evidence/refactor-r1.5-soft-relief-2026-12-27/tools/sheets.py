"""The owner's sheets: A (today) beside B, C and D at the same place and zoom, every frame pasted pixel for pixel (no scaling; only the whole planet is halved, by plain averaging), saved without colour thinning. Checked by numbers.
sheets.py <frames> <out>"""
import sys, os
import numpy as np
from PIL import Image, ImageDraw, ImageFont
F, O = sys.argv[1:3]; os.makedirs(O, exist_ok=True); W = 640; f = ImageFont.truetype('arial.ttf', 17); b = ImageFont.truetype('arialbd.ttf', 20)
P = [('1_mountain_close', '9701', 'sheet1', 'Volcanic island, 250 km wide map, about 15 times zoom: the steepest ground (the place of the last pictures)'),
     ('2_mountain_coast', '7103', 'sheet1', 'Mountain by the sea, 800 km wide map, about 21 times zoom (the place of the last pictures)'),
     ('3_ordinary_mountain', 'ord', 'mount64', 'Mountains on an ordinary 800 km map, 64 times zoom'), ('4_plain', 'ord', 'plain16', 'Plain on an ordinary 800 km map, 16 times zoom'),
     ('5_coast', 'ord', 'coast16', 'Coast on an ordinary 800 km map, 16 times zoom'), ('6_planet', 'planet', 'raster', 'Whole planet as the app shows it'),
     ('7_planet_mountain', 'planet', 'mount64', 'Mountains on the planet, 64 times zoom')]
A = [('today', 'A  today'), ('B', 'B  softer light when zoomed in'), ('C', 'C  B, and lower, rounder bumps on steep ground'), ('D', 'D  C, and weaker light everywhere')]
for name, t, v, what in P:
    for l, ln in (('nat', 'Natural Vibrant'), ('sat', 'Satellite relief')):
        ims = [Image.open(f'{F}/{t}_{l}_{v}_{a}.png').convert('RGB') for a, _ in A]
        if v == 'raster': ims = [i.resize((i.width // 2, i.height // 2), Image.BOX) for i in ims]
        w, h = ims[0].size; s = Image.new('RGB', (2 * w + 10, 2 * (h + 32) + 40), 'white'); d = ImageDraw.Draw(s); d.text((8, 9), f'{ln}. {what}', 'black', f)
        for k, (i, (_, n)) in enumerate(zip(ims, A)): x, y = (k % 2) * (w + 10), 40 + (k // 2) * (h + 32); d.text((x + 8, y + 4), n, 'black', b); s.paste(i, (x, y + 30))
        s.save(f'{O}/{name}_{l}.jpg', quality=95, subsampling=0)
        q = [np.asarray(i).astype(int) for i in ims]; print(name, l, s.size, 'spread', [round(float(z.std()), 1) for z in q], 'share of pixels that differ from A by over 3', [round(100 * float((np.abs(z - q[0]).max(2) > 3).mean()), 1) for z in q[1:]], 'black %', [round(100 * float((z.max(2) < 8).mean()), 2) for z in q])
