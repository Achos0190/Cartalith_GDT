"""The owner's sheets of C-7: switch off beside on, from the frames of `on_tiles.gd`: per world and look the whole map and each place.
Judges each pair by numbers (nobody looks at them here) and fails on a frame that is empty or black, or on a pair of close frames that do not differ. After C-4's `sheets.py`.
sheets.py <frames dir> <out dir> <tag=title=place 1|place 2|...> ...   A place that may stay the same starts with '~'."""
import os, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFont
I, O = sys.argv[1] + '/', sys.argv[2] + '/'
F, S = ImageFont.truetype('arial.ttf', 24), ImageFont.truetype('arial.ttf', 18)
W = 860  # one picture's width on the sheet
bad = 0
os.makedirs(O, exist_ok=True)
for spec in sys.argv[3:]:
    tag, title, places = spec.split('=', 2)
    for look, name in (('sat', 'Satellite relief'), ('nat', 'Natural Vibrant')):
        rows = []
        for k, text in enumerate(['~The whole map'] + places.split('|')):
            p = [Image.open(f'{I}{tag}_{look}_{k}_{a}.png').convert('RGBA') for a in ('off', 'on')]
            box = p[0].getchannel('A').getbbox()  # a planet does not fill the frame: the same cut for both
            p = [q.crop(box).convert('RGB') for q in p]
            a, b = (np.asarray(q).astype(int) for q in p)
            diff = 100 * (np.abs(a - b).max(2) > 30).mean(); black = [100 * (q.max(2) < 8).mean() for q in (a, b)]; cols = [len(np.unique(q.reshape(-1, 3), axis=0)) for q in (a, b)]
            ok = max(black) < 5 and min(cols) > 500 and (text[0] == '~' or diff > 0)
            bad += not ok
            print(f'{tag} {look} {k} clearly different {diff:5.1f} %  brightness {b.mean() - a.mean():+.2f}  black {black[0]:.1f} {black[1]:.1f} %  colours {cols[0]} {cols[1]}  {"ok" if ok else "BAD"}')
            rows.append((text.lstrip('~'), p, round(p[0].height * W / p[0].width)))
        im = Image.new('RGB', (2 * W + 10, 76 + sum(h + 32 for *_, h in rows)), 'white'); d = ImageDraw.Draw(im); d.text((10, 8), f'{title}. {name}', fill='black', font=F)
        for c, n in enumerate(('Off: the app today', 'On: volcanoes under 10 000 years come after the ice')): d.text((c * (W + 10) + 10, 42), n, fill='black', font=F)
        y = 76
        for text, p, h in rows:
            d.text((10, y + 5), text, fill='black', font=S)
            for c, q in enumerate(p): im.paste(q.resize((W, h), Image.LANCZOS), (c * (W + 10), y + 30))
            y += h + 32
        im.save(f'{O}{tag}_{look}.jpg', quality=88)
sys.exit(bool(bad))
