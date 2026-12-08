"""Markdown tables from the per-arm richness outputs (jq3 planet-look frames). python -I table.py <rich_dir>"""
import sys, re
D = sys.argv[1]
arms = [("s_base", "A base"), ("s_cap25", "B cap 0.25"), ("s_cap50", "C cap 0.5"), ("s_h07", "D H 0.7"), ("s_h05", "E H 0.5"), ("s_h07c25", "F H 0.7 + cap 0.25")]
R = {}
for a, _ in arms:
    try:
        for l in open(f"{D}/jq3_rich_{a}.txt").read().splitlines()[1:]:
            p = l.split()
            if len(p) < 8: continue
            R[(a, p[0].replace("810621_", "").replace("_base", ""))] = [float(x) for x in p[1:]]
    except FileNotFoundError:
        pass
names = ["40075_fit", "40075_k4", "40075_k16", "40075_k64", "40075_low_k4", "40075_low_k16", "40075_w_low_k39", "40075_low_k64", "800_fit", "800_k4", "800_k16", "800_k64", "800_low_k4", "800_low_k16", "800_low_k64"]
for col, nm in ((1, "colours per 10k land px"), (2, "texture (mean |Laplacian| of luma)"), (4, "flat % (9x9 luma sd < 1.5)")):
    print(f"\n**{nm}**\n")
    print("| view | " + " | ".join(l for a, l in arms if (a, names[0]) in R) + " |")
    print("|---|" + "---|" * sum(1 for a, l in arms if (a, names[0]) in R))
    for n in names:
        print(f"| {n} | " + " | ".join(f"{R[(a, n)][col]:.2f}" for a, l in arms if (a, names[0]) in R) + " |")
