"""Our own light beside textbook hillshades, on the same heights: hs.py <dump dir>. All on the raw 1 cell grid at TRUE scale, land only.
std / p2 = spread and dark tail of the shade over that of flat ground (1 = flat). The textbook: one sun 315/45, vertical exaggeration 1 (GDAL's default); four lights 225/270/315/360 at 30 degrees with sin^2
aspect weights (Mark 1992, USGS OFR 92-422). Ours: the tile's macro and middle normals (exag 3.4 on a 2-cell difference, the middle one 4 pixels undivided = 4 times) as the
exaggeration k they amount to at the world's scale."""
import json, glob, os, sys
import numpy as np
D = sys.argv[1]
def shade(gx, gy, az, alt, z):
    n = 1 / np.sqrt(1 + (gx*z)**2 + (gy*z)**2); a, e = np.radians(az), np.radians(alt); return np.maximum(0, (-gx*z*np.cos(e)*np.sin(a) + gy*z*np.cos(e)*np.cos(a) + np.sin(e)) * n)
def st(s, f): s = s / f; return f'{s.std():.2f}/{np.percentile(s, 2):.2f}'
for f in sorted(glob.glob(D + '/*.json')):
    t = os.path.basename(f)[:-5]; j = json.load(open(f)); gw, gh = j['gw'], j['gh']; a = np.array(j['pts'], float); i, k = a[:, 1].argmax(), a[:, 1].argmin(); mpu = (a[i, 1]-a[k, 1])/(a[i, 0]-a[k, 0])
    km = {'7103': 800, '7106': 800, '9601': 350, '9701': 250, 'ord': 800, 'planet': 40075}[t]; cell = km*1000/gw
    h = np.fromfile(f'{D}/{t}_height.f32', 'f4').reshape(gh, gw)*mpu; l = np.fromfile(f'{D}/{t}_water.f32', 'f4').reshape(gh, gw) == 0
    gy, gx = np.gradient(h, cell); gx, gy = gx[l], gy[l]
    one = shade(gx, gy, 315, 45, 1); asp = np.arctan2(gx, -gy); w = [np.sin(asp - np.radians(z))**2 for z in (225, 270, 315, 360)]
    m = sum(q*shade(gx, gy, z, 30, 1) for q, z in zip(w, (225, 270, 315, 360)))/sum(w)
    kM = 6.8/(mpu/cell); print(f"{t:7} one sun z1 {st(one, np.sin(np.pi/4))}  four lights z1 {st(m, .5)}   ours: macro is exaggeration {kM:.2f}, middle {4*kM:.2f}; one sun alt 40 at the middle's {st(shade(gx, gy, 315, 40, 4*kM), np.sin(np.radians(40)))}, divided {st(shade(gx, gy, 315, 40, kM), np.sin(np.radians(40)))}")
