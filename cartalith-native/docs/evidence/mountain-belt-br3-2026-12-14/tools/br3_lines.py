"""B13 and generation time from the `mrb_belts` harness's printed lines (`harness_lines.txt`): per world and seed, the
land share and land median of `k1` (BR-2's belts) and `f1` (with the fold field), B13's two tests (land share within
0.005, land median within 15 %), and the paired generation times (median, min..max of f1 / k1 per scale; one run per
arm, interleaved, on a machine shared with other lanes, so only the paired ratio is read).

Usage: python -I br3_lines.py <harness_lines.txt>"""
import re, sys, statistics as st
pat = re.compile(r"MRB (\S+) s(\d+) (\w+): terrain land ([\d.]+), land m p10 (-?\d+) p50 (-?\d+) p90 (-?\d+) p99 (-?\d+) max (-?\d+) \| vs first arm RMS ([\d.]+) m, ([\d.]+) of cells moved \| generate (\d+) ms")
rows = {}
for line in open(sys.argv[1], encoding="utf-8"):
    m = pat.search(line)
    if m:
        w, s, a = m.group(1), int(m.group(2)), m.group(3)
        rows[(w, s, a)] = dict(land=float(m.group(4)), p50=int(m.group(6)), p90=int(m.group(7)), rms=float(m.group(10)),
                               moved=float(m.group(11)), ms=int(m.group(12)))
ratios = {}
for (w, s, a), r in sorted(rows.items()):
    if a != "f1" or (w, s, "k1") not in rows:
        continue
    k = rows[(w, s, "k1")]
    dl, dp = r["land"] - k["land"], (r["p50"] - k["p50"]) / max(k["p50"], 1)
    ok = abs(dl) <= 0.005 and abs(dp) <= 0.15
    ratios.setdefault(w, []).append(r["ms"] / k["ms"])
    print(f"{w} s{s}: land {k['land']:.3f} -> {r['land']:.3f} ({dl:+.4f}), p50 {k['p50']} -> {r['p50']} ({100 * dp:+.1f} %), "
          f"p90 {k['p90']} -> {r['p90']}, RMS {r['rms']:.0f} m, moved {r['moved']:.3f}, B13 {'pass' if ok else 'FAIL'}, "
          f"generate {k['ms']} -> {r['ms']} ms")
for w, v in ratios.items():
    print(f"{w}: generate f1 / k1 median {st.median(v):.2f} ({min(v):.2f}..{max(v):.2f}), {len(v)} pairs")
