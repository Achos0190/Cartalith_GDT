"""River cells cut as a slot into level ground: a carved cell more than 100 m under the median of its 9 x 9 surroundings, where half of
those surroundings lie within 5 m of that median.   slots.py <dump dir> <world>..."""
import json, sys
import numpy as np
from scipy import ndimage as nd
tot = {'before': [0, 0], 'after': [0, 0]}
for t in sys.argv[2:]:
    o = []
    for a in ('before', 'after'):
        j = json.load(open(f'{sys.argv[1]}/{t}_{a}.json')); s = (j['gh'], j['gw'])
        h = (np.fromfile(f'{sys.argv[1]}/{t}_{a}.height.f32', '<f4').reshape(s).astype(float) - j['sea']) * j['mpu']; m = np.fromfile(f'{sys.argv[1]}/{t}_{a}.marks.u8', 'u1').reshape(s)
        q1, md, q3 = (nd.percentile_filter(h, p, 9) for p in (25, 50, 75)); r = (m & 16) > 0
        level = (q3 - q1 < 10) & (md > 0) & ((m & 32) == 0); d = md - h; x = r & level & (d > 100); y = r & level & (d > 300)
        tot[a][0] += x.sum(); tot[a][1] += y.sum(); o.append(f'{a} {x.sum()} over 100 m, {y.sum()} over 300 m, deepest {d[r & level].max() if (r & level).any() else 0:.0f} m')
    print(t, '|', ' | '.join(o), flush=True)
print('all', tot)
