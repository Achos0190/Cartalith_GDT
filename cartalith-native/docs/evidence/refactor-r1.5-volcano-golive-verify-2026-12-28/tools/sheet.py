"""The before/after sheet for the owner from sheet.gd's pictures, and what differs in them.  sheet.py <pictures dir> <out .jpg>"""
import sys, numpy as np
from PIL import Image, ImageDraw, ImageFont
D, OUT = sys.argv[1:3]; W, H = 512, 328; font = ImageFont.truetype('arial.ttf', 17); big = ImageFont.truetype('arialbd.ttf', 21)
rows = [('62041', '257', 'World 62041, volcanic, 400 km wide', 'close-up 50 km wide: living volcanoes in old calderas, their craters dry'),
        ('61259', '689', 'World 61259, ordinary, 300 km wide', 'close-up 150 km wide: a living volcano'),
        ('63086', '268', 'World 63086, Earth-like, 1 400 km wide', 'close-up 175 km wide: a living volcano on the coast')]
g = 8; top = 34; cap = 26; blk = cap * 2 + 24 + 2 * (H + 24)
im = Image.new('RGB', (4 * W + 5 * g, top + 3 * blk + g), 'white'); d = ImageDraw.Draw(im)
d.text((g, 6), 'Volcanoes, sea floor and lava: BEFORE = today\'s working branch (cf8fb59b9), AFTER = the switch-on with its mend (e8619066b). Without labels, roads and towns.', fill='black', font=big)
for r, (seed, c, name, close) in enumerate(rows):
    y = top + r * blk; d.text((g, y + 4), f'{name}   (whole map above, {close} below)', fill='black', font=big)
    for k, (style, arm) in enumerate([('Natural', 'base'), ('Natural', 'mend'), ('Satellite', 'base'), ('Satellite', 'mend')]):
        x = g + k * (W + g); d.text((x, y + cap + 4), f"{'Natural Vibrant' if style == 'Natural' else 'Satellite relief'}, {'BEFORE' if arm == 'base' else 'AFTER'}", fill='black', font=font)
        for j, part in enumerate(['map', 'close' + c]): im.paste(Image.open(f'{D}/{seed}.{style}.{arm}.{part}.png').convert('RGB').resize((W, H), Image.LANCZOS), (x, y + cap + 26 + j * (H + 12)))
im.save(OUT, quality=91); print(im.size)
A = lambda s, st, a, p: np.asarray(Image.open(f'{D}/{s}.{st}.{a}.{p}.png').convert('RGB')).astype(int)
for seed, *_ in rows:
    for st in ('Natural', 'Satellite'):
        for p in ['map'] + {'62041': ['close257', 'close499'], '61259': ['close689', 'close217'], '63086': ['close268', 'close183']}[seed]:
            a, b = A(seed, st, 'base', p), A(seed, st, 'mend', p); q = np.sqrt(((a - b) ** 2).sum(2))
            print(f'{seed} {st} {p}: pixels that differ {(q > 0).mean() * 100:.1f} %, by over 30 steps {(q > 30).mean() * 100:.1f} %; mean colour before {a.mean((0, 1)).round()} after {b.mean((0, 1)).round()}; one-colour pictures {a.std() < 3 or b.std() < 3}')
