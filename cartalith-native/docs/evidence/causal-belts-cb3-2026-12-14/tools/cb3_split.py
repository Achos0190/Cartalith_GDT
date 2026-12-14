"""B13a-c and section 11.6's split for CB-3, on the `mrb_belts` harness's dumped fields (MRB_FIELDS). Per world stem
(`<world>_s<seed>`), with the arms `w1` (the belt-free world: BR-2's zones off), `f1` (the switch-off arm, the app
today) and `c0` (the switch on), land = height above the arm's own sea level in metres (the dump's `sea` and `mpu`):
  B13a  land share of c0 minus f1 (within 0.005);
  B13b  over cells where c0's envelope `E` is under 1 m and that are land in both arms, the median of c0 against the
        same cells of w1 (and of f1), as c0 / other - 1 (within 15 %);
  B13c  the share of c0's land `E` covers (1 m or more) and c0's land median (the bar applies at 20 % or more:
        224-1 006 m at 3 200 km; the 800 km span is CB-3's `cb3_real_medians.py` number);
  and the land medians and top of each arm, the plains (E under 1 m) and the belt (E 1 m or more);
  the sea-level term (section 11.6: "the sea level solved before the volcanoes instead of after. CB-3 prints both"):
        c0 keeps the level solved once on `S0`; `resolve_m` is where `apply_world_structure_sea_level`'s rule (a
        2 000-bin histogram's lower edge at 1 - continentality, 0.30 for the Earth-like archetype) would put it on
        c0's finished field, in metres above the kept level, and `land_at_resolve` the land share it would give.
KF's `kf_split.py` split on a lift; this splits on `E`, as section 11.5 names. Usage:
python -I cb3_split.py <fields_dir> <stem>..."""
import json, os, sys
import numpy as np
d = sys.argv[1]
CONTINENTALITY = 0.30  # the Earth-like archetype's (`mrb_belts.rs`' `world_params`)
def resolve(f):
    """`cartalith_terrain::apply_world_structure_sea_level`, restated."""
    lo, hi = float(f.min()), float(f.max())
    rng = hi - lo if hi - lo != 0 else 1.0
    bins = np.minimum(((f - lo) / rng * 2000).astype(np.int64), 1999)
    cum = np.cumsum(np.bincount(bins, minlength=2000))
    b = int(np.argmax(cum >= np.floor((1 - CONTINENTALITY) * f.size)))
    return lo + b / 2000 * rng
def load(stem):
    p = os.path.join(d, stem + ".json")
    if not os.path.exists(p):
        return None
    m = json.load(open(p))
    f = np.fromfile(os.path.join(d, stem + ".height.f32"), "<f4").astype(np.float64)
    return (f - m["sea"]) * m["mpu"]
for s in sys.argv[2:]:
    c, f, w = load(s + "_c0"), load(s + "_f1"), load(s + "_w1")
    e = np.fromfile(os.path.join(d, s + "_c0.env.f32"), "<f4")
    lc = c > 0
    belt = e >= 1.0
    r = dict(stem=s, land_c0=round(float(lc.mean()), 4), land_f1=round(float((f > 0).mean()), 4))
    r["b13a"] = round(r["land_c0"] - r["land_f1"], 4)
    r["e_share_of_land"] = round(float((lc & belt).sum() / lc.sum()), 3)
    r["p50_c0"] = round(float(np.median(c[lc])))
    r["p50_f1"] = round(float(np.median(f[f > 0])))
    r["top_c0"], r["top_f1"] = round(float(c.max())), round(float(f.max()))
    r["plains_p50_c0"] = round(float(np.median(c[lc & ~belt])))
    r["belt_p50_c0"] = round(float(np.median(c[lc & belt]))) if (lc & belt).any() else None
    for name, o in (("w1", w), ("f1", f)):
        if o is None:
            continue
        same = lc & ~belt & (o > 0)
        a, b = float(np.median(c[same])), float(np.median(o[same]))
        r[f"b13b_vs_{name}"] = round(a / b - 1.0, 3)
        r[f"plains_same_p50_{name}"] = round(b)
        r[f"plains_same_p50_c0_vs_{name}"] = round(a)
    m = json.load(open(os.path.join(d, s + "_c0.json")))
    raw = np.fromfile(os.path.join(d, s + "_c0.height.f32"), "<f4").astype(np.float64)
    rs = resolve(raw)
    r["resolve_m"] = round((rs - m["sea"]) * m["mpu"], 1)
    r["land_at_resolve"] = round(float((raw > rs).mean()), 4)
    if w is not None:
        r["p50_w1"] = round(float(np.median(w[w > 0])))
        r["land_w1"] = round(float((w > 0).mean()), 4)
    print(json.dumps(r), flush=True)
