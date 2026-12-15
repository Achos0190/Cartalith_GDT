"""Prints the README's section 5 tables from `results/trunks_*.txt` (no dumps needed): `python table.py`."""
import os
import re

HERE = os.path.dirname(os.path.abspath(__file__))
WORLDS = ["region3200_s12345", "region3200_s31337", "region3200_s4242", "region1600_s12345", "region1600_s31337"]
BAR = r"CB-R3a ([\d.]+)\s+CB-R3b ([\d.]+)\s+CB-R3 ([\d.]+)\s+any course ([\d.]+)\s+CB-R4 (\d+)"


def read(world, arm):
    """One world's lines: the header's numbers, then the five bars on each surface in the order `trunks.py` prints."""
    lines = open(f"{HERE}/results/trunks_{world}_{arm}.txt").read().splitlines()
    head = re.search(r": (\d+) trunks.*sinuosity ([\d.]+), (\d+) straight.*longest (\d+)\); CB-R6 (\d+) cells.*on (\d+) trunks", lines[0]).groups()
    return head, [re.search(BAR, ln).groups() for ln in lines[1:5]], re.findall(r"(\d+) (?:outlets )?carry", lines[5]), lines[1].split("ends: ")[1]


for arm in ("s3", "fill_own_basins", "all_three"):
    d = [read(w, arm) for w in WORLDS]
    print(f"\n{arm}: " + " | ".join(WORLDS))
    row = lambda name, f: print(f"  {name}: " + " | ".join(f(x) for x in d))  # noqa: E731
    row("trunks", lambda x: x[0][0])
    row("CB-R3a", lambda x: x[1][0][0])
    row("CB-R3b", lambda x: x[1][0][1])
    row("CB-R4 on stage 5", lambda x: x[1][0][4])
    row("CB-R5 sinuosity / straight runs over 20 km (longest)", lambda x: f"{x[0][1]} / {x[0][2]} ({x[0][3]})")
    row("CB-R6 cells below the cap (trunks)", lambda x: f"{x[0][4]} ({x[0][5]})")
    row("CB-R3, for CB-6", lambda x: x[1][0][2])
    row("where owned water ends", lambda x: x[3])
    for k, name in ((1, "graded synclines"), (2, "and tilt x1"), (3, "and tilt x4")):
        row(f"{name}: R3a / R3b / R3 / any course", lambda x: " / ".join(x[1][k][:4]))
    row("outlets for 50 % / 80 % of the belt with no trunk placed", lambda x: " / ".join(x[2]))
