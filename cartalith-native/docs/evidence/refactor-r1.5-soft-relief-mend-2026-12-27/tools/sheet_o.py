"""The owner's sheets of 2026-12-27 (mend): before D, D as chosen, mended, at 4, 16 and 64 times. Frames pasted pixel for pixel, no scaling. sheet_o.py <frames> <out>"""
import sys, os
import numpy as np
from PIL import Image, ImageDraw, ImageFont
F, O = sys.argv[1:3]; os.makedirs(O, exist_ok=True); f = ImageFont.truetype('arial.ttf', 17); b = ImageFont.truetype('arialbd.ttf', 20)
P = [('steep_snow', 'st', 'Steep snow, 300 km wide map (seed 90017)'), ('steepest_ground', 'hi', 'The steepest ground of a 600 km wide map (seed 121), with next to no snow: D is kept there')]
A = [('before', 'Before D'), ('D', 'D as you chose it'), ('new', 'D, snow mended')]
for name, t, what in P:
    for l, ln in (('nat', 'Natural Vibrant'), ('sat', 'Satellite relief')):
        s = None
        for r, z in enumerate((4, 16, 64)):
            ims = [Image.open(f'{F}/{t}_{l}_z{z}_{a}.png').convert('RGB') for a, _ in A]; w, h = ims[0].size
            if s is None: s = Image.new('RGB', (3 * w + 20, 3 * (h + 32) + 40), 'white'); d = ImageDraw.Draw(s); d.text((8, 9), f'{ln}. {what}', 'black', f)
            for k, (i, (_, n)) in enumerate(zip(ims, A)): x, y = k * (w + 10), 40 + r * (h + 32); d.text((x + 8, y + 4), f'{n}, {z} times', 'black', b); s.paste(i, (x, y + 30))
            q = [np.asarray(i).astype(int) for i in ims]; e = np.abs(q[2] - q[1]).max(2)
            print(name, l, z, 'near white %', [round(100 * float((a.min(2) >= 250).mean()), 1) for a in q], 'mended against D: moved %', round(100 * float((e > 0).mean()), 1), 'max', int(e.max()))
        s.save(f'{O}/{name}_{l}.jpg', quality=95, subsampling=0)
