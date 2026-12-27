"""Town sheets: is a ring drawn where the redrawn world of that side has a town? Style sheets: is the left panel's first row the redrawn `off`, wherever in it the picture lies?  rings_styles.py <frames> <sheets>"""
import sys
import numpy as np
from PIL import Image
I, S = sys.argv[1] + '/', sys.argv[2] + '/'; W = 860
for tag, mx, my, z in (('9104c', 479, 640, 10), ('9601c', 443, 239, 14), ('9603c', 340, 292, 10)):
    ppc = 950 / 1024 * z; mx, my = min(max(mx, 475 / ppc), 1024 - 475 / ppc), min(max(my, 305 / ppc), 655 - 305 / ppc)
    im = np.asarray(Image.open(f'{S}{tag}_sat.jpg').convert('RGB')).astype(int); h0 = round(im.shape[0]); f0 = Image.open(f'{I}{tag}_sat_0_off.png').convert('RGBA'); b = f0.getchannel('A').getbbox(); y = 76 + round((b[3] - b[1]) * W / (b[2] - b[0])) + 32 + 30
    for c, arm in enumerate(('off', 'on')):
        pan = im[y:y + 552, c * (W + 10):c * (W + 10) + W]; out = []
        for other in ('off', 'on'):
            n = []
            for l in open(f'{I}{tag}_{other}_towns.txt', encoding='utf-8'):
                x, t, kind, people, name = l.split(' ', 4); sx, sy = ((float(x) + .5 - mx) * ppc + 475) * W / 950, ((float(t) + .5 - my) * ppc + 305) * W / 950
                if 12 < sx < W - 12 and 12 < sy < pan.shape[0] - 12:
                    a = np.linspace(0, 6.283, 40); p = pan[(sy + 8 * np.sin(a)).round().astype(int), (sx + 8 * np.cos(a)).round().astype(int)]; n.append((x, t, kind, people, bool(((p[:, 0] - p[:, 1:].max(1)) > 60).mean() > .5)))
            out.append(f'towns of the {other} world and whether ringed here: {n}')
        print(tag, 'panel', arm, '|', ' | '.join(out))
for tag in ('naturalvibrant', 'atlas', 'ink', 'satelliterelief', 'watercolor', 'print', 'celtoon', 'antique'):
    sh = Image.open(f'{S}style_{tag}.jpg').convert('RGB'); h = (sh.height - 76) // 3 - 32; q = [np.asarray(Image.open(f'{I}7107s_{tag}_1_{a}.png').convert('RGB').resize((W, h), Image.LANCZOS)).astype(float) for a in ('off', 'on')]
    pan = [np.asarray(sh.crop((c * (W + 10), 106, c * (W + 10) + W, 106 + h))).astype(float) for c in (0, 1)]
    print(tag, 'left from off, from on', *(round(np.abs(pan[0] - x).mean(), 1) for x in q), '| right from on, from off', *(round(np.abs(pan[1] - x).mean(), 1) for x in q[::-1]), '| spreads', *(round(p.std()) for p in pan))
