"""The owner's sheets of this lane: switch off beside on, with the towns marked where a spec asks for it, from the frames of `on_tiles.gd`: per world and look the whole map and each place.
Judges each pair by numbers (nobody looks at them here) and fails on a frame that is empty or black, or on a pair of close frames that do not differ. After C-4's `sheets.py`.
sheets.py <frames dir> <out dir> <tag=title=off title=on title=x,y,zoom of each place;...=place 1|place 2|... [=towns]> ...   A place that may stay the same starts with '~'."""
import os, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFont
I, O = sys.argv[1] + '/', sys.argv[2] + '/'
F, S = ImageFont.truetype('arial.ttf', 24), ImageFont.truetype('arial.ttf', 18)
W = 860  # one picture's width on the sheet
bad = 0
os.makedirs(O, exist_ok=True)
for spec in sys.argv[3:]:
    tag, title, t_off, t_on, at, places, *marks = spec.split('='); at = [tuple(map(float, q.split(','))) for q in at.split(';')]
    towns = [[l.split(' ', 4) for l in open(f'{I}{tag}_{a}_towns.txt', encoding='utf-8')] for a in ('off', 'on')]
    for look, name in (('sat', 'Satellite relief'), ('nat', 'Natural Vibrant'))[:1 if tag.endswith('l') else 2]:  # lava is drawn in Satellite relief alone (`lava_flows` 0 in the other look)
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
        for c, n in enumerate((t_off, t_on)): d.text((c * (W + 10) + 10, 42), n, fill='black', font=F)
        y = 76
        for text, p, h in rows:
            d.text((10, y + 5), text, fill='black', font=S)
            for c, q in enumerate(p):
                q = q.resize((W, h), Image.LANCZOS); n = [t for t, *_ in rows].index(text)
                if marks and n:  # on the close-ups: a ring on every town, with its name
                    e = ImageDraw.Draw(q); mx, my, zoom = at[n - 1]; ppc = 950 / 1024 * zoom; gh = 655
                    mx, my = min(max(mx, 475 / ppc), 1024 - 475 / ppc), min(max(my, 305 / ppc), gh - 305 / ppc)
                    for tx, ty, kind, people, name in towns[c]:
                        sx, sy = ((float(tx) + .5 - mx) * ppc + 475) * W / 950, ((float(ty) + .5 - my) * ppc + 305) * W / 950
                        if 0 < sx < W and 0 < sy < h: e.ellipse((sx - 9, sy - 9, sx + 9, sy + 9), outline='white', width=4); e.ellipse((sx - 9, sy - 9, sx + 9, sy + 9), outline='red', width=2); e.text((sx + 12, sy - 9), f'{name.strip()} ({kind}, {people})', fill='white', font=S, stroke_width=3, stroke_fill='black')
                im.paste(q, (c * (W + 10), y + 30))
            y += h + 32
        im.save(f'{O}{tag}_{look}.jpg', quality=88)
sys.exit(bool(bad))
