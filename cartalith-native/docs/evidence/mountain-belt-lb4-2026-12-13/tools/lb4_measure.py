"""LB-4's bar LB-B5 (`MOUNTAIN_BELT_REALISM_STUDY.md` section 10.5) on the `mrb_belts` harness's dumps (MRB_FIELDS) of
the `k1` arm (BR-2 on) from two builds: "before" (GF-1's cell band) and "after" (LB-4). Per world, the share of land
cells in each of BR-2's zones (`<stem>.zone.u8`, the after build's; the two builds' zones must agree) by the rock
exposed at the finished surface (`<stem>.exposed.u8`, `geology::Rock`; 255 none). A core cell counts toward the
collision core only when its nearest margin cell (`<stem>.btype.u8`, Euclidean nearest) is a collision (btype 1); an
ocean-continent margin's core is its arc.

Bars: fold belt (zone 2) at least 80 % sedimentary (limestone, sandstone, shale) and at most 10 % gneiss or schist;
collision core at least 50 % gneiss or schist.

Usage: python -I lb4_measure.py <before_fields> <after_fields> <out_json>"""
import glob, json, os, sys
import numpy as np
from scipy import ndimage as ndi

BEFORE, AFTER, OUT = sys.argv[1], sys.argv[2], sys.argv[3]
SED, MET = (7, 8, 9), (1, 2)
NAMES = {0: "granite", 1: "gneiss", 2: "schist", 3: "plateau basalt", 4: "oceanic basalt", 5: "andesite", 6: "tuff",
         7: "limestone", 8: "sandstone", 9: "shale", 10: "unconsolidated", 255: "none"}
ZONES = {1: "foreland basin", 2: "fold belt", 3: "basement arches", 4: "core", 5: "plateau", 6: "retro", 7: "forearc",
         9: "internal zone"}


def rd(d, stem, ext, dt, shape):
    return np.fromfile(os.path.join(d, f"{stem}.{ext}"), dt).reshape(shape)


res = {}
for zp in sorted(glob.glob(os.path.join(AFTER, "*_k1.zone.u8"))):
    stem = os.path.basename(zp)[: -len(".zone.u8")]
    meta = json.load(open(os.path.join(AFTER, stem + ".json")))
    shape = (meta["gh"], meta["gw"])
    zone = rd(AFTER, stem, "zone.u8", np.uint8, shape)
    assert (zone == rd(BEFORE, stem, "zone.u8", np.uint8, shape)).all(), stem + ": the zones moved"
    bt = rd(AFTER, stem, "btype.u8", np.uint8, shape)
    _, (iy, ix) = ndi.distance_transform_edt(bt == 0, return_indices=True)
    near_coll = bt[iy, ix] == 1
    res[stem] = {}
    for tag, d in (("before", BEFORE), ("after", AFTER)):
        m_ = json.load(open(os.path.join(d, stem + ".json")))
        land = rd(d, stem, "height.f32", "<f4", shape) > m_["sea"]
        rock = rd(d, stem, "exposed.u8", np.uint8, shape)
        row = {}
        for z, name in ZONES.items():
            m = land & (zone == z)
            if name == "core":
                m, name = m & near_coll, "collision core"
            n = int(m.sum())
            if n == 0:
                continue
            r = rock[m]
            row[name] = dict(cells=n, sedimentary=round(float(np.isin(r, SED).mean()), 3),
                             gneiss_schist=round(float(np.isin(r, MET).mean()), 3),
                             top=sorted(((NAMES[int(k)], round(float((r == k).mean()), 3)) for k in np.unique(r)),
                                        key=lambda t: -t[1])[:4])
        res[stem][tag] = row
        fb, cc = row.get("fold belt"), row.get("collision core")
        print(f"{stem} {tag:6} | fold belt:", fb and f"{fb['cells']} cells, sedimentary {fb['sedimentary']:.3f}, "
              f"gneiss+schist {fb['gneiss_schist']:.3f}", "| collision core:",
              cc and f"{cc['cells']} cells, gneiss+schist {cc['gneiss_schist']:.3f}")
json.dump(res, open(OUT, "w"), indent=1)
