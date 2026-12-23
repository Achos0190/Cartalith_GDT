"""The owner's sheets of LC-32 (OG-10): one a world, before and after, the date line in the middle, from the frames of `app_tiles.gd`. Prints, by picture, how strongly
the colour steps across the middle column of the frame against the other columns, and how much of the frame differs.  sheet.py <frames dir> <out dir>"""
import os, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFont
I, O = sys.argv[1] + '/', sys.argv[2] + '/'
F, S = ImageFont.truetype('arial.ttf', 24), ImageFont.truetype('arial.ttf', 19)
SHEETS = [('own2718', 'Whole planet, seed 2718'), ('earth', 'Whole planet, seed 5150, Earth-like'), ('archi', 'Whole planet, seed 4711, archipelago')]
W, H = 950, 730
def step(a):
    """The mean colour step from one pixel column to the next: the largest of the five across the date line, against every other column."""
    a = a.astype(float); a = a[(a.max(2) > 8).all(1)]
    d = np.abs(a[:, 1:] - a[:, :-1]).max(2).mean(0); c = W // 2 - 1
    seam = d[c - 2:c + 3].max(); rest = np.delete(d, range(c - 2, c + 3))
    return f'{seam:5.1f} at the line, others median {np.median(rest):4.1f}, {100 * (rest >= seam).mean():3.0f} % of them step more'
for tag, title in SHEETS:
    im = Image.new('RGB', (2 * W + 10, 78 + 3 * (H + 34)), 'white'); d = ImageDraw.Draw(im); d.text((10, 8), title + '. The date line runs down the middle of every picture (black marks).', fill='black', font=F)
    for c, n in enumerate(('Before', 'After')): d.text((c * (W + 10) + 10, 44), n, fill='black', font=F)
    for r, (s, l) in enumerate((('whole', 'whole planet'), ('x4', '4 times closer, where the land fitted worst'), ('x16', '16 times closer, where the land fitted worst'))):
        y = 78 + r * (H + 34); d.text((10, y + 5), l, fill='black', font=S); p = []
        for c, a in enumerate(('before', 'after')):
            q = Image.open(f'{I}{tag}_{s}_{a}.png').convert('RGB'); p.append(np.asarray(q)); im.paste(q, (c * (W + 10), y + 30))
            x = c * (W + 10) + W // 2
            for yy in (y + 22, y + 30 + H - 8): d.line((x, yy, x, yy + 8), fill='black', width=3)
            print(f'{tag:8} {s:5} {a:6} colour step {step(p[c])}')
        print(f'{tag:8} {s:5} clearly different pixels {100 * (np.abs(p[0].astype(int) - p[1]).max(2) > 30).mean():.1f} %')
    os.makedirs(O, exist_ok=True); im.save(f'{O}{tag}.jpg', quality=88)
