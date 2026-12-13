"""The belt lithology study (MOUNTAIN_BELT_REALISM_STUDY.md section 10): how varied the port's rock column is per
plate and along a collision margin, and whether rock reaches the belt's shape.

Reads the dumps `belt_lith_dump.rs` writes (`MBS_FIELDS` names their folder, as for the mountain-belt study's own
`dem.py`) and that study's `measure.py` for the belt metrics, unchanged.

Usage: python -I belt_lith.py <out_dir>
Writes <out_dir>/lith_metrics.json and prints one line per world. Every distance is in km.

What it measures, per world (`app` arm unless named):
- land rock shares (the column's top unit, `top.u8`, and the rock exposed at the finished surface, `rock.u8`);
- per plate (plates holding at least 2 % of the world's continental land): the share of its continental land in
  each rock type, how many types hold at least 1 %, and the share of the plate's land more than 3 x blur_r cells
  (the geology stage's W_OROGEN width) from any plate boundary that is granite -- "the interior";
- between plates: the range of the interior granite share and the mean Jensen-Shannon distance between plates'
  rock mixes;
- along every collision margin of 24 points or more: stations every 5 km of margin, the column's top unit read at
  0.5 and 2.0 x blur_r on both sides of the margin (inside the gneiss core and the schist flank), the number of
  distinct units met, and the changes per 100 km of margin in the unit at each offset; and the resistance field's
  coefficient of variation along strike at 0.5 x blur_r;
- the arms against each other (`app`, `geo0` no rock column, `proc` rock-aware processes on): the mountain-belt
  study's belt metrics on each, and the RMS height difference inside 30 km of a collision margin.
"""
import json, math, os, sys
import numpy as np
from scipy import ndimage as ndi

HERE = os.path.dirname(os.path.abspath(__file__))
MBS_TOOLS = os.path.join(HERE, "..", "..", "mountain-belt-study-2026-12-13", "tools")
sys.path.insert(0, MBS_TOOLS)
import dem, measure  # noqa: E402  (the mountain-belt study's own reader and measurement)

ROCKS = ["granite", "gneiss", "schist", "plateau_basalt", "oceanic_basalt", "andesite", "tuff", "limestone",
         "sandstone", "shale", "unconsolidated"]
W_OROGEN = 3.0  # cartalith_terrain::geology::W_OROGEN, in blur_r: the "active margin" width the cover must clear


def load(stem, kind, dtype):
    meta = json.load(open(os.path.join(dem.FIELDS, stem + ".json")))
    return np.fromfile(os.path.join(dem.FIELDS, f"{stem}.{kind}"), dtype).reshape(meta["gh"], meta["gw"])


def shares(v, mask):
    c = np.bincount(v[mask].ravel(), minlength=256)[:len(ROCKS)].astype(float)
    return c / max(c.sum(), 1.0)


def jsd(p, q):
    m = 0.5 * (p + q)
    def kl(a, b):
        nz = a > 0
        return float(np.sum(a[nz] * np.log2(a[nz] / b[nz])))
    return math.sqrt(max(0.5 * kl(p, m) + 0.5 * kl(q, m), 0.0))


def boundary_distance(plate, wrap):
    """Cells to the nearest plate boundary (a cell whose 4-neighbour is on another plate)."""
    b = np.zeros(plate.shape, bool)
    b[:, 1:] |= plate[:, 1:] != plate[:, :-1]
    b[:, :-1] |= plate[:, 1:] != plate[:, :-1]
    b[1:, :] |= plate[1:, :] != plate[:-1, :]
    b[:-1, :] |= plate[1:, :] != plate[:-1, :]
    if wrap:
        e = plate[:, 0] != plate[:, -1]
        b[:, 0] |= e
        b[:, -1] |= e
        w = plate.shape[1]
        d = ndi.distance_transform_edt(~np.hstack([b, b, b]))[:, w:2 * w]
        return d
    return ndi.distance_transform_edt(~b)


def margin_stations(pl, step_cells):
    """Points every `step_cells` along a polyline with their unit normal (cells)."""
    p = np.asarray(pl, float)
    seg = np.hypot(*np.diff(p, axis=0).T)
    s = np.concatenate([[0], np.cumsum(seg)])
    out = []
    for t in np.arange(0, s[-1], step_cells):
        k = min(np.searchsorted(s, t, side="right") - 1, len(p) - 2)
        f = (t - s[k]) / max(seg[k], 1e-9)
        x, y = p[k] + f * (p[k + 1] - p[k])
        k0, k1 = max(k - 3, 0), min(k + 4, len(p) - 1)
        tx, ty = p[k1] - p[k0]
        tl = math.hypot(tx, ty) or 1.0
        out.append((x, y, -ty / tl, tx / tl))
    return out, s[-1]


