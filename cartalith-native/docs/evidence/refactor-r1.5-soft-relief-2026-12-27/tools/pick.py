"""Chooses the study's places from the raw heights and writes the drawing config: per world a mountain (the block of 48 cells whose mean slope is at the
98th percentile: steep, not the single worst), a plain (the flattest land block) and a coast (a block 35-65 % land with the steepest middle slope).
pick.py <dump dir> <cfg in> <cfg out> <zooms>   All blocks lie off the map's edge."""
import json, sys
import numpy as np
D, ci, co = sys.argv[1:4]; Z = [int(z) for z in sys.argv[4].split(',')]
c = json.load(open(ci)); c['views'] = {}
for w in c['worlds']:
    j = json.load(open(f"{D}/{w['tag']}.json")); gw, gh = j['gw'], j['gh']
    h = np.fromfile(f"{D}/{w['tag']}_height.f32", 'f4').reshape(gh, gw).astype(float); wt = np.fromfile(f"{D}/{w['tag']}_water.f32", 'f4').reshape(gh, gw)
    a = np.array(j['pts'], float); mpu = (a[:, 1].max() - a[:, 1].min()) / (a[a[:, 1].argmax(), 0] - a[a[:, 1].argmin(), 0]); cell = w['km'] * 1000 / gw
    gy, gx = np.gradient(h); s = np.hypot(gx, gy) * mpu / cell; land = wt == 0
    B = 48; best = []
    for y in range(B, gh - 2 * B, B // 2):
        for x in range(B, gw - 2 * B, B // 2):
            l = land[y:y+B, x:x+B]; f = l.mean()
            best.append((f, s[y:y+B, x:x+B][l].mean() if f > .2 else 0, x + B / 2, y + B / 2))
    b = np.array(best); L = b[b[:, 0] > .97]; L = L if len(L) > 20 else b[np.argsort(-b[:, 0])][:40]
    m = L[np.argsort(L[:, 1])]; M, P = m[int(.98 * (len(m) - 1))], m[int(.05 * (len(m) - 1))]
    C = b[(b[:, 0] > .35) & (b[:, 0] < .65)]; C = C[np.argsort(C[:, 1])][int(.7 * (len(C) - 1))]
    sl = np.degrees(np.arctan(s[land]))
    print(f"{w['tag']} {gw}x{gh} cell {cell:.0f} m, {mpu:.0f} m per unit; drawn exaggeration macro {3.4*2*cell/mpu:.2f}x; land slope p50 {np.median(sl):.1f} p90 {np.percentile(sl,90):.1f} p99 {np.percentile(sl,99):.1f} deg; mountain mean slope {M[1]:.2f} plain {P[1]:.3f}")
    v = [['whole', gw / 2, gh / 2, 1], ['raster', 0, 0, 1]]
    for z in Z: v.append([f'mount{z}', M[2], M[3], z])
    for z in Z[1:2]: v += [[f'plain{z}', P[2], P[3], z], [f'coast{z}', C[2], C[3], z]]
    c['views'][w['tag']] = v
c['dump'] = ''; json.dump(c, open(co, 'w'), indent=1)
