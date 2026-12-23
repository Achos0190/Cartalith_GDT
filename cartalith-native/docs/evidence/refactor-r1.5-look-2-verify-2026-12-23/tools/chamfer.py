"""chamfer.py (verifier): the wrap sweep of `render::coast_distance` as written (two rounds of forward+backward over a ring), against the same two-pass
chamfer on the picture laid side by side three times (no wrap, middle copy read). D1=1, D2=sqrt(2)-ish as the source (value 1.4142 is not needed: only equality of the two). Random masks."""
import random, math
D1, D2 = 1.0, 1.4142
INF = 1e9
def sweeps(land, gw, gh, wrap, rounds):
    d = [[0.0 if land[y][x] else INF for x in range(gw)] for y in range(gh)]
    def at(x):
        if 0 <= x < gw: return x
        return x % gw if wrap else None
    def relax(x, y, to, row):
        if d[y][x] == 0.0: return
        near, far = at(x + to), at(x - to)
        m = d[y][x]
        if near is not None: m = min(m, d[y][near] + D1)
        if row is not None:
            m = min(m, d[row][x] + D1)
            for q in (near, far):
                if q is not None: m = min(m, d[row][q] + D2)
        d[y][x] = m
    for _ in range(rounds):
        for y in range(gh):
            for x in range(gw): relax(x, y, -1, y - 1 if y > 0 else None)
        for y in range(gh - 1, -1, -1):
            for x in range(gw - 1, -1, -1): relax(x, y, 1, y + 1 if y + 1 < gh else None)
    return d
random.seed(7)
bad = 0; worst = 0.0; trials = 0
for t in range(300):
    gw, gh = random.choice([(24, 12), (31, 9), (40, 16), (17, 17)])
    p = random.choice([0.02, 0.05, 0.1])
    land = [[random.random() < p for _ in range(gw)] for _ in range(gh)]
    if not any(any(r) for r in land): continue
    # a few blobs so that distances are long
    for _ in range(random.randint(0, 2)):
        cx, cy, r = random.randrange(gw), random.randrange(gh), random.randint(1, 3)
        for y in range(gh):
            for x in range(gw):
                if min(abs(x - cx), gw - abs(x - cx)) ** 2 + (y - cy) ** 2 <= r * r: land[y][x] = True
    w = sweeps(land, gw, gh, True, 2)
    w1 = sweeps(land, gw, gh, True, 1)
    big = [row * 3 for row in land]
    t3 = sweeps(big, 3 * gw, gh, False, 1)
    trials += 1
    e = max(abs(w[y][x] - t3[y][gw + x]) for y in range(gh) for x in range(gw))
    e1 = max(abs(w1[y][x] - t3[y][gw + x]) for y in range(gh) for x in range(gw))
    worst = max(worst, e)
    if e > 1e-9: bad += 1
    worst1 = e1
print(f"trials {trials}: two rounds differ from the exact tripled picture in {bad} cases, worst {worst:.4f}; (one round, last trial: {worst1:.4f})")
