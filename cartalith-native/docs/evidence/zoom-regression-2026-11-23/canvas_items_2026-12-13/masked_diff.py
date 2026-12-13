# usage: python -I masked_diff.py <dirA> <tagA> <dirB> <tagB> ; phone shots: % of differing pixels OUTSIDE the
# onboarding toasts and the status-bar clock (rectangles below, full-resolution 1080x2340 pixels, read off the diff images)
import sys
from PIL import Image, ImageChops
da, ta, db, tb = sys.argv[1:5]
MASK = [(0, 0, 1080, 60), (190, 1090, 890, 1250), (0, 1520, 700, 1770), (190, 1770, 890, 1930)]
for name in ['fit', 'x1', 'x4', 'x16', 'x32', 'x64', 'pan16']:
    a = Image.open(f'{da}/shot_{ta}_{name}.png').convert('RGB'); b = Image.open(f'{db}/shot_{tb}_{name}.png').convert('RGB')
    d = ImageChops.difference(a, b).convert('L')
    px = d.load(); w, h = d.size; n = diff = mx = 0
    for y in range(h):
        for x in range(w):
            if any(x0 <= x < x1 and y0 <= y < y1 for x0, y0, x1, y1 in MASK):
                continue
            n += 1; v = px[x, y]
            if v: diff += 1; mx = max(mx, v)
    print(f'{name:6s} outside toasts/clock: max {mx:3d}  differing {100 * diff / n:.4f} %  ({diff} px)')
