"""The owner's sheets of the volcano groups: today; heights limited cone by cone, with the settled sea floor (before this round, drawn by C-13's own library); groups limited too. Side by side, the whole map, then each place.
Judges every row by numbers (nobody looks at them here) and fails on a frame that is empty or black, or where the third column does not differ from the second.
sheets3.py <run dir of this round's library> <run dir of the library before> <out dir> <tag=title=place 1|place 2|...> ..."""
import os, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFont
I, BEFORE, O = sys.argv[1] + '/pics/', sys.argv[2] + '/pics/', sys.argv[3] + '/'
F, S = ImageFont.truetype('arial.ttf', 24), ImageFont.truetype('arial.ttf', 18)
W, ARMS = 620, ((I, 'off', 'Today'), (BEFORE, 'hf', 'Each volcano limited, the sea floor settled'), (I, 'hf', 'Groups of volcanoes limited too'))
bad = 0
os.makedirs(O, exist_ok=True)
for spec in sys.argv[4:]:
    tag, title, places = spec.split('=')
    for look, name in (('sat', 'Satellite relief'), ('nat', 'Natural Vibrant')):
        rows = []
        for k, text in enumerate(['The whole map'] + places.split('|')):
            p = [Image.open(f'{d}{tag}_{look}_{k}_{a}.png').convert('RGBA') for d, a, _ in ARMS]
            box = p[0].getchannel('A').getbbox(); p = [q.crop(box).convert('RGB') for q in p]
            n = [np.asarray(q).astype(int) for q in p]
            diff = [100 * (np.abs(n[i] - n[j]).max(2) > 30).mean() for i, j in ((0, 1), (1, 2))]
            black = max(100 * (q.max(2) < 8).mean() for q in n); cols = [len(np.unique(q.reshape(-1, 3), axis=0)) for q in n]
            ok = black < 5 and min(cols) > 500 and diff[1] > 0
            bad += not ok
            print(f'{tag} {look} {k} clearly different: limit {diff[0]:5.1f} %, groups {diff[1]:5.1f} %  black at most {black:.1f} %  colours {cols}  {"ok" if ok else "BAD"}')
            rows.append((text, p, round(p[0].height * W / p[0].width)))
        im = Image.new('RGB', (3 * W + 20, 76 + sum(h + 32 for *_, h in rows)), 'white'); d = ImageDraw.Draw(im); d.text((10, 8), f'{title}. {name}', fill='black', font=F)
        for c, (*_, t) in enumerate(ARMS): d.text((c * (W + 10) + 10, 44), t, fill='black', font=S)
        y = 76
        for text, p, h in rows:
            d.text((10, y + 5), text, fill='black', font=S)
            for c, q in enumerate(p): im.paste(q.resize((W, h), Image.LANCZOS), (c * (W + 10), y + 30))
            y += h + 32
        im.save(f'{O}{tag}_{look}.jpg', quality=88)
sys.exit(bool(bad))
