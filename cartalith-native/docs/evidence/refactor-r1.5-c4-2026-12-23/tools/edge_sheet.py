"""One close sheet of a belt's edge: today, the first form (its wall), now; whole, 4 and 16 times closer.  edge_sheet.py <frames dir> <out jpg>"""
import sys
from PIL import Image, ImageDraw, ImageFont
F, S = ImageFont.truetype('arial.ttf', 24), ImageFont.truetype('arial.ttf', 18); W = 640
rows = [('x4', '800 km wide (seed 1204), the edge of a mountain belt, about 200 km across'), ('x16', 'The same edge, about 50 km across')]
ims = [[Image.open(f'{sys.argv[1]}/edge_{k}_{a}.png').convert('RGB') for a in ('before', 'first', 'after')] for k, _ in rows]
h = round(ims[0][0].height * W / ims[0][0].width); im = Image.new('RGB', (3 * W + 20, 50 + 2 * (h + 32)), 'white'); d = ImageDraw.Draw(im)
for c, n in enumerate(('Today', 'The form you saw: a step along the edge', 'Now')): d.text((c * (W + 10) + 10, 10), n, fill='black', font=F)
for r, (p, (_, t)) in enumerate(zip(ims, rows)):
    d.text((10, 50 + r * (h + 32) + 5), t, fill='black', font=S)
    for c, q in enumerate(p): im.paste(q.resize((W, h), Image.LANCZOS), (c * (W + 10), 80 + r * (h + 32)))
im.save(sys.argv[2], quality=90)
