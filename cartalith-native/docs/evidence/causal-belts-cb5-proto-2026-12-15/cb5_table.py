"""Prints the CB-5 prototype's per-world lines (`cb5_proto.py`'s `<stem>_cb5.json`) as one table per measure.
Usage: python -I cb5_table.py <out_dir> <stem> [<stem> ...]"""
import json
import os
import sys

d = sys.argv[1]
rs = [json.load(open(os.path.join(d, s + "_cb5.json")))["res"] for s in sys.argv[2:]]
arms = list(rs[0]["arms"])
print("world | trunks (antecedent) | Hovius ratio | sinuosity median (p10-p90) | straight runs > 20 km (max km) | valley depth median m")
for r in rs:
    print(f"{r['stem']} | {r['trunks']} ({r['antecedent']}) | {r.get('hovius_ratio_median', float('nan')):.2f} | "
          f"{r.get('sinuosity_median', float('nan')):.2f} ({r.get('sinuosity_p10_p90', [0, 0])[0]:.2f}-{r.get('sinuosity_p10_p90', [0, 0])[1]:.2f}) | "
          f"{r.get('straight_runs_over_20km', 0)} ({r.get('straight_run_max_km', 0):.0f}) | {r.get('valley_depth_median_m', 0):.0f}")
for key, fmt in (("capture_share", "{:.2f}"), ("capture_median", "{:.2f}"), ("capture_share_r2", "{:.2f}"),
                 ("basins_belt", "{}"), ("basins_belt_km2", "{:.0f}"), ("rms_move_noE_m", "{:.1f}"), ("rms_move_belt_m", "{:.0f}")):
    print(f"\n{key}: arm | " + " | ".join(r["stem"] for r in rs))
    for a in arms:
        print(f"{a} | " + " | ".join(fmt.format(r["arms"][a][key]) if r["arms"][a][key] is not None else "-" for r in rs))
