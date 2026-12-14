"""CB-2's bars on the `mrb_belts` harness's field dumps (MRB_FIELDS; stems `<world>_s<seed>_<arm>`), one ruler for every
arm (MOUNTAIN_BELT_REALISM_STUDY.md section 11.5):

Stations: the world's collision cells (`.btype.u8` = 1, the margins as the engine typed them; the traced polylines
miss a margin the tracer cut into short pieces, as on 3 200 km 12345 and 31337), thinned to one per 20 km square (the
cell nearest the square's mean), each with its normal from the principal axes of the collision cells within 30 km.

- **CB-S1** section width: from each station along its normal, both ways, the run of belt zones (`.zone.u8`: fold
  belt, basement arches, core, internal, retro and plateau), counted without the plateau (toe to back foot, plateau
  apart). Median per world, over every station (`cbs1_width_km`) and over the stations where a belt stands, a run of
  one cell or more (`cbs1_drawn_km`; a margin that plunged out at a coast or an end has no section to measure). The
  basement-arch zone also holds the arches beyond a craton's flank, which the ruler counts with it (they share one
  zone code).
- **CB-S2** crest against summits: at the same stations, the crest is the highest point of the 5 km-smoothed height
  within 50 km on the station's normal; the summits are the 99.9th percentile of the unsmoothed heights sampled there.
  Mean crest over the summits, per world (`cb2_real.py`'s ruler, at R = 50 km).
- **Envelope** (CB-2's arm only, `.env.f32`): the same CB-S2 ratio read on `E` alone, the crest's share of `E`'s own
  99.9th percentile, and land above 2 km where `E` is drawn.
- **B10, B11** on planet worlds (`world*` stems): land above 2 and 4 km within 60 degrees of the equator; connected
  bodies above 2 km (the study's `planet.bodies`: area, length = area / mean width), the largest and the count of
  0.25 M km^2 or more.

Usage: python -I cb2_measure.py <fields_dir> <out_json> [glob]"""
import sys, os, json, glob
import numpy as np
from scipy import ndimage as ndi
HERE = os.path.dirname(os.path.abspath(__file__))
os.environ["MBS_FIELDS"] = sys.argv[1]
sys.path.insert(0, os.path.join(HERE, "..", "..", "mountain-belt-study-2026-12-13", "tools"))
import dem, measure, planet

BELT = {2, 3, 4, 5, 6, 9}  # FOLD_BELT, BASEMENT_ARCHES, CORE, PLATEAU, RETRO, INTERNAL (`belt::zone`)
PLATEAU = 5


