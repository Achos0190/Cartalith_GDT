"""An opened project drawn with the switches off and on: how much of each picture differs. readers_read.py <pics> <project> <arm> ...   A project made before the switches must be the same to the pixel under `hf`; `l` also moves lava."""
import sys, glob, os
import numpy as np
from PIL import Image
P, name = sys.argv[1] + '/', sys.argv[2]
im = lambda f: np.asarray(Image.open(f).convert('RGBA')).astype(int)
F = sorted(glob.glob(f'{P}old_{name}_off_*.png')); assert len(F) == 20, len(F)
for arm in sys.argv[3:]:
    out = []
    for f in F:
        a, b = im(f), im(f.replace('_off_', f'_{arm}_')); assert a.shape == b.shape and a.std() > 1, f
        out.append((100 * (a != b).any(2).mean(), os.path.basename(f).split('_off_')[1][:-4]))
    print(name, arm, f'{sum(o[0] == 0 for o in out)} of {len(out)} pictures the same to the pixel', ', '.join(f'{n} {d:.2f} %' for d, n in out if d))
