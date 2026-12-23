"""The owner's sheets of OG-11b and OG-11c (OG-10), before and after, from the frames of `app_tiles.gd`; prints how much of each picture differs and where.
  sheet.py <frames dir> <out dir> <tag=title> ..."""
import os, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFont
I, O = sys.argv[1] + '/', sys.argv[2] + '/'
F, S = ImageFont.truetype('arial.ttf', 24), ImageFont.truetype('arial.ttf', 19)
W, H = 950, 730
for spec in sys.argv[3:]:
    tag, title = spec.split('=', 1)
    im = Image.new('RGB', (2 * W + 10, 78 + 3 * (H + 34)), 'white'); d = ImageDraw.Draw(im); d.text((10, 8), title, fill='black', font=F)
    for c, n in enumerate(('Before', 'After')): d.text((c * (W + 10) + 10, 44), n, fill='black', font=F)
    for r, (s, l) in enumerate((('x1', 'whole map'), ('x8', '8 times closer, where most changes'), ('x32', '32 times closer, the same place'))):
        y = 78 + r * (H + 34); d.text((10, y + 5), l + ' (red box: what differs)', fill='black', font=S); p = []
        for c, a in enumerate(('before', 'after')):
            q = Image.open(f'{I}{tag}_{s}_{a}.png').convert('RGB'); p.append(np.asarray(q).astype(int)); im.paste(q, (c * (W + 10), y + 30))
        far = np.abs(p[0] - p[1]).max(2) > 30
        ys, xs = np.nonzero(far)
        print(f'{tag:12} {s:4} clearly different {100 * far.mean():6.3f} % of the picture' + (f', in x {xs.min()} to {xs.max()}, y {ys.min()} to {ys.max()}' if len(xs) else ''))
        if len(xs):
            for c in (0, 1):
                x0 = c * (W + 10); d.rectangle((x0 + max(xs.min() - 6, 0), y + 30 + max(ys.min() - 6, 0), x0 + min(xs.max() + 6, W - 1), y + 30 + min(ys.max() + 6, H - 1)), outline='red', width=2)
    os.makedirs(O, exist_ok=True); im.save(f'{O}{tag}.jpg', quality=88)
