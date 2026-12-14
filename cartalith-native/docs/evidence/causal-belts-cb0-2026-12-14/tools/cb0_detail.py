"""CB-0: how much fine relief the switch takes away, the number behind the frames' "smooth" (README section 4).
Per world and zone group, on f1's land: the RMS of the height minus its box mean over a square `HP_KM` across (the
relief finer than the gully lattice's first octave, which is what a frame at x4 shades), f1 -> c0, in metres. Groups:
`gully off` = the zones CB-0 takes the gully term from (`orogen::gully_zone` false: 1, 2, 3, 6, 9); `gully kept` =
core, plateau, forearc, trench (4, 5, 7, 8). `HP_KM` 20 km: the first gully octave (`orogen.rs`, `ZONE_RAMP_KM`'s
doc), a judgement, at least 3 cells on every map measured.

Usage: python -I cb0_detail.py <fields_dir> [before_arm after_arm]"""
import json, os, sys, glob
import numpy as np
from scipy import ndimage as ndi

HP_KM = 20.0
OFF, KEPT = (1, 2, 3, 6, 9), (4, 5, 7, 8)
d = sys.argv[1]
a0, a1 = (sys.argv[2], sys.argv[3]) if len(sys.argv) > 3 else ("f1", "c0")
for js in sorted(glob.glob(os.path.join(d, f"*_{a0}.json"))):
    stem0 = os.path.basename(js)[:-5]
    stem1 = stem0[: -len(a0)] + a1
    if not os.path.exists(os.path.join(d, stem1 + ".json")):
        continue
    m = json.load(open(js))
    sh, cell = (m["gh"], m["gw"]), m["km"] / m["gw"]
    k = max(3, int(round(HP_KM / cell)) | 1)
    z = np.fromfile(os.path.join(d, stem0 + ".zone.u8"), np.uint8).reshape(sh)
    out = []
    for arm, stem in ((a0, stem0), (a1, stem1)):
        h = np.fromfile(os.path.join(d, stem + ".height.f32"), "<f4").reshape(sh).astype(np.float64) * m["mpu"]
        hp = h - ndi.uniform_filter(h, k, mode="nearest")
        land = h > m["sea"] * m["mpu"]
        row = []
        for name, zs in (("gully off", OFF), ("gully kept", KEPT)):
            sel = np.isin(z, zs) & land
            row.append(f"{name} {np.sqrt((hp[sel] ** 2).mean()):.0f} m ({sel.sum()})" if sel.any() else f"{name} -")
        out.append(f"{arm}: " + ", ".join(row))
    print(f"{stem0[:-len(a0)-1]} (box {k} cells): " + " | ".join(out))
