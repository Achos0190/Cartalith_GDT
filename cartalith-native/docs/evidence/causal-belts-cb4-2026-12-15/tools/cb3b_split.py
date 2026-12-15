"""CB-3b's B13 split and ablation table on the `mrb_belts` harness's field dumps (MRB_FIELDS), CB-3's `cb3_split.py`
with the arms and folders as arguments, so the same reading runs on CB-3's and CB-3b's dumps and on the ablation arms
(`+nil`: Ruling IL's keep share off; `+nh`: no levelling at all; `+ma`: the map's own anchor under the switch).

Per world stem `<world>_s<seed>` and each pair `<c_dir>:<c_arm>` against `<w_dir>:<w_arm>` (the switch-on arm against
the belt-free world, BR-2's zones off), land = height above the arm's own sea level in metres (the dump's `sea` and
`mpu`), `E` read from the switch-on arm's own `.env.f32`:
  b13a   land share of c against f (f1 from `--f <dir>:f1`; within 0.005);
  b13b   over cells where E < 1 m and land in both, median(c) / median(w) - 1 (within 15 %);
  b13c   E's share of c's land and c's land median (the bar at 20 % or more: 224-1 006 m at 3 200 km, 314-3 073 m at
         800 km, CB-3's `real_medians_800_3200.txt`);
  pl_c / pl_w  the two plains medians (m) behind b13b;
  north  the median land height of rows 0-100 (31337's north edge; f1 813 m, CB-3 1 908 m in CB-3's README item 5),
         and rows 100-240.
Usage: python -I cb3b_split.py --f <dir>:f1 --pair <c_dir>:<c_arm>,<w_dir>:<w_arm> [--pair ...] <stem>..."""
import json, os, sys
import numpy as np

args = sys.argv[1:]
f_src, pairs, stems = None, [], []
i = 0
while i < len(args):
    if args[i] == "--f":
        f_src = args[i + 1].rsplit(":", 1); i += 2
    elif args[i] == "--pair":
        c, w = args[i + 1].split(",")
        pairs.append((c.rsplit(":", 1), w.rsplit(":", 1))); i += 2
    else:
        stems.append(args[i]); i += 1


def load(src, stem):
    d, arm = src
    p = os.path.join(d, f"{stem}_{arm}.json")
    if not os.path.exists(p):
        return None, None
    m = json.load(open(p))
    h = np.fromfile(os.path.join(d, f"{stem}_{arm}.height.f32"), "<f4").astype(np.float64)
    return (h - m["sea"]) * m["mpu"], m


for s in stems:
    f, _ = load(f_src, s) if f_src else (None, None)
    for (cs, ws) in pairs:
        c, m = load(cs, s)
        w, _ = load(ws, s)
        if c is None or w is None:
            print(json.dumps(dict(stem=s, c=":".join(cs), w=":".join(ws), missing=True)))
            continue
        envp = os.path.join(cs[0], f"{s}_{cs[1]}.env.f32")
        e = np.fromfile(envp, "<f4") if os.path.exists(envp) else np.zeros_like(c, dtype=np.float32)
        gw, gh = m["gw"], m["gh"]
        lc = c > 0
        belt = e >= 1.0
        same = lc & ~belt & (w > 0)
        r = dict(stem=s, c=cs[1], w=ws[1], c_dir=os.path.basename(cs[0]))
        r["land_c"] = round(float(lc.mean()), 4)
        if f is not None:
            r["b13a"] = round(r["land_c"] - float((f > 0).mean()), 4)
        r["e_share"] = round(float((lc & belt).sum() / max(lc.sum(), 1)), 3)
        r["p50_c"] = round(float(np.median(c[lc])))
        r["pl_c"], r["pl_w"] = round(float(np.median(c[same]))), round(float(np.median(w[same])))
        r["b13b"] = round(float(np.median(c[same])) / float(np.median(w[same])) - 1.0, 3)
        r["belt_p50_c"] = round(float(np.median(c[lc & belt]))) if (lc & belt).any() else None
        if (lc & belt & (e > 1000)).any():
            r["belt_less_E_p50"] = round(float(np.median((c - e)[lc & (e > 1000)])))
        r["top_c"] = round(float(c.max()))

        for name, (a, b) in (("north_0_100", (0, 100)), ("rows_100_240", (100, 240))):
            for who, fld in (("c", c), ("f1", f), ("w", w)):
                if fld is None:
                    continue
                band = fld.reshape(gh, gw)[a:b]
                r[f"{name}_{who}"] = round(float(np.median(band[band > 0]))) if (band > 0).any() else None
        print(json.dumps(r), flush=True)
