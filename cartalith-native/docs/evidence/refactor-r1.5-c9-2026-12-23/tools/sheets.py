"""C-9's sheets: before over after, x1, x4 and x16; a red box on the wider pictures round the next one. And by script, what differs and what the caldera's middle shows.
sheets.py <run dir with before/ and after/> <out dir>"""
import json, os, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFont
R, O = sys.argv[1:3]; V = json.loads(open(os.path.dirname(os.path.abspath(__file__)) + '/views.json').read())['views']; F = ImageFont.truetype('C:/Windows/Fonts/segoeui.ttf', 16)
NAME = {'arch24601': ('1_archipelago_24601', 'Archipelago 24601, 800 km'), 'isl8': ('2_island_world_8', 'Island world 8, 800 km'), 's800': ('3_supervolcano_74259', 'Supercontinent 74259, 800 km')}
os.makedirs(O, exist_ok=True)
for t, vs in V.items():
    pics = {(a, v[0]): Image.open(f'{R}/{a}/{t}_{v[0]}_nv.png').convert('RGB') for a in ('before', 'after') for v in vs}
    w, h = pics['before', 'x1'].size; s = Image.new('RGB', (3 * (w + 6) - 6, 2 * (h + 26)), (24, 24, 24)); d = ImageDraw.Draw(s); gh = 2048 * h / w
    mid = lambda v: tuple(min(max(c, H / v[3] / 2), H - H / v[3] / 2) for c, H in ((v[1], 2048), (v[2], gh)))
    for r, a in enumerate(('before', 'after')):
        for c, v in enumerate(vs):
            x, y = c * (w + 6), r * (h + 26); s.paste(pics[a, v[0]], (x, y + 24)); d.text((x + 4, y + 1), f'{NAME[t][1]}, {v[3]} times: {a}', fill=(238, 238, 238), font=F)
            if c < 2:
                n = vs[c + 1]; (mx, my), (nx, ny) = mid(v), mid(n); k = w * v[3] / 2048; hw, hh = w * v[3] / n[3] / 2, h * v[3] / n[3] / 2
                px, py = x + w / 2 + (nx - mx) * k, y + 24 + h / 2 + (ny - my) * k; d.rectangle((px - hw, py - hh, px + hw, py + hh), outline=(230, 40, 40), width=2)
    s.save(f'{O}/{NAME[t][0]}.jpg', quality=88)
    for v in vs:
        A, B = (np.asarray(pics[a, v[0]]).astype(int) for a in ('before', 'after')); D = abs(A - B).max(-1); m = B[h // 2 - 20:h // 2 + 20, w // 2 - 20:w // 2 + 20].reshape(-1, 3); n = A[h // 2 - 20:h // 2 + 20, w // 2 - 20:w // 2 + 20].reshape(-1, 3)
        print(f'{t} {v[0]:4} pixels that differ {100 * (D > 0).mean():.2f} %, clearly (over 20) {100 * (D > 20).mean():.2f} %; middle 40 px, mean colour {n.mean(0).astype(int)} > {m.mean(0).astype(int)}')
