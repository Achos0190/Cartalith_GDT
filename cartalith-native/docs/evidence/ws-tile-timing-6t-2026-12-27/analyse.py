"""Turns phone_out.log and pc_out.log into the tables of README.md: python -I analyse.py <folder with the logs>.
Medians leave out the warm-up repeat. Digests are compared stage by stage between the two machines."""
import re, sys, statistics as st, collections, os

d = sys.argv[1]
ORDER = ["base", "solve", "ice", "mean", "breach", "trace", "carve"]

def parse(name):
    """(window, routings, jobs, threads) -> {"S": {stage: [(wall, cpu, core, khz)]}, "J": [...], "B": [...], "digest": {stage: set}, "note": str}"""
    cases, cur = collections.OrderedDict(), None
    for line in open(os.path.join(d, name), encoding="utf-8", errors="replace"):
        kv = dict(re.findall(r"(\w+)=(\S+)", line))
        if line.startswith("H "):
            key = (kv["window"].replace(".win", ""), int(kv["routings"]), int(kv["jobs"]), int(kv["threads"]))
            if float(kv["sustain"]) > 0:
                key = key + ("sustain",)
            cur = cases[key] = {"S": collections.defaultdict(list), "J": [], "B": [], "digest": collections.defaultdict(set), "note": "", "L": []}
        elif cur is None:
            continue
        elif line.startswith("L "):
            cur["L"].append(int(line.split("=")[1] or -1))
        elif line.startswith("S "):
            cur["digest"][kv["stage"]].add(kv["digest"])
            if kv["rep"] != "warm":
                cur["S"][kv["stage"]].append((float(kv["ms"]), float(kv["cpu"]), int(kv["core"]), int(kv["khz"])))
        elif line.startswith("J "):
            cur["note"] = " ".join(f"{k}={kv[k]}" for k in ("cells", "icy", "runs", "chan"))
            if kv["rep"] != "warm":
                cur["J"].append((float(kv["total_ms"]), float(kv["cpu_ms"]), kv["rep"], float(kv["at"])))
        elif line.startswith("B ") and kv["rep"] != "warm":
            cur["B"].append((float(kv["wall_ms"]), kv["rep"], float(kv["at"])))
    return cases

def mmm(v, unit=1000.0, p=2):
    return f"{st.median(v)/unit:.{p}f} ({min(v)/unit:.{p}f}..{max(v)/unit:.{p}f})"

phone, pc = parse("phone_out.log"), parse("pc_out.log")

print("## digests")
bad = 0
for key, c in phone.items():
    other = pc.get(key[:4])
    for stage, got in c["digest"].items():
        ref = other["digest"].get(stage) if other else None
        if ref is None:  # the sustained case has no PC twin: compare with the single-tile PC case
            ref = pc.get((key[0], key[1], 1, 1), {"digest": {}})["digest"].get(stage)
        if len(got) != 1 or ref != got:
            bad += 1
            print("DIFF", key, stage, got, ref)
n = sum(len(c["digest"]) for c in phone.values())
print(f"{n} stage digests on the phone checked against the PC, {bad} differ; phone cases {len(phone)}, PC cases {len(pc)}")

# The same tile must come out the same whatever the job count or the pool size.
for label, src in (("6T", phone), ("PC", pc)):
    seen = collections.defaultdict(set)
    for key, c in src.items():
        for stage, got in c["digest"].items():
            seen[(key[0], key[1], stage)] |= got
    print(f"{label}: {len(seen)} (window, routings, stage) digests over all job and thread counts, {sum(len(v) != 1 for v in seen.values())} with more than one value")

print("\n## 6T and PC: one tile with a pool of 8 threads, seconds (wall)")
print("| machine | window | R | " + " | ".join(ORDER) + " | total |")
print("|---" * (len(ORDER) + 4) + "|")
for label, src in (("6T", phone), ("PC", pc)):
    for key, c in src.items():
        if key[2:] == (1, 8):
            print(f"| {label} | {key[0]} | {key[1]} | " + " | ".join(mmm([x[0] for x in c["S"][s]]) for s in ORDER) + f" | {mmm([x[0] for x in c['J']])} |")

for label, src in (("6T", phone), ("PC", pc)):
    print(f"\n## {label}: one tile alone, one thread, seconds: median (min..max) of wall")
    print("| window | R | " + " | ".join(ORDER) + " | total wall | total processor | ice_worst |")
    print("|---" * (len(ORDER) + 5) + "|")
    for key, c in src.items():
        if key[2:] != (1, 1):
            continue
        cells = [mmm([x[0] for x in c["S"][s]]) for s in ORDER]
        print(f"| {key[0]} | {key[1]} | " + " | ".join(cells) + f" | {mmm([x[0] for x in c['J']])} | {mmm([x[1] for x in c['J']])} | {mmm([x[0] for x in c['S']['ice_worst']])} |")
        print(f"<!-- {c['note']} cores {sorted({x[2] for s in ORDER for x in c['S'][s]})} khz {sorted({x[3] for s in ORDER for x in c['S'][s]})} load {c['L']} -->")

for label, src in (("6T", phone), ("PC", pc)):
    print(f"\n## {label}: side by side, seconds")
    print("| window | R | jobs x threads | per tile wall | per tile processor | batch wall | tiles per s vs one | cores | load % |")
    print("|---|---|---|---|---|---|---|---|---|")
    for key, c in src.items():
        if len(key) > 4:
            continue
        one = src.get((key[0], key[1], 1, 1))
        base = st.median([x[0] for x in one["J"]]) if one else float("nan")
        wall = [x[0] for x in c["B"]]
        per = [x[0] for x in c["J"]]
        rate = key[2] * base / st.median(wall) if key[2] > 1 else (base / st.median(per))
        cores = sorted({x[2] for s in ORDER for x in c["S"][s]})
        print(f"| {key[0]} | {key[1]} | {key[2]} x {key[3]} | {mmm(per)} | {mmm([x[1] for x in c['J']])} | {mmm(wall) if key[2] > 1 else '-'} | {rate:.2f} | {cores} | {c['L']} |")

