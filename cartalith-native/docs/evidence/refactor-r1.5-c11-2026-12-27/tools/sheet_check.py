"""Two things `sheets.py` cannot say: that the town sheets differ by their rings, and that the lava pictures hold dark and glowing lava. By numbers, no eye.
sheet_check.py <frames dir> <sheets dir>"""
import sys
import numpy as np
from PIL import Image
I, S = sys.argv[1] + '/', sys.argv[2] + '/'
for tag in ('9104c', '9601c', '9603c'):
    im = np.asarray(Image.open(f'{S}{tag}_sat.jpg').convert('RGB')).astype(int)[76:]; l, r = im[:, :860], im[:, 870:1730]
    red = [int(((q[..., 0] > 190) & (q[..., 1] < 70) & (q[..., 2] < 70)).sum()) for q in (l, r)]; print(tag, 'ring pixels off, on', red)
for tag, n in (('24601l', 1), ('7107l', 1), ('9301l', 1), ('9104l', 1), ('9104l', 2)):
    for arm in ('off', 'on'):
        a = np.asarray(Image.open(f'{I}{tag}_sat_{n}_{arm}.png').convert('RGB')).astype(int); lum = a @ np.array([.2126, .7152, .0722])
        grey = (a.max(2) - a.min(2)) < 25; glow = (a[..., 0] > 150) & (a[..., 0] - a[..., 2] > 80) & (a[..., 0] - a[..., 1] > 40)
        print(tag, n, arm, f'dark neutral {100 * ((lum < 55) & grey).mean():.2f} %, glowing {int(glow.sum())} pixels')