def stations(btype, res, wrap, step_km=20.0, axis_km=30.0):
    """(point, unit normal) per 20 km square of collision cells, in cells."""
    ys, xs = np.nonzero(btype == 1)
    if len(xs) == 0:
        return []
    q = max(1, int(round(step_km / res)))
    key = (ys // q) * (btype.shape[1] // q + 1) + xs // q
    pts = np.stack([xs, ys], 1).astype(float)
    out = []
    r = axis_km / res
    for k in np.unique(key):
        sel = pts[key == k]
        c = sel.mean(0)
        p = sel[np.argmin(np.hypot(*(sel - c).T))]
        near = pts[np.hypot(*(pts - p).T) <= r]
        if len(near) < 3:
            continue
        cov = np.cov((near - near.mean(0)).T)
        w, v = np.linalg.eigh(cov)
        out.append((p, v[:, 0] / np.hypot(*v[:, 0])))
    return out


def section_widths(zone, res, st, reach_km=600.0):
    n = int(round(reach_km / res))
    out = []
    for p, nrm in st:
        w = 0
        for d in (-1, 1):
            for k in range(0 if d == 1 else 1, n):
                x, y = int(round(p[0] + d * nrm[0] * k)), int(round(p[1] + d * nrm[1] * k))
                if not (0 <= x < zone.shape[1] and 0 <= y < zone.shape[0]):
                    break
                z = int(zone[y, x])
                if z not in BELT:
                    break
                w += z != PLATEAU
        out.append(w * res)
    return out


def crest_and_summits(h, hs, res, st, r_km=50.0):
    n = int(round(r_km / res)); t = np.arange(-n, n + 1)
    crest, raw = [], []
    for p, nrm in st:
        px, py = p[0] + nrm[0] * t, p[1] + nrm[1] * t
        ok = (px >= 0) & (py >= 0) & (px <= h.shape[1] - 1) & (py <= h.shape[0] - 1)
        if ok.mean() < 0.6:
            continue
        crest.append(float(np.max(ndi.map_coordinates(hs, [py[ok], px[ok]], order=1))))
        raw.extend(ndi.map_coordinates(h, [py[ok], px[ok]], order=1).tolist())
    return crest, raw


def med(v):
    return float(np.median(v)) if len(v) else float("nan")


out = {}
for js in sorted(glob.glob(os.path.join(sys.argv[1], (sys.argv[3] if len(sys.argv) > 3 else "*") + ".json"))):
    stem = os.path.basename(js)[:-5]
    h, meta = dem.port(stem)
    h = np.nan_to_num(h.astype(np.float64), nan=0.0)
    gw, gh = meta["gw"], meta["gh"]
    res = meta["km"] / gw
    hs = measure.g(h, 5.0, res)
    zp = os.path.join(sys.argv[1], stem + ".zone.u8")
    zone = np.fromfile(zp, np.uint8).reshape(gh, gw) if os.path.exists(zp) else None
    ep = os.path.join(sys.argv[1], stem + ".env.f32")
    env = np.fromfile(ep, "<f4").reshape(gh, gw).astype(np.float64) if os.path.exists(ep) else None
    bp = os.path.join(sys.argv[1], stem + ".btype.u8")
    st = stations(np.fromfile(bp, np.uint8).reshape(gh, gw), res, meta["wrap"]) if os.path.exists(bp) else []
    r = {}
    widths = section_widths(zone, res, st) if zone is not None else []
    crest, raw = crest_and_summits(h, hs, res, st)
    ecrest, eraw = crest_and_summits(env, measure.g(env, 5.0, res), res, st) if env is not None else ([], [])
    r["cbs1_width_km"] = med(widths); r["cbs1_stations"] = len(widths)
    # The same, over the stations where a belt stands (a zone run of one cell or more): a margin that has plunged out
    # at a coast or an end draws no section there, and counting its zeros reads the plunge, not the section.
    r["cbs1_drawn_km"] = med([w for w in widths if w > 0]); r["cbs1_drawn_stations"] = sum(w > 0 for w in widths)
    r["cbs2"] = float(np.mean(crest) / np.percentile(raw, 99.9)) if crest else float("nan")
    r["crest_mean_m"] = float(np.mean(crest)) if crest else float("nan")
    r["summits_p999_m"] = float(np.percentile(raw, 99.9)) if raw else float("nan")
    land = h > 0
    r["land_share"] = float(land.mean())
    r["land_median_m"] = float(np.median(h[land]))
    r["land_above_2km"] = float((h > 2000).sum() / land.sum())
    if env is not None:
        r["env_cbs2"] = float(np.mean(ecrest) / np.percentile(eraw, 99.9)) if ecrest else float("nan")
        r["env_crest_mean_m"] = float(np.mean(ecrest)) if ecrest else float("nan")
        drawn = land & (env > 0)
        r["env_land_share"] = float(drawn.sum() / land.sum())
        r["env_land_median_m"] = float(np.median(h[drawn])) if drawn.any() else float("nan")
        r["no_env_land_median_m"] = float(np.median(h[land & (env <= 0)]))
        r["under_env_m"] = float(np.median((h - env)[drawn & (env > 1000)])) if (drawn & (env > 1000)).any() else float("nan")
    if stem.startswith("world"):
        latp = 90 - (np.arange(gh) + 0.5) * 180 / gh
        hb = np.where((np.abs(latp) < 60)[:, None], h, -1.0)
        hy = planet.hyps(hb, np.ones_like(h))
        b = planet.bodies(hb, 2000, res, lambda _r: res, wrap=True, top=12)
        big = [x for x in b["top"] if x["area_km2"] >= 250000]
        r["b10_above_2km"] = hy[">2km"]; r["b10_above_4km"] = hy[">4km"]
        r["b11_largest_Mkm2"] = b["top"][0]["area_km2"] / 1e6 if b["top"] else 0.0
        r["b11_largest_length_km"] = b["top"][0]["length_km"] if b["top"] else 0.0
        r["b11_bodies_025"] = len(big)
    out[stem] = r
    print(stem + ": " + ", ".join(f"{k} {v:.4g}" if isinstance(v, float) else f"{k} {v}" for k, v in r.items()), flush=True)
json.dump(out, open(sys.argv[2], "w"), indent=1)