print("\n## PC to 6T ratio, one tile one thread (processor time, medians)")
print("| window | R | " + " | ".join(ORDER) + " | total processor | total wall |")
print("|---" * (len(ORDER) + 4) + "|")
for key, c in phone.items():
    if key[2:] != (1, 1) or key not in pc:
        continue
    o = pc[key]
    def r(s):
        a, b = st.median([x[0] for x in c["S"][s]]), st.median([x[0] for x in o["S"][s]])
        return f"{a / b:.1f}" if b > 20 else "-"
    print(f"| {key[0]} | {key[1]} | " + " | ".join(r(s) for s in ORDER) + f" | {st.median([x[1] for x in c['J']]) / st.median([x[1] for x in o['J']]):.1f} | {st.median([x[0] for x in c['J']]) / st.median([x[0] for x in o['J']]):.1f} |")

print("\n## sustained")
for key, c in phone.items():
    if len(key) > 4:
        by = collections.OrderedDict()
        for total, cpu, rep, at in c["J"]:
            by.setdefault(rep, []).append(total)
        ends = {rep: at for _, rep, at in c["B"]}
        walls = {rep: w for w, rep, _ in c["B"]}
        t0 = None
        for rep, v in by.items():
            t0 = t0 or ends[rep] - walls[rep] / 1000
            print(f"{rep}: ends at {ends[rep] - t0:.0f} s, batch wall {walls[rep]/1000:.2f} s, per tile median {st.median(v)/1000:.2f} s ({min(v)/1000:.2f}..{max(v)/1000:.2f}), t_abs {ends[rep]:.0f}")

temps = os.path.join(d, "phone_temps.log")
if os.path.exists(temps):
    rows = [dict(re.findall(r"([\w-]+)=(\d+)", l)) for l in open(temps) if l.startswith("T ")]
    batt = [int(r["batt"]) / 10 for r in rows]
    cpu = [max(int(v) for k, v in r.items() if k.endswith("-usr")) / 1000 for r in rows]
    big = [max(int(r[f"cpu{i}"]) for i in (4, 5, 6, 7)) / 1000 for r in rows]
    print(f"\n## temps: {len(rows)} samples, battery {min(batt)}..{max(batt)} C, hottest core zone {min(cpu):.1f}..{max(cpu):.1f} C, fastest big core {min(big):.0f}..{max(big):.0f} MHz")
    print("STOP lines:", sum(1 for l in open(temps) if l.startswith("STOP")))

    sus = [r for r in rows if any(c["J"] and len(k) > 4 and min(x[3] for x in c["J"]) - 8 <= int(r["at"]) <= max(x[3] for x in c["J"]) for k, c in phone.items())]
    if sus:
        big = [[int(r[f"cpu{i}"]) / 1000 for i in (4, 5, 6, 7)] for r in sus]
        hot = [max(int(v) for k, v in r.items() if k.endswith("-usr")) / 1000 for r in sus]
        print(f"during the sustained run: {len(sus)} samples, slowest big core {min(map(min, big)):.0f} MHz, median of the slowest {st.median(map(min, big)):.0f} MHz, hottest zone {min(hot):.1f}..{max(hot):.1f} C, battery {int(sus[0]['batt'])/10}..{int(sus[-1]['batt'])/10} C")

# The wait model of the pre-analysis, section 6.2, with its own tile counts for a 200 x 112 km view: each level L1..L3
# holds 1 to 3 tiles, L4 (76 m) holds 18 to 24 tiles of 512 or 6 to 12 of 1,024, and a level starts when its parent level
# is done. A batch of r tiles on W workers takes the measured per-tile time with r jobs side by side (3 uses the figure
# for 4). Low: fewest tiles, 6 routings, the faster window. High: most tiles, 10 routings, the slower window.
def tile_s(window, size, r, jobs, src=None):
    c = (src or phone)[(f"{window}_{size}", r, {3: 4}.get(jobs, jobs), 1)]
    return st.median([x[0] for x in c["J"]]) / 1000

def level_s(window, size, r, n, workers, src=None):
    full, rest = divmod(n, workers)
    return full * tile_s(window, size, r, workers, src) + (tile_s(window, size, r, rest, src) if rest else 0)

for label, src in (("6T", phone), ("PC (busy)", pc)):
    print(f"\n## {label} wait for a fresh 200 km view, seconds (low to high), from measured per-tile times")
    print("| tile | workers | 306 m view (L1..L3) | 76 m view (L1..L4) |")
    print("|---|---|---|---|")
    for size, l4 in ((512, (18, 24)), (1024, (6, 12))):
        for workers in (1, 2, 4):
            low = min(3 * level_s(w, size, 6, 1, workers, src) for w in ("mountain", "plain"))
            high = max(3 * level_s(w, size, 10, 3, workers, src) for w in ("mountain", "plain"))
            low4 = low + min(level_s(w, size, 6, l4[0], workers, src) for w in ("mountain", "plain"))
            high4 = high + max(level_s(w, size, 10, l4[1], workers, src) for w in ("mountain", "plain"))
            print(f"| {size} | {workers} | {low:.0f} to {high:.0f} | {low4:.0f} to {high4:.0f} |")
