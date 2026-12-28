"""`on_v.gd agree`: the lava's own change (on minus off) in the tile, the export and the screen over the same cells.  agree_read.py <pics>"""
import glob, os, sys
import numpy as np
from PIL import Image
I = sys.argv[1] + '/agree_'
im = lambda p: np.asarray(Image.open(p).convert('RGB')).astype(float)
for tag in sorted({os.path.basename(p).split('_')[1] for p in glob.glob(I + '*_tile_on.png')}):
    t = [im(f'{I}{tag}_tile_{a}.png') for a in ('off', 'on')]; e = [im(f'{I}{tag}_export_{a}.png') for a in ('off', 'on')]; s = [im(f'{I}{tag}_screen_{a}.png') for a in ('off', 'on')]
    m = (e[0].shape[1] - 8192) // 2; best = None
    for dy in range(-12, 13):
        for dx in range(-12, 13):
            y, x = m + round(327.5 * 8) - 4 + dy, m + 448 * 8 - 4 + dx; c = [q[y:y + 164, x:x + 256] for q in e]; r = np.abs((c[1] - c[0]) - (t[1] - t[0])).mean()
            if best is None or r < best[0]: best = (r, dx, dy, c)
    r, dx, dy, c = best; dt, de = t[1] - t[0], c[1] - c[0]; on = (np.abs(dt).max(2) > 3) | (np.abs(de).max(2) > 3)
    print(f'{tag:16} tile against export (shift {dx},{dy}): lava pixels {(np.abs(dt).max(2) > 3).sum()} and {(np.abs(de).max(2) > 3).sum()}, correlation of the change {np.corrcoef(dt[on].ravel(), de[on].ravel())[0, 1]:.3f}, difference there p50 {np.median(np.abs(dt - de)[on]):.1f} p95 {np.percentile(np.abs(dt - de)[on], 95):.1f} of 255', end='; ')
    w = s[0].shape[1]; k = w / 1024; ds = s[1] - s[0]; y0, x0 = round(327 * k), round(448 * k); a = ds[y0:y0 + round(20 * k), x0:x0 + round(32 * k)]; n = 160 // round(20 * k); b = dt[2:162].reshape(round(20 * k), n, round(32 * k), n, 3).mean((1, 3)) if n * round(20 * k) == 160 else None
    on = (np.abs(a).max(2) > 3); print(f'screen {w} wide: lava pixels {on.sum()}' + (f', correlation with the tile averaged to its pixels {np.corrcoef(a.ravel(), b.ravel())[0, 1]:.2f}' if b is not None else ''))
