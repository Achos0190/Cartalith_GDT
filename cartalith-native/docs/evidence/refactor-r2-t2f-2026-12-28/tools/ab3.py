"""T2-f, the second time run, designed after the first (time.txt) read terrain +4.05 %, over the 3 % stop, and before this one was started.
Six rounds of GT-time's command over three programs: parent, step, and parent2, a byte-identical copy of parent (what two equal programs differ by here).
All six orders of the three are used once, so that no program has a better place. Every run is printed; nothing is left out."""
import itertools, re, statistics as st, sys, time
sys.argv = ["ab.py", "none", "0"]
src = open("C:/cw/fx08c_t2f/tools/ab.py", encoding="utf-8").read().split("mode, pairs = ")[0]
exec(src)
S = ("parent", "step", "parent2")
T = {k: {s: [] for s in S} for k in ("terrain", "TOTAL", "process processor time")}
seen = set()
for i, order in enumerate(itertools.permutations(S)):
    for s in order:
        o, ws, cm, cpu = run(f"{R}/exe/{s}.exe", "device_stage_bench", {"SNAP_WORLD": "world40k", "SNAP_REPS": "5"})
        a = [float(x) for x in re.findall(r"terrain total\s+([\d.]+) ms", o)]; b = [float(x) for x in re.findall(r"TOTAL rep=\d+ ([\d.]+) ms", o)]
        assert len(a) == len(b) == 5
        T["terrain"][s] += a; T["TOTAL"][s] += b; T["process processor time"][s].append(cpu * 1000)
        seen.add(re.search(r"DIGEST .*", o)[0])
        print(time.strftime("%H:%M:%S"), i, s, "terrain", a, "TOTAL", b, f"cpu {cpu:.1f} s", flush=True)
print(seen); assert len(seen) == 1
for k, d in T.items():
    m = {s: st.median(v) for s, v in d.items()}
    for s in S:
        print(f"{k:24} {s:8} median {m[s]:9.1f} [{min(d[s]):.1f}..{max(d[s]):.1f}] ms n={len(d[s])}  against parent {100 * (m[s] / m['parent'] - 1):+.2f} %")
