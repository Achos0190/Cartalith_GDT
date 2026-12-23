"""World-look study: what each drawing layer adds to the fine contrast of a picture, layer by layer switched off.
  grain_table.py <picture dir> <grid dir> <log of wl_tiles.gd> <tag> ...
Per world and view (x4 at 1.5 px a cell, x16p a plain and x16r relief at 6 px a cell), over land pixels only (water and a 3 px rim
left out):  fine = RMS of L* minus its 3 px Gaussian mean (wavelengths under about 12 px);  for an arm, `fine` with that layer off and
`moved` = mean |L* base - L* arm|.  For the base also:  even = 10th percentile over median of the per-block (32 px) fine contrast
(1 = spread evenly, 0 = calm areas exist);  bind = Pearson r between a block's fine contrast and the real relief in it (the standard
deviation of the world's own height inside the block, grid data, bilinear)."""
import sys, re, os, numpy as np
from scipy import ndimage as ndi
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wl_lib as W
pics, grids, log = sys.argv[1:4]; tags = sys.argv[4:]
mids = {}
for m in re.finditer(r'saved .*?/(\w+?)_(whole|x4|x16p|x16r)_(\w+)\.png level \d+ app level -?\d+ mid \(([\d.]+), ([\d.]+)\)', open(log).read()):
    mids[(m[1], m[2])] = (float(m[4]), float(m[5]))
arms = sorted({f.split('_', 2)[2][:-4] for f in os.listdir(pics) if f.endswith('.png')}, key=lambda a: (a != 'base', a))
PPC = {'whole': 0.375, 'x4': 1.5, 'x16p': 6.0, 'x16r': 6.0}
def fine(L, m): return L - W.smooth(L, m, 3.0)
print(f'{"world view":12s} {"base fine":>9s} {"even":>5s} {"bind":>5s} | ' + ' '.join(f'{a:>8s}' for a in arms[1:]))
for t in tags:
    z = W.grid(f'{grids}/{t}_height.f32'); wat = W.grid(f'{grids}/{t}_water.f32')
    for v in ['x4', 'x16p', 'x16r']:
        if (t, v) not in mids: continue
        L0 = W.lab(W.load(f'{pics}/{t}_{v}_base.png'))[..., 0]; h, w = L0.shape
        land = ndi.binary_erosion(W.window(wat, mids[(t, v)], PPC[v], (w, h), order=0) == 0, iterations=3)
        if land.mean() < 0.2: continue
        f0 = fine(L0, land); zz = W.window(z, mids[(t, v)], PPC[v], (w, h))
        bf = W.blocks(f0, 32, land, lambda a: np.sqrt(np.mean(a ** 2))); br = W.blocks(zz, 32, land, np.std)
        k = np.isfinite(bf); even = np.percentile(bf[k], 10) / np.median(bf[k])
        row1, row2 = [], []
        for a in arms[1:]:
            p = f'{pics}/{t}_{v}_{a}.png'
            if not os.path.exists(p): row1.append('    -   '); row2.append('    -   '); continue
            L1 = W.lab(W.load(p))[..., 0]
            row1.append(f'{np.sqrt(np.mean(fine(L1, land)[land] ** 2)):8.2f}'); row2.append(f'{np.mean(np.abs(L1 - L0)[land]):8.2f}')
        print(f'{t + " " + v:12s} {np.sqrt(np.mean(f0[land] ** 2)):9.2f} {even:5.2f} {W.corr(bf, br):5.2f} | ' + ' '.join(row1) + '   fine with the layer off')
        print(f'{"":35s}| ' + ' '.join(row2) + '   moved')
