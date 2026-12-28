"""What each style's lava does to the picture, by numbers (OKLab times 100; about 2 is just visible).  styles_read.py <pics dir>
near<n>: tiles close up. `against its own ground`: the same pixel off and on, over the pixels that changed by 2 or more, p50 and p90. `against the ground beside it`: the lava's mean from the mean of unchanged land within 12 pixels, and that
divided by the ground's own spread there (under 1 it drowns). screen / tiles / export: how far their whole-map changes agree."""
import glob, os, sys
import numpy as np
from PIL import Image
from scipy.ndimage import binary_dilation
I = sys.argv[1] + '/'
def lab(c):
    v = c / 255; v = np.where(v <= .04045, v / 12.92, ((v + .055) / 1.055) ** 2.4)
    m = np.cbrt(v @ np.array([[.4122214708, .5363325363, .0514459949], [.2119034982, .6806995451, .1073969566], [.0883024619, .2817188376, .6299787005]]).T)
    return 100 * (m @ np.array([[.2104542553, .793617785, -.0040720468], [1.9779984951, -2.428592205, .4505937099], [.0259040371, .7827717662, -.808675766]]).T)
im = lambda p: np.asarray(Image.open(p).convert('RGB')).astype(float)
for tag in sorted({os.path.basename(p).split('_')[0] for p in glob.glob(I + '*_screen_on.png')}):
    o = []
    for n in (1, 2, 3):
        a, b = im(f'{I}{tag}_near{n}_off.png'), im(f'{I}{tag}_near{n}_on.png'); la, lb = lab(a), lab(b); e = np.linalg.norm(la - lb, axis=2); on = e >= 2
        if not on.any(): o.append(f'near{n} nothing{" (equal to the bit)" if (a == b).all() else ""}'); continue
        ring = binary_dilation(on, iterations=12) & (e < .5); d = lb[on].mean(0) - lb[ring].mean(0) if ring.any() else np.array([np.nan] * 3)
        u = d / np.linalg.norm(d); s = np.sqrt(((lb[ring] - lb[ring].mean(0)) @ u).std() ** 2)
        o.append(f'near{n} {100 * on.mean():4.1f} % own ground {np.median(e[on]):4.1f} p90 {np.percentile(e[on], 90):4.1f}, beside {np.linalg.norm(d):4.1f} ({np.linalg.norm(d) / max(s, 1e-6):3.1f} spreads)')
    d = {}
    for k in ('screen', 'tiles', 'export'):
        a, b = (Image.open(f'{I}{tag}_{k}_{x}.png').convert('RGB') for x in ('off', 'on'))
        if k == 'export' and a.width != 2048: m = (a.width - 2048) // 2; a, b = (q.crop((m, m, a.width - m, a.height - m)) for q in (a, b))
        a, b = (np.asarray(q).astype(float) for q in (a, b)); d[k] = np.abs(a - b).max(2); eq = (a == b).all()
        # one figure a cell of the world's grid, so that three sizes can be compared
        r = np.asarray(Image.fromarray((np.linalg.norm(lab(a) - lab(b), axis=2)).astype('f4')).resize((512, 328), Image.BOX)); d[k] = (r, eq)
    s, t, x = (d[k][0] for k in ('screen', 'tiles', 'export')); m = (s > 1) | (t > 1) | (x > 1)
    c = lambda p, q: np.corrcoef(p[m], q[m])[0, 1] if m.sum() > 5 else float('nan')
    o.append(f'whole map cells changed: screen {(s > 1).sum()} tiles {(t > 1).sum()} export {(x > 1).sum()}, agree (correlation) screen-tiles {c(s, t):.2f} tiles-export {c(t, x):.2f}; mean change there {s[m].mean() if m.any() else 0:.1f} {t[m].mean() if m.any() else 0:.1f} {x[m].mean() if m.any() else 0:.1f}; equal {[d[k][1] for k in d]}')
    print(f'{tag:16}', ' | '.join(o))
