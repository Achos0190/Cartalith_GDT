"""Tabulates `cb5_proto2.py`'s `<stem>_cb5b.json` files: per arm and world, CB-R3, CB-R3a, CB-R3b, the share meeting
any course, CB-R4's basin count, the RMS move where E is 0 and the syncline monotone share; then the trunks, CB-R5 and
CB-R6 per world. Usage: python -I cb5b_table.py <out_dir> <stem> [<stem> ...]"""
import json
import os
import sys

d, stems = sys.argv[1], sys.argv[2:]
R = {s: json.load(open(os.path.join(d, f"{s}_cb5b.json")))["res"] for s in stems}
print("world: trunks (dropped under 2 cells) | sinuosity median (p10-p90) | straight runs > 20 km (max km) | S3 vs L+E median |m|")
for s, r in R.items():
    print(f"{s}: {r['trunks']} ({r['dropped_under_2_cells']}) | {r.get('sinuosity_median', float('nan')):.2f} "
          f"({', '.join(f'{x:.2f}' for x in r.get('sinuosity_p10_p90', []))}) | {r.get('straight_runs_over_20km', '-')} "
          f"({r.get('straight_run_max_km', 0):.1f}) | {r['s3_minus_L_plus_E_median_abs_m']:.1f}")
print("\nCB-R6 per cap: course cells deeper than the cap (trunks with any) | floor depth median m")
for s, r in R.items():
    print(s, " ".join(f"{k}: {v['cb_r6_cells_over_cap']} ({v.get('cb_r6_trunks_over_cap')}) {v['floor_depth_median_m']:.0f} m" for k, v in r["caps"].items()))
fields = [("cb_r3", "CB-R3"), ("cb_r3a", "CB-R3a"), ("cb_r3b", "CB-R3b"), ("into_any_median", "any course"),
          ("basins_belt", "CB-R4 basins"), ("rms_move_noE_m", "RMS E=0 m"), ("syncline_monotone_share", "sync monotone")]
for f, name in fields:
    print(f"\n{name}: arm | " + " | ".join(stems))
    for arm in R[stems[0]]["arms"]:
        vals = []
        for s in stems:
            v = R[s]["arms"].get(arm, {}).get(f)
            vals.append("-" if v is None else (f"{v}" if isinstance(v, int) else f"{v:.2f}"))
        print(f"  {arm} | " + " | ".join(vals))