def along_margins(stem, meta, top, resist, land):
    res = meta["km"] / meta["gw"]
    br = meta["blur_r"]
    gh, gw = top.shape
    rows = []
    for pl in meta["collision"]:
        if len(pl) < 24:
            continue
        st, length = margin_stations(pl, 5.0 / res)
        if len(st) < 4:
            continue
        seqs = {}
        units = set()
        for off in (-2.0, -0.5, 0.5, 2.0):
            seq = []
            for x, y, nx, ny in st:
                xi = int(round(x + nx * off * br)) % gw if meta["wrap"] else int(round(x + nx * off * br))
                yi = int(round(y + ny * off * br))
                if 0 <= xi < gw and 0 <= yi < gh and land[yi, xi]:
                    seq.append(int(top[yi, xi]))
                else:
                    seq.append(-1)
            seqs[off] = seq
            units |= {v for v in seq if v >= 0}
        changes = {}
        for off, seq in seqs.items():
            v = [a for a in seq if a >= 0]
            changes[str(off)] = 100.0 * sum(1 for a, b in zip(v, v[1:]) if a != b) / max(len(v) * 5.0, 1e-9)
        rv = []
        for x, y, nx, ny in st:
            for sgn in (-1, 1):
                xi = int(round(x + sgn * nx * 0.5 * br)); yi = int(round(y + sgn * ny * 0.5 * br))
                if meta["wrap"]:
                    xi %= gw
                if 0 <= xi < gw and 0 <= yi < gh and land[yi, xi]:
                    rv.append(float(resist[yi, xi]))
        rows.append(dict(length_km=float(length * res), stations=len(st),
                         units=sorted(ROCKS[u] for u in units), n_units=len(units),
                         changes_per_100km=changes,
                         core_units={str(off): sorted({ROCKS[a] for a in seqs[off] if a >= 0}) for off in (-0.5, 0.5)},
                         resist_cv=float(np.std(rv) / max(np.mean(rv), 1e-9)) if rv else float("nan")))
    return rows


def world(stem):
    h, meta = dem.port(stem)
    res = meta["km"] / meta["gw"]
    top = load(stem, "top.u8", np.uint8)
    rock = load(stem, "rock.u8", np.uint8)
    plate = load(stem, "plate.u16", "<u2")
    crust = load(stem, "crust.f32", "<f4")
    resist = load(stem, "resist.f32", "<f4")
    land = h > 0
    cont_land = land & (crust >= 0)
    dist = boundary_distance(plate, meta["wrap"])
    interior = dist > W_OROGEN * meta["blur_r"]
    out = dict(stem=stem, km=meta["km"], blur_r=meta["blur_r"], blur_r_km=meta["blur_r"] * res,
               land_top=dict(zip(ROCKS, shares(top, land).round(4).tolist())),
               land_exposed=dict(zip(ROCKS, shares(rock, land).round(4).tolist())))
    plates = []
    mixes = []
    for pid in np.unique(plate[cont_land]):
        m = cont_land & (plate == pid)
        if m.sum() < 0.02 * cont_land.sum():
            continue
        mix = shares(top, m)
        mi = m & interior
        plates.append(dict(plate=int(pid), land_share=float(m.sum() / cont_land.sum()),
                           types_ge_1pc=int((mix >= 0.01).sum()), dominant=ROCKS[int(mix.argmax())],
                           dominant_share=float(mix.max()), granite=float(mix[0]),
                           interior_share=float(mi.sum() / m.sum()),
                           interior_granite=float(shares(top, mi)[0]) if mi.any() else float("nan"),
                           mix=dict(zip(ROCKS, mix.round(4).tolist()))))
        mixes.append(mix)
    out["plates"] = plates
    ig = [p["interior_granite"] for p in plates if not math.isnan(p["interior_granite"])]
    out["interior_granite_range"] = [min(ig), max(ig)] if ig else None
    out["interior_land_share"] = float((cont_land & interior).sum() / max(cont_land.sum(), 1))
    out["interior_granite_all"] = float(shares(top, cont_land & interior)[0])
    d = [jsd(a, b) for i, a in enumerate(mixes) for b in mixes[i + 1:]]
    out["plate_mix_jsd_mean"] = float(np.mean(d)) if d else float("nan")
    out["plate_mix_jsd_range"] = [float(min(d)), float(max(d))] if d else None
    out["margins"] = along_margins(stem, meta, top, resist, land)
    # The rock across a collision belt: the column's top unit on land in bands of distance (in blur_r) from the
    # collision margins' points, so the sedimentary share where a fold belt would stand can be read.
    if meta["collision"]:
        cm = np.zeros(h.shape, bool)
        for pl in meta["collision"]:
            for x, y in pl:
                cm[y, x] = True
        dc = ndi.distance_transform_edt(~cm) / meta["blur_r"]
        bands = {}
        for lo, hi in ((0, 1), (1, 3), (3, 6)):
            m = land & (dc >= lo) & (dc < hi)
            mix = shares(top, m)
            bands[f"{lo}-{hi}"] = dict(cells=int(m.sum()), km=[lo * meta["blur_r"] * res, hi * meta["blur_r"] * res],
                                       sedimentary=float(mix[7] + mix[8] + mix[9]),
                                       mix={k: v for k, v in zip(ROCKS, mix.round(4).tolist()) if v > 0})
        out["across_collision"] = bands
    return out, h, meta


