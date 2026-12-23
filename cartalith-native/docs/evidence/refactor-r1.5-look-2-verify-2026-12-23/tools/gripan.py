import sys; sys.stdout.reconfigure(encoding="utf-8", errors="replace")
"""gripan.py <log>...: the earlier verifier's `grip` leg: per window, smallest size, faults at it (the part after ' | '), and whether it opens again at that size."""
import re, sys
for p in sys.argv[1:]:
    L = open(p, errors="replace", encoding="utf-8").read().splitlines()
    n = 0; faults = []; notkept = []; unfr = []
    last = {}
    for l in L:
        m = re.match(r"MEAS grip (.+?) \[(.*?)\]: \((\d+), (\d+)\) -> \((\d+), (\d+)\), min \((\d+), (\d+)\)(?:\s+\| (.*))?$", l)
        if m:
            n += 1; last = dict(name=m[1], small=(int(m[5]), int(m[6])), mn=(int(m[7]), int(m[8])))
            if m[9]: faults.append(f"{m[1]} {last['small']}: {m[9][:90]}")
            continue
        m = re.match(r"MEAS grip (.+?) opened again: \((\d+), (\d+)\)", l)
        if m and last.get("name") == m[1] and (int(m[2]), int(m[3])) != last["small"]:
            notkept.append(f"{m[1]}: pulled to {last['small']}, opened again at ({m[2]}, {m[3]})")
        m = re.match(r"MEAS frame smallest (.+?): (.*)", l)
        if m and not m[2].startswith("one colour"): unfr.append(f"{m[1]}: {m[2][:60]}")
    print(f"== {p.split('/')[-1]}: {n} windows pulled; {len(faults)} with a fault at the smallest size; {len(notkept)} not opened at that size again; {len(unfr)} frames not one colour")
    for x in faults: print("   fault:", x)
    for x in notkept: print("   not kept:", x)
    for x in unfr[:8]: print("   frame:", x)
