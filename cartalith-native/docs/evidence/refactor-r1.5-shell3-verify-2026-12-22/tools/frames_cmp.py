"""Base frames against merged ones, and the rule on the towns that changed: the picture that shows least water in the frame of
before has under 10 % (rasterised here with the lane's own `water()`), and in no town whose frame stayed does the drawn river
show under 10 % while a refit would have moved it."""
import sys; sys.path.insert(0, "C:/cw/fx08/cartalith-native/docs/evidence/refactor-r1.5-drawn-river-2026-12-22/tools")
import drawnriver_measure as m
G = "C:/cw/s3v_scr/gates/"
for seed in (483920, 1200):
    b, n = ({int(l.split()[0]): l.split()[1] for l in open(f"{G}frames_{w}_{seed}.txt")} for w in ("base", "merged"))
    T = {t["id"]: t for t in m.load(f"{G}drawn_{seed}.jsonl")}
    ch = [k for k in b if b[k] != n.get(k)]
    print(f"seed {seed}: {len(b)} towns, {len(n)} now, frame bytes equal {sum(b[k] == n.get(k) for k in b)}, changed {len(ch)}")
    print("   changed towns that broke the rule:", [(k, T[k]["name"], round(T[k]["least"], 1)) for k in ch if not (T[k]["mapped"] and T[k]["least"] < 10)])
    print("   mapped towns that stayed though a refit moves them and water is under 10 %:", [(k, T[k]["name"], round(T[k]["least"], 1)) for k in T if k not in ch and T[k]["mapped"] and T[k]["least"] < 10 and max(abs(x - y) for x, y in zip(T[k]["refit"], T[k]["old"])) > 1e-3 * max(T[k]["old"][2:])])
    print("   houses in the changed ones, smaller picture %:", sorted(round(min(T[k]["h"][1], T[k]["h"][3])) for k in ch), "new points outside:", sum(T[k]["out"][1] > T[k]["out"][0] for k in T), "least water before -> now", [(k, round(T[k]["least"], 1), round(min(T[k]["w"][1], T[k]["w"][3]), 1)) for k in ch])
