"""Planet-scale and planform measurements (MOUNTAIN_BELT_REALISM_STUDY.md section 4.3-4.4).
- hypsometry: share of land above 1, 2, 3, 4 km (real: cos-latitude weighted equirectangular; port: its own grid);
- high-terrain bodies: connected land above 1 000 m and 2 000 m (component >= 5 cells); per body the mean width
  (4 x the mean Euclidean distance to the body's edge, exact for a strip) and length (area / width) in km;
- the port's collision margins: length (km), turning per 100 km of strike, and corners (>= 45 deg of turn within
  60 km of strike) per 1 000 km."""
import sys, os, json, glob, math, numpy as np
from scipy import ndimage as ndi
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import dem

def hyps(h, w):
    land = h > 0
    tot = (w * land).sum()
    return {f">{k}km": float((w * (h > 1000 * k)).sum() / tot) for k in (1, 2, 3, 4)}

def bodies(h, thr, res_y, res_x_of_row, wrap=False, top=6):
    m = h > thr
    lab, n = ndi.label(m, structure=np.ones((3, 3)))
    if wrap:  # join components across the seam
        for y in range(h.shape[0]):
            a, b = lab[y, 0], lab[y, -1]
            if a and b and a != b:
                lab[lab == b] = a
    out = []
    for i in np.unique(lab[lab > 0]):
        sl = ndi.find_objects((lab == i).astype(int))[0]
        sub = lab[sl] == i
        if sub.sum() < 5:
            continue
        rows = np.arange(sl[0].start, sl[0].stop)
        rx = float(np.mean([res_x_of_row(r) for r in rows]))
        dt = ndi.distance_transform_edt(np.pad(sub, 1), sampling=(res_y, rx))[1:-1, 1:-1]
        area = float(sum(sub[j].sum() * res_x_of_row(r) * res_y for j, r in enumerate(rows)))
        width = 4 * float(dt[sub].mean())
        cy = float(np.mean(np.nonzero(sub)[0]) + sl[0].start); cx = float(np.mean(np.nonzero(sub)[1]) + sl[1].start)
        out.append(dict(area_km2=area, width_km=width, length_km=area / max(width, 1e-9), cy=cy, cx=cx))
    out.sort(key=lambda d: -d["area_km2"])
    tot = sum(d["area_km2"] for d in out)
    aw = sum(d["width_km"] * d["area_km2"] for d in out) / max(tot, 1e-9)
    return dict(n=len(out), area_weighted_width_km=aw, top=out[:top])

def margins(meta, res):
    rows = []
    for pl in meta["collision"]:
        p = np.asarray(pl, float)
        if len(p) < 8:
            continue
        seg = np.hypot(*np.diff(p, axis=0).T)
        L = float(seg.sum()) * res
        k = max(2, int(round(15.0 / res)))  # smooth over ~30 km of strike
        ps = np.stack([np.convolve(p[:, i], np.ones(2 * k + 1) / (2 * k + 1), mode="valid") for i in (0, 1)], 1)
        if len(ps) < 4:
            rows.append(dict(length_km=L, turn_per_100km=float("nan"), corners_per_1000km=float("nan"))); continue
        d = np.diff(ps, axis=0); ang = np.unwrap(np.arctan2(d[:, 1], d[:, 0]))
        sl = np.concatenate([[0], np.cumsum(np.hypot(*d.T))]) * res
        tot_turn = float(np.abs(np.diff(ang)).sum())
        span = 60.0; corners = 0; j = 0
        i = 0
        while i < len(ang):
            j = np.searchsorted(sl, sl[i] + span)
            if j < len(ang) and abs(math.degrees(ang[j] - ang[i])) >= 45:
                corners += 1; i = j
            else:
                i += 1
        rows.append(dict(length_km=L, turn_per_100km=math.degrees(tot_turn) / max(sl[-1], 1e-9) * 100,
                         corners_per_1000km=1000.0 * corners / max(sl[-1], 1e-9)))
    return rows

if __name__ == "__main__":
    out = sys.argv[1]; res_all = {}
    p = np.load(os.path.join(out, "real_planet.npy")).astype(np.float64)
    ny, nx = p.shape; lat = 90 - (np.arange(ny) + 0.5) * 180 / ny
    w = np.repeat(np.cos(np.radians(lat))[:, None], nx, 1)
    ry = 40075.0 / 2 / ny * 1.0  # km per row (meridian ~20 004 km / 1024)
    ry = 20004.0 / ny
    rx = lambda r: 40075.0 / nx * math.cos(math.radians(lat[r]))
    band = np.abs(lat) < 60
    pb = np.where(band[:, None], p, -1.0)
    res_all["real_planet"] = dict(hyps=hyps(p, w), hyps60=hyps(pb, w), b1000=bodies(pb, 1000, ry, rx, wrap=True), b2000=bodies(pb, 2000, ry, rx, wrap=True))
    print("real_planet", json.dumps(res_all["real_planet"])[:1500], flush=True)
    for js in sorted(glob.glob(os.path.join(dem.FIELDS, "*.json"))):
        stem = os.path.basename(js)[:-5]
        if "+" in stem:
            continue
        h, meta = dem.port(stem); h = h.astype(np.float64)
        res = meta["km"] / meta["gw"]
        r = dict(margins=margins(meta, res))
        if stem.startswith("world"):
            latp = 90 - (np.arange(h.shape[0]) + 0.5) * 180 / h.shape[0]
            hb = np.where((np.abs(latp) < 60)[:, None], h, -1.0)
            r.update(hyps=hyps(h, np.ones_like(h)), hyps60=hyps(hb, np.ones_like(h)), b1000=bodies(hb, 1000, res, lambda _r: res, wrap=True),
                     b2000=bodies(hb, 2000, res, lambda _r: res, wrap=True))
        else:
            hs = ndi.gaussian_filter(h, 5.0 / res)
            r.update(b1000=bodies(hs, 1000, res, lambda _r: res), b2000=bodies(hs, 2000, res, lambda _r: res))
        res_all[stem] = r
        print(stem, json.dumps(r)[:1500], flush=True)
    for name in ("zagros", "valley_ridge", "himalaya", "alps_jura", "andes_bolivia", "rockies_canada"):
        h = ndi.gaussian_filter(np.load(os.path.join(out, f"real_{name}.npy")).astype(np.float64), 5.0 / (800 / 2048)); res = 800 / 2048
        res_all["real_" + name] = dict(b1000=bodies(h, 1000, res, lambda _r: res), b2000=bodies(h, 2000, res, lambda _r: res))
        print(name, json.dumps(res_all["real_" + name])[:600], flush=True)
    json.dump(res_all, open(os.path.join(out, "planet_metrics.json"), "w"), indent=1)
