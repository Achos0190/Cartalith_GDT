"""World-look study: the before-and-after sheet of the colour advice.
  colour_sheet.py <out.jpg> <picture dir> <view> <armA> <armB> <labelA> <labelB> <own A json> <own B json> <fantasy json> <tag=label> ...
Left: each map in arm A and arm B. Right: per class a swatch of ours in A, ours in B and the middle of the eight fantasy maps
(each the measured picture colour, L / C / h under it); `-` where a class does not occur."""
import sys, json
from PIL import Image, ImageDraw
out, d, view, a, b, la, lb, ja, jb, jf = sys.argv[1:11]; maps = [m.split('=', 1) for m in sys.argv[11:]]
A, B, F = json.load(open(ja))['middle'], json.load(open(jb))['middle'], json.load(open(jf))
tw = 520; ims = [[Image.open(f'{d}/{t}_{view}_{x}.png').convert('RGB') for x in (a, b)] for t, _ in maps]
ims = [[im.resize((tw, round(im.size[1] * tw / im.size[0])), Image.LANCZOS) for im in r] for r in ims]
H = sum(r[0].size[1] + 18 for r in ims); sw = 330
sh = Image.new('RGB', (tw * 2 + 8 + sw, max(H, 560)), (24, 24, 24)); dr = ImageDraw.Draw(sh); y = 0
for (t, l), r in zip(maps, ims):
    for i, im in enumerate(r):
        dr.text((i * (tw + 4) + 3, y + 3), f'{l}: {(la, lb)[i]}', fill=(235, 235, 235)); sh.paste(im, (i * (tw + 4), y + 18))
    y += r[0].size[1] + 18
x0 = tw * 2 + 14; dr.text((x0, 3), f'{la} | {lb} | 8 fantasy maps', fill=(235, 235, 235))
names = [('grass', 'grass'), ('dry_grass', 'dry grass'), ('forest', 'forest'), ('desert', 'desert'), ('rock', 'rock, mountain'), ('snow', 'snow'), ('shallow', 'shallow sea'), ('middle', 'middle sea'), ('deep', 'deep sea')]
for k, (n, label) in enumerate(names):
    yy = 22 + k * 58; dr.text((x0, yy), label, fill=(200, 200, 200))
    for i, src in enumerate((A, B, F)):
        if n in src:
            c = src[n]; dr.rectangle([x0 + i * 104, yy + 13, x0 + i * 104 + 98, yy + 40], fill=tuple(c['rgb']))
            dr.text((x0 + i * 104 + 2, yy + 42), f"{c['L']:.0f}/{c['C']:.0f}/{c['h']:.0f}", fill=(170, 170, 170))
        else:
            dr.text((x0 + i * 104 + 40, yy + 20), '-', fill=(170, 170, 170))
sh.save(out, quality=90)
