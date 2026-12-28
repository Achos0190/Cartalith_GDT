"""One sheet per look, the old default beside the new one, pasted pixel for pixel (the whole planet halved). pair.py <old frames> <new frames> <out>
Old: the app library from before the switch; new: the library with it. Neither run set a value of the look: only the look's name was chosen."""
import sys
from PIL import Image, ImageDraw, ImageFont
B, N, O = sys.argv[1:4]; f = ImageFont.truetype('arial.ttf', 17); b = ImageFont.truetype('arialbd.ttf', 20)
P = [('9701', 'sheet1', 'Volcanic island, 250 km wide map, about 15 times zoom'), ('7103', 'sheet1', 'Mountain by the sea, 800 km map, about 21 times zoom'), ('ord', 'mount64', 'Mountains, 800 km map, 64 times zoom'),
     ('ord', 'plain16', 'Plain, 800 km map, 16 times zoom'), ('ord', 'coast16', 'Coast, 800 km map, 16 times zoom'), ('planet', 'raster', 'Whole planet'), ('planet', 'mount64', 'Mountains on the planet, 64 times zoom')]
for l, name in (('nat', 'Natural Vibrant'), ('sat', 'Satellite relief')):
    rows = []
    for t, v, what in P:
        two = [Image.open(f'{d}/{t}_{l}_{v}_{a}.png').convert('RGB') for d, a in ((B, 'old'), (N, 'D'))]
        rows.append((what, [i.resize((i.width // 2, i.height // 2), Image.BOX) for i in two] if v == 'raster' else two))
    w = max(i.width for _, r in rows for i in r); s = Image.new('RGB', (2 * w + 10, 40 + sum(r[0].height + 32 for _, r in rows)), 'white'); d = ImageDraw.Draw(s); d.text((8, 8), f'{name}: left as it was, right as it is now', 'black', b); y = 40
    for what, r in rows:
        d.text((8, y + 6), what, 'black', f)
        for k, i in enumerate(r): s.paste(i, (k * (w + 10), y + 28))
        y += r[0].height + 32
    s.save(f'{O}/{l}_old_and_new.jpg', quality=95, subsampling=0); print(name, s.size)
