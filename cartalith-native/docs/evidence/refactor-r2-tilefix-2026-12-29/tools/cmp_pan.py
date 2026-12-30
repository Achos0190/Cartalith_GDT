import re
R = r"TRIP ef9=(-?\d+) zoom=([\d.]+) steps=(\d+) by=(\(.*?\)) live=(\d+) parked=(\d+) away=(\d+) anew=(\d+) there=(\w+) away_frame=(\w+) back=(\w+)"
def rd(w): return [re.match(R, l).groups() for l in open(f"C:/cw/t8_f/out/{w}/logs/panback_desktop.log", encoding="utf-8", errors="replace") if l.startswith("TRIP")]
b, s = rd("base"), rd("step")
print(len(b), len(s), "same order:", [x[:4] for x in b] == [x[:4] for x in s])
for m in ("0", "-1"):
    for st in ("1", "8"):
        f = lambda t, i: sum(int(x[i]) for x in t if x[0] == m and x[2] == st)
        print(f"ef9={m} steps={st}: back {f(b,7)} -> {f(s,7)}; going {f(b,6)} -> {f(s,6)}; most parked {max(int(x[5]) for x in s if x[0]==m)}")
    for z in sorted({x[1] for x in b}, key=float):
        f = lambda t, i: sum(int(x[i]) for x in t if x[0] == m and x[1] == z)
        print(f"   zoom {z}: live {[x[4] for x in b if x[0]==m and x[1]==z][-1]}, back {f(b,7)} -> {f(s,7)}")
print("frames equal base/step (before, away, back):", [sum(x[i] == y[i] for x, y in zip(b, s)) for i in (8, 9, 10)])
for x, y in zip(b, s):
    if x[8:] != y[8:]: print("differs", x[:4], x[8:], y[8:])
print("parked over 35:", [x for x in s if int(x[5]) > 35])