def belt_metrics(stem):
    h, meta = dem.port(stem)
    res = meta["km"] / meta["gw"]
    axes = [pl for pl in meta["collision"] if len(pl) >= 24]
    if not axes:
        return None
    m, _ = measure.measure(h, res, axes, stem)
    keep = ["coherence_med", "crests_per_50km_mean", "ridge_len_p90_km", "ridge_ends_per_100km", "spacing_med_km",
            "belt_width_med_km", "belt_slope_med_m_per_km", "belt_relief_med_m"]
    return {k: m[k] for k in keep}


def belt_zone(meta, shape, km=30.0):
    res = meta["km"] / meta["gw"]
    mask = np.zeros(shape, bool)
    for pl in meta["collision"]:
        for x, y in pl:
            mask[y, x] = True
    return ndi.distance_transform_edt(~mask) * res <= km


def main():
    out_dir = sys.argv[1]
    os.makedirs(out_dir, exist_ok=True)
    result = dict(worlds=[], arms=[])
    seeds = [12345, 31337, 4242, 810621, 71077345]
    for tag in ("region800", "world40k"):
        for s in seeds:
            stem = f"{tag}_s{s}_app"
            if not os.path.exists(os.path.join(dem.FIELDS, stem + ".json")):
                continue
            w, h, meta = world(stem)
            result["worlds"].append(w)
            mg = w["margins"]
            print(json.dumps(dict(stem=stem, interior_granite_all=round(w["interior_granite_all"], 3),
                                  interior_granite_range=w["interior_granite_range"],
                                  plate_mix_jsd_mean=round(w["plate_mix_jsd_mean"], 3),
                                  margins=len(mg),
                                  margin_units=sorted({u for m in mg for u in m["units"]}),
                                  core_changes_per_100km=[round(m["changes_per_100km"]["0.5"], 2) for m in mg],
                                  resist_cv=[round(m["resist_cv"], 3) for m in mg],
                                  sedimentary_by_band={k: round(v["sedimentary"], 3) for k, v in w.get("across_collision", {}).items()})),
                  flush=True)
    for s in seeds:
        base = f"region800_s{s}_app"
        if not os.path.exists(os.path.join(dem.FIELDS, base + ".json")):
            continue
        h0, meta = dem.port(base)
        zone = belt_zone(meta, h0.shape) & (h0 > 0)
        for arm in ("app", "geo0", "proc"):
            stem = f"region800_s{s}_{arm}"
            if not os.path.exists(os.path.join(dem.FIELDS, stem + ".json")):
                continue
            h, _ = dem.port(stem)
            row = dict(stem=stem, belt=belt_metrics(stem),
                       belt_zone_cells=int(zone.sum()),
                       rms_vs_app_in_belt_m=float(np.sqrt(np.mean((h[zone] - h0[zone]) ** 2))) if zone.any() else None,
                       rms_vs_app_land_m=float(np.sqrt(np.mean((h[h0 > 0] - h0[h0 > 0]) ** 2))))
            result["arms"].append(row)
            print(json.dumps(row), flush=True)
    json.dump(result, open(os.path.join(out_dir, "lith_metrics.json"), "w"), indent=1)


if __name__ == "__main__":
    main()
