"""Where Ruling KF's land-height shift comes from, on the `mrb_belts` harness's dumped fields (MRB_FIELDS): for each
seed, the land median before (w1, BR-2 off) and after (k1, BR-2 on), then the land split into the cells the belt
lifted (k1 more than LIFT_M above w1) and the rest, with the rest's median before and after. A shift that lives in
the lifted share is the belt's own area; a shift in the rest would be the plains moving. Usage:
python -I kf_split.py <fields_dir> <world> <seed>..."""
import json, os, sys
import numpy as np
LIFT_M = 200.0  # a cell the belt raised by more than this counts as the belt's (labelled judgement: twice the
                # IL blend's typical lowland move, so remap noise on the plains does not count as belt)
d, world = sys.argv[1], sys.argv[2]
def load(stem):
    m = json.load(open(os.path.join(d, stem + ".json")))
    f = np.fromfile(os.path.join(d, stem + ".height.f32"), "<f4").astype(np.float64)
    return (f - m["sea"]) * m["mpu"]
for s in sys.argv[3:]:
    a, b = load(f"{world}_s{s}_w1"), load(f"{world}_s{s}_k1")
    la, lb = a > 0, b > 0
    both = la & lb
    lifted = both & (b - a > LIFT_M)
    rest = both & ~lifted
    print(json.dumps(dict(seed=int(s), land_p50_w1=round(float(np.median(a[la]))), land_p50_k1=round(float(np.median(b[lb]))),
        lifted_share_of_land=round(float(lifted.sum() / lb.sum()), 3),
        rest_p50_w1=round(float(np.median(a[rest]))), rest_p50_k1=round(float(np.median(b[rest]))),
        rest_p90_w1=round(float(np.percentile(a[rest], 90))), rest_p90_k1=round(float(np.percentile(b[rest], 90))),
        rest_moved_over_50m=round(float((np.abs(b - a)[rest] > 50).mean()), 3))))
