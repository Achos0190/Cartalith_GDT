"""Reads c6b_crater_census' lines (volcano_appearance's child crater_age_frames.rs) and prints the tables of the README.

Run: python -I analyse.py <census.log> [more logs]. Every number is from the log; nothing here re-implements the rule: the
share kept and the fresh depth are the engine's own functions, printed by the harness."""
import sys
from collections import defaultdict

W, C = [], defaultdict(list)
for path in sys.argv[1:]:
    for line in open(path, encoding="utf-8", errors="replace"):
        f = line[line.find("C6"):].rstrip("\n").split("\t")
        if f[0] == "C6W":
            W.append(f[1:])
        elif f[0] == "C6C":
            C[(f[1], f[2])].append(dict(zip("cx cy r d t b h deep bowl rim new land lake".split(), map(float, f[3:16]))))
SIX = ["4242_earth_800", "246371_earth_800", "314159_earth_800", "483920_classic_800", "12345_earth_3200", "4242_earth_planet"]
med = lambda v: sorted(v)[len(v) // 2] if v else float("nan")
tags = list(dict.fromkeys(w[0] for w in W))

print("WORLDS: tag | s off/on | sea off/on | land share off/on | coast cells flipped | land m p10 p50 p90 p99 top off -> on | lakes off -> on (cells) | craters")
by = {(w[0], w[1]): w for w in W}
for t in tags:
    a, b = by[(t, "off")], by[(t, "on")]
    print(f"{t} | {a[2]}/{b[2]} | {a[3]}/{b[3]} | {a[4]}/{b[4]} | {b[5]} | {' '.join(a[6:11])} -> {' '.join(b[6:11])} | {a[11]} ({a[12]}) -> {b[11]} ({b[12]}) | {a[13]}")
print("lakes, all worlds:", sum(int(by[(t, 'off')][11]) for t in tags), "->", sum(int(by[(t, 'on')][11]) for t in tags), "| cells",
      sum(int(by[(t, 'off')][12]) for t in tags), "->", sum(int(by[(t, 'on')][12]) for t in tags))

grp = {"belt >=0.5": lambda c: c["b"] >= .5, "between": lambda c: .1 <= c["b"] < .5, "quiet <0.1": lambda c: c["b"] < .1}
for name, ts in (("the sheet's six worlds", [t for t in SIX if (t, "on") in C]), ("all worlds", tags)):
    on, off = ([c for t in ts for c in C[(t, a)]] for a in ("on", "off"))
    print(f"\nCRATERS, {name}: {len(on)}, on land {sum(c['land'] > 0 for c in on)}, at sea {sum(c['land'] == 0 for c in on)}")
    print("setting | n on land | rule keeps over 0.25 | median share kept by rule | median metres deep in the finished map off -> on | median new depth | crater lakes off -> on")
    for g, pick in grp.items():
        a, b = ([c for c in s if c["land"] and pick(c)] for s in (off, on))
        if b:
            print(f"{g} | {len(b)} | {sum(c['bowl'] > .25 for c in b)} ({sum(c['bowl'] > .25 for c in b) / len(b):.0%}) | {med([c['bowl'] for c in b]):.2f} | {med([c['deep'] for c in a]):.0f} -> {med([c['deep'] for c in b]):.0f} | {med([c['new'] for c in b]):.0f} | {sum(c['lake'] for c in a):.0f} -> {sum(c['lake'] for c in b):.0f}")
    land = [c for c in on if c["land"]]
    print("ages on land: under 0.1 Myr", sum(c["t"] < .1 for c in land), "| under 1", sum(c["t"] < 1 for c in land), "| 1-10", sum(1 <= c["t"] < 10 for c in land), "| 10-50", sum(10 <= c["t"] < 50 for c in land), "| 50 up", sum(c["t"] >= 50 for c in land))
    print("widths on land: under 2 km", sum(c["d"] < 2 for c in land), "| 2-3.2", sum(2 <= c["d"] <= 3.2 for c in land), "| 3.2-20", sum(3.2 < c["d"] < 20 for c in land), "| 20-60", sum(20 <= c["d"] < 60 for c in land), "| 60 up", sum(c["d"] >= 60 for c in land))
    for g in ("under 10 Myr", "10-50", "50 up"):
        lo, hi = {"under 10 Myr": (0, 10), "10-50": (10, 50), "50 up": (50, 1e9)}[g]
        print("  quiet land,", g, "| n", len(z := [c for c in land if c["b"] < .1 and lo <= c["t"] < hi]), "| median kept", f"{med([c['bowl'] for c in z]):.2f}")
    for arm, s in (("off", off), ("on", on)):
        deep = [c for c in s if c["deep"] > c["new"]]
        print(f"deeper in the finished map than a new crater, switch {arm}: {len(deep)} of {len(s)} (on land {sum(c['land'] > 0 for c in deep)})")
        if arm == "on":
            for c in sorted(deep, key=lambda c: c["new"] - c["deep"])[:12]:
                print(f"    at ({c['cx']:.0f},{c['cy']:.0f}) {c['d']:.1f} km, belt {c['b']:.2f}, ground {c['h']:.0f} m, land {c['land']:.0f}: {c['deep']:.0f} m against {c['new']:.0f}")
    q = [c["deep"] / ((c["bowl"] - .2 * c["rim"]) * c["new"]) for c in on if c["land"] and (c["bowl"] - .2 * c["rim"]) * c["new"] > 20]
    if q:
        q.sort()
        print(f"finished map over stamped depth (craters over 20 m deep on land): n {len(q)}, median {med(q):.2f}, quarter {q[len(q) // 4]:.2f} to {q[3 * len(q) // 4]:.2f}")
