# usage: python -I diff_shots.py <dirA> <tagA> <dirB> <tagB> <outdir> ; diffs every settled shot of A against B inside
# the map rectangle (shot_<tag>_rect.json); prints max and mean absolute channel difference and % of pixels differing;
# writes an amplified diff image (x8, clipped) per shot.
import sys, json, os
from PIL import Image, ImageChops
da, ta, db, tb, out = sys.argv[1:6]
os.makedirs(out, exist_ok=True)
x, y, w, h = [int(round(v)) for v in json.load(open(f'{da}/shot_{ta}_rect.json'))]
for name in ['fit', 'x1', 'x4', 'x16', 'x32', 'x64', 'pan16']:
    pa, pb = f'{da}/shot_{ta}_{name}.png', f'{db}/shot_{tb}_{name}.png'
    if not (os.path.exists(pa) and os.path.exists(pb)):
        print(name, 'missing'); continue
    a = Image.open(pa).convert('RGB').crop((x, y, x + w, y + h)); b = Image.open(pb).convert('RGB').crop((x, y, x + w, y + h))
    d = ImageChops.difference(a, b)
    px = list(d.getdata())
    n = len(px); diff = sum(1 for p in px if p != (0, 0, 0))
    mx = max(max(p) for p in px); mean = sum(sum(p) for p in px) / (3 * n)
    print(f'{name:6s} max {mx:3d}  mean {mean:.4f}  differing {100 * diff / n:.3f} %')
    d.point(lambda v: min(255, v * 8)).save(f'{out}/diff_{ta}_vs_{tb}_{name}.png')
