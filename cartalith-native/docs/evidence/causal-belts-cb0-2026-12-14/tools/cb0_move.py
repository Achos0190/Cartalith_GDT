"""CB-0: what the switch moves, per world, from the `mrb_belts` harness's field dumps (MRB_FIELDS; stems
`<world>_s<seed>_<arm>`, f1 = BR-3's belts, the app today; c0 = f1 with `tect.belt_causal`). Land is read on the f1
world (height above its sea level). Prints the land share of both (bar B13a: within 0.005, read here at full precision,
not the harness's three decimals), and the height change c0 - f1 in metres (f1's metres per unit) as RMS and mean over
the land of the drawn zones and over the land no belt reaches (zone 0, `MOUNTAIN_BELT_REALISM_STUDY.md` section 11.8's
"the whole world moves" risk: the parked BR-4 v1 moved RMS 95-340 m), and the share of that land moved by more than
1 m.

Usage: python -I cb0_move.py <fields_dir> [before_arm after_arm]"""
import json, os, sys, glob
import numpy as np

d = sys.argv[1]
a0, a1 = (sys.argv[2], sys.argv[3]) if len(sys.argv) > 3 else ("f1", "c0")
for js in sorted(glob.glob(os.path.join(d, f"*_{a0}.json"))):
    stem0 = os.path.basename(js)[:-5]
    stem1 = stem0[: -len(a0)] + a1
    if not os.path.exists(os.path.join(d, stem1 + ".json")):
        continue
    m0, m1 = json.load(open(js)), json.load(open(os.path.join(d, stem1 + ".json")))
    sh = (m0["gh"], m0["gw"])
    h0 = np.fromfile(os.path.join(d, stem0 + ".height.f32"), "<f4").reshape(sh).astype(np.float64)
    h1 = np.fromfile(os.path.join(d, stem1 + ".height.f32"), "<f4").reshape(sh).astype(np.float64)
    zp = os.path.join(d, stem0 + ".zone.u8")
    z = np.fromfile(zp, np.uint8).reshape(sh) if os.path.exists(zp) else np.zeros(sh, np.uint8)
    land0, land1 = h0 > m0["sea"], h1 > m1["sea"]
    dm = (h1 - h0) * m0["mpu"]
    out = [f"{stem0[:-len(a0)-1]}: land {land0.mean():.4f} -> {land1.mean():.4f} ({land1.mean() - land0.mean():+.4f}, "
           f"B13a {'pass' if abs(land1.mean() - land0.mean()) <= 0.005 else 'FAIL'})"]
    for name, sel in (("drawn zones", (z != 0) & land0), ("no belt", (z == 0) & land0)):
        if sel.any():
            v = dm[sel]
            out.append(f"{name}: RMS {np.sqrt((v * v).mean()):.1f} m, mean {v.mean():+.1f} m, moved >1 m {(np.abs(v) > 1).mean():.3f} "
                       f"of {sel.sum()} cells")
    print(" | ".join(out))
