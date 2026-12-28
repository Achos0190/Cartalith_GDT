"""How rough the land itself is, per world and arm of switches (`cfgS.json`). Reads the raw heights only. Slopes in degrees; steps = share of land pairs of
neighbouring cells more than 500 m apart; ridge1 = share of land cells standing over BOTH neighbours, along the row or the column, by more than 200 m (ridges one cell wide)."""
import json, sys
import numpy as np
D = sys.argv[1]; c = json.load(open(sys.argv[2]))
for w in c['worlds']:
    j = json.load(open(f"{D}/{w['tag']}.json")); gw, gh = j['gw'], j['gh']; a = np.array(j['pts'], float)
    mpu = (a[:, 1].max() - a[:, 1].min()) / (a[a[:, 1].argmax(), 0] - a[a[:, 1].argmin(), 0]); cell = w['km'] * 1000 / gw
    h = np.fromfile(f"{D}/{w['tag']}_height.f32", 'f4').reshape(gh, gw).astype(float) * mpu; l = np.fromfile(f"{D}/{w['tag']}_water.f32", 'f4').reshape(gh, gw) == 0
    gy, gx = np.gradient(h); s = np.degrees(np.arctan(np.hypot(gx, gy) / cell))[l]
    dx = np.abs(np.diff(h, axis=1))[l[:, 1:] & l[:, :-1]]; dy = np.abs(np.diff(h, axis=0))[l[1:] & l[:-1]]; st = 100 * (np.r_[dx, dy] > 500).mean()
    r = np.zeros_like(l); r[:, 1:-1] |= np.minimum(h[:, 1:-1] - h[:, 2:], h[:, 1:-1] - h[:, :-2]) > 200; r[1:-1] |= np.minimum(h[1:-1] - h[2:], h[1:-1] - h[:-2]) > 200
    print(f"{w['tag']:14} slope p50 {np.median(s):5.2f} p90 {np.percentile(s, 90):5.2f} p99 {np.percentile(s, 99):5.2f}  steps {st:5.2f} %  ridge1 {100 * r[l].mean():5.2f} %  land {100*l.mean():.1f} %")
